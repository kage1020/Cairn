//! "Did you mean ...?" lookup over a closed vocabulary, by Damerau-Levenshtein distance under a
//! cap: one that grows with the input's length, or a single edit.

use indexmap::IndexMap;
use strsim::damerau_levenshtein;

use crate::diagnostic::DiagnosticNote;
use crate::edition::Edition;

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

/// What a front end's registry packs name, which a finding reads, whatever the target, to answer a
/// word or block id written where a material token belongs.
pub trait TokenVocabulary {
    /// Whether `token`, without its `@`, is a canonical block some version of the Java pack writes
    /// or an abstract token a pack's catalog maps.
    fn names(&self, token: &str) -> bool;

    /// The abstract tokens the packs' catalogs map, without the `@`.
    fn abstract_tokens(&self) -> &[String];

    /// Each edition's reading of the block id `id` with the state literal `states`, Java's first,
    /// as the canonical token naming that block; an edition is left out where its pack names no
    /// one block so, and Bedrock's where it names the block Java's does.
    fn readings(&self, id: &str, states: &IndexMap<String, String>) -> Vec<IdReading>;
}

/// The canonical token one edition's pack reads a block id as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdReading {
    /// The edition whose pack reads the id so.
    pub edition: Edition,
    /// The token without its `@`, with its state literal, as `furnace[lit=true]`.
    pub token: String,
}

/// The vocabulary of a front end with no registry pack, which names nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoTokens;

impl TokenVocabulary for NoTokens {
    fn names(&self, _: &str) -> bool {
        false
    }

    fn abstract_tokens(&self) -> &[String] {
        &[]
    }

    fn readings(&self, _: &str, _: &IndexMap<String, String>) -> Vec<IdReading> {
        Vec::new()
    }
}

/// The token a bare word or dotted name means in `vocabulary`, with its `@`: the word as a token,
/// as written or else in lower case, else the token the one edition that reads `minecraft:word`
/// reads it as.
#[must_use]
pub(crate) fn meant_token(word: &str, vocabulary: &dyn TokenVocabulary) -> Option<String> {
    let lower = word.to_lowercase();
    if let Some(named) = [word, lower.as_str()]
        .into_iter()
        .find(|written| vocabulary.names(written))
    {
        return Some(format!("@{named}"));
    }
    [word, lower.as_str()].into_iter().find_map(|written| {
        match vocabulary
            .readings(&format!("minecraft:{written}"), &IndexMap::new())
            .as_slice()
        {
            [reading] => Some(format!("@{}", reading.token)),
            _ => None,
        }
    })
}

/// The abstract token of `vocabulary` closest to `word` within the cap, with its `@`.
#[must_use]
pub(crate) fn nearest_abstract_token(
    word: &str,
    vocabulary: &dyn TokenVocabulary,
) -> Option<String> {
    nearest_match(
        word,
        vocabulary.abstract_tokens().iter().map(String::as_str),
    )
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
