//! "Did you mean ...?" lookup over a closed vocabulary, by Damerau-Levenshtein distance under a
//! cap: one that grows with the input's length, or a single edit.

use strsim::damerau_levenshtein;

use crate::diagnostic::DiagnosticNote;

/// `text` quoted as a message quotes code: in backticks, in double quotes when a backtick in it
/// would end the span, and when it holds a double quote too, between runs of backticks longer
/// than any it holds, as Markdown fences a code span.
#[must_use]
pub fn code_span(text: &str) -> String {
    if !text.contains('`') {
        return format!("`{text}`");
    }
    if !text.contains('"') {
        return format!("\"{text}\"");
    }
    let longest_run = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest_run + 1);
    // A backtick at either end would otherwise read as part of the fence.
    let pad = if text.starts_with('`') || text.ends_with('`') {
        " "
    } else {
        ""
    };
    format!("{fence}{pad}{text}{pad}{fence}")
}

/// The sentence every suggestion is phrased as; `suggested` is spelled as the source writes it,
/// quoted by [`code_span`].
#[must_use]
pub fn did_you_mean(suggested: &str) -> String {
    format!("did you mean {}?", code_span(suggested))
}

/// [`did_you_mean`] as a diagnostic note.
#[must_use]
pub(crate) fn did_you_mean_note(suggested: &str) -> DiagnosticNote {
    DiagnosticNote {
        span: None,
        message: did_you_mean(suggested),
    }
}

/// Maximum edit distance for a suggestion, by input length in characters.
fn max_distance(input_len: usize) -> usize {
    match input_len {
        1..=3 => 1,
        4..=6 => 2,
        _ => 3,
    }
}

/// The candidate closest to `input` within the cap, the first on a tie; `None` when `input` is
/// empty or is itself a candidate.
#[must_use]
pub fn nearest_match<'a, I>(input: &str, candidates: I) -> Option<&'a str>
where
    I: IntoIterator<Item = &'a str>,
{
    nearest_match_by(input, candidates, damerau_levenshtein)
}

/// [`nearest_match`] with the distance as an argument, so a test can count what is scored.
fn nearest_match_by<'a, I>(
    input: &str,
    candidates: I,
    mut distance_of: impl FnMut(&str, &str) -> usize,
) -> Option<&'a str>
where
    I: IntoIterator<Item = &'a str>,
{
    nearest_within(
        input,
        candidates,
        max_distance(input.chars().count()),
        |input, cand| (distance_of(input, cand), 0),
    )
}

/// The candidate closest to `input` at most `max_edits` away, by the distance `rank_of` gives and
/// then its tie-break, the first on a full tie; `None` when `input` is empty or is itself a
/// candidate.
fn nearest_within<'a, I>(
    input: &str,
    candidates: I,
    max_edits: usize,
    mut rank_of: impl FnMut(&str, &str) -> (usize, usize),
) -> Option<&'a str>
where
    I: IntoIterator<Item = &'a str>,
{
    if input.is_empty() {
        return None;
    }
    let input_len = input.chars().count();
    let mut best: Option<((usize, usize), &'a str)> = None;
    for cand in candidates {
        if cand == input {
            return None;
        }
        // The distance is at least the length difference, so this skip changes no answer.
        if cand.chars().count().abs_diff(input_len) > max_edits {
            continue;
        }
        let rank = rank_of(input, cand);
        if rank.0 > max_edits {
            continue;
        }
        match best {
            Some((best_rank, _)) if rank >= best_rank => {}
            _ => best = Some((rank, cand)),
        }
    }
    best.map(|(_, c)| c)
}

/// The first candidate exactly one edit from `input`; `None` when there is none or `input` is
/// itself a candidate.
#[must_use]
pub(crate) fn one_edit_match<'a, I>(input: &str, candidates: I) -> Option<&'a str>
where
    I: IntoIterator<Item = &'a str>,
{
    nearest_within(input, candidates, 1, |input, cand| {
        (damerau_levenshtein(input, cand), 0)
    })
}

/// The candidate closest to `id`, as the candidate spells it, scoring a namespace's edits with the
/// path's under the cap for the path's length and breaking a tie by the namespace's edits; `None`
/// when `id` has no `namespace:` prefix or no path, is a candidate, or is too far from all.
#[must_use]
pub fn nearest_namespaced_id<'a, I>(id: &str, candidates: I) -> Option<String>
where
    I: IntoIterator<Item = &'a str>,
{
    let (namespace, path) = id.split_once(':')?;
    if path.is_empty() {
        return None;
    }
    let cap = max_distance(path.chars().count());
    nearest_within(id, candidates, cap, |_, known| {
        known
            .split_once(':')
            .map_or((usize::MAX, 0), |(known_namespace, known_path)| {
                let namespace_edits = if known_namespace == namespace {
                    0
                } else {
                    damerau_levenshtein(namespace, known_namespace)
                };
                (
                    namespace_edits.saturating_add(damerau_levenshtein(path, known_path)),
                    namespace_edits,
                )
            })
    })
    .map(str::to_owned)
}

/// The material tokens a front end's registry packs name, which a finding raised before any
/// target is pinned reads to answer a word or block id written where a token belongs.
pub trait TokenVocabulary {
    /// Every canonical block token some version of the Java pack writes, as its id's path, and
    /// every abstract token a pack's catalog maps, sorted and without the `@`.
    fn tokens(&self) -> &[String];

    /// Whether `token`, without the `@`, is one of [`Self::tokens`].
    fn names(&self, token: &str) -> bool {
        self.tokens()
            .binary_search_by(|known| known.as_str().cmp(token))
            .is_ok()
    }

    /// The canonical token, without the `@`, of the one Java block a pack of another edition maps
    /// onto the block id `id`, as Bedrock's `minecraft:brick_block` is `bricks`; `None` where the
    /// packs map none or several.
    fn mapped_token(&self, id: &str) -> Option<String> {
        let _ = id;
        None
    }
}

/// The token `word` names in `vocabulary`, as written or else in lower case, with its `@`.
#[must_use]
pub(crate) fn named_token(word: &str, vocabulary: &dyn TokenVocabulary) -> Option<String> {
    if vocabulary.names(word) {
        return Some(format!("@{word}"));
    }
    let lower = word.to_lowercase();
    vocabulary.names(&lower).then(|| format!("@{lower}"))
}

/// The token of `vocabulary` closest to `word` within the cap, with its `@`.
#[must_use]
pub(crate) fn nearest_token(word: &str, vocabulary: &dyn TokenVocabulary) -> Option<String> {
    nearest_match(word, vocabulary.tokens().iter().map(String::as_str))
        .map(|token| format!("@{token}"))
}

/// How many candidates [`candidate_list`] prints before counting the rest.
pub const CANDIDATES_SHOWN: usize = 4;

/// Render candidates as a note fragment, truncated to [`CANDIDATES_SHOWN`]; the full set belongs in
/// the diagnostic's `data`.
#[must_use]
pub fn candidate_list(candidates: &[String]) -> String {
    let listed = candidates
        .iter()
        .take(CANDIDATES_SHOWN)
        .map(|c| code_span(c))
        .collect::<Vec<_>>()
        .join(", ");
    match candidates.len().saturating_sub(CANDIDATES_SHOWN) {
        0 => listed,
        rest => format!("{listed} and {rest} more"),
    }
}

#[cfg(test)]
mod tests;
