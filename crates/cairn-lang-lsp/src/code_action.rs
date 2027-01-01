//! Quick-fixes for the diagnostics a `textDocument/codeAction` request carries back, each built
//! from the diagnostic's `data` payload and the text its range holds
//! (`spec/lint` "Machine-readable payload").

use std::collections::HashMap;

use cairn_lang_core::Span;
use cairn_lang_core::check::DiagnosticData;

use crate::line_index::LineIndex;

/// The client command that pins another target, its arguments the edition and the version.
pub const SET_TARGET: &str = "cairn.setTarget";

/// The namespace of a block id written without one (`spec/materials-themes` "Canonical vocabulary").
const VANILLA: &str = "minecraft:";

/// One quick-fix, before it is addressed to a document.
struct Fix {
    title: String,
    change: Change,
    preferred: bool,
}

/// What a [`Fix`] does.
enum Change {
    /// Replace the text at a byte range.
    Replace(Span, String),
    /// Have the client pin this version of this edition.
    SetTarget(String, String),
}

/// The quick-fixes for `diagnostics` in the document at `uri`, whose stored text is `source`, when
/// the client runs [`SET_TARGET`] if `runs_set_target`.
#[must_use]
pub fn code_actions(
    uri: &lsp_types::Uri,
    source: &str,
    diagnostics: &[lsp_types::Diagnostic],
    runs_set_target: bool,
) -> Vec<lsp_types::CodeActionOrCommand> {
    let index = LineIndex::new(source);
    diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.source.as_deref() == Some("cairn"))
        .flat_map(|diagnostic| {
            fixes(source, &index, diagnostic, runs_set_target)
                .into_iter()
                .map(|fix| addressed(uri, source, &index, diagnostic, fix))
        })
        .collect()
}

/// The fixes one diagnostic's payload states.
fn fixes(
    source: &str,
    index: &LineIndex,
    diagnostic: &lsp_types::Diagnostic,
    runs_set_target: bool,
) -> Vec<Fix> {
    let (Some(lsp_types::NumberOrString::String(code)), Some(data)) =
        (&diagnostic.code, &diagnostic.data)
    else {
        return Vec::new();
    };
    let (Ok(data), Some(start), Some(end)) = (
        serde_json::from_value::<DiagnosticData>(data.clone()),
        index.offset_at(source, diagnostic.range.start),
        index.offset_at(source, diagnostic.range.end),
    ) else {
        return Vec::new();
    };
    let span = start..end;
    match (code.as_str(), data) {
        (
            "E_UNKNOWN_ID",
            DiagnosticData::UnknownId {
                id,
                origin,
                suggestion,
                aliases,
                retired,
                refused,
                mapped,
                ..
            },
        ) if origin == "authored" => id_fixes(
            source,
            &span,
            &id,
            &Answers {
                mapped: &mapped,
                aliases: &aliases,
                retired,
                suggestion: suggestion.as_deref(),
                refused: &refused,
            },
        ),
        (
            "E_UNKNOWN_KEYWORD",
            DiagnosticData::UnknownKeyword {
                keyword,
                suggestion: Some(suggestion),
            },
        ) => keyword_fix(source, &span, &keyword, suggestion)
            .into_iter()
            .collect(),
        (
            "E_UNKNOWN_ARGUMENT",
            DiagnosticData::UnknownArgument {
                key,
                suggestion: Some(suggestion),
            },
        ) => key_fix(source, &span, &key, suggestion)
            .into_iter()
            .collect(),
        (
            "E_VERSION_CAP",
            DiagnosticData::VersionCap {
                edition,
                target,
                floor,
                valid,
            },
        ) => {
            let Some(lowered) = floor_fix(source, &span, &floor, &target) else {
                return Vec::new();
            };
            let mut fixes = vec![lowered];
            if runs_set_target && let Some(lowest) = valid.into_iter().next() {
                fixes.push(Fix {
                    title: format!("Build against {edition} {lowest}"),
                    change: Change::SetTarget(edition, lowest),
                    preferred: false,
                });
            }
            fixes
        }
        _ => Vec::new(),
    }
}

/// What an `E_UNKNOWN_ID` payload offers in place of the id.
struct Answers<'a> {
    /// The blocks the state map pairs with the id, each as a state literal.
    mapped: &'a [String],
    /// The ids the alias table gives the same block, or a `retired` id's blocks.
    aliases: &'a [String],
    /// Whether only releases older than any target used the id.
    retired: bool,
    /// The nearest id by spelling.
    suggestion: Option<&'a str>,
    /// Each of `aliases` and `suggestion` that does not take every written pair, as a state
    /// literal of those it does not.
    refused: &'a [String],
}

/// Each block the state map pairs with an id the author wrote, replacing the id and its state
/// literal, else each of its aliases, then the nearest spelling; an only block or alias is preferred
/// when it keeps every pair of that literal and the id is not retired.
fn id_fixes(source: &str, span: &Span, id: &str, answers: &Answers<'_>) -> Vec<Fix> {
    let Some(written) = written_id(source, span, id) else {
        return Vec::new();
    };
    let Some(with_literal) = with_state_literal(source, span, &written) else {
        return Vec::new();
    };
    let text = &source[written.clone()];
    // Spelled the way the author spelled the id, with or without its namespace.
    let spelled = |replacement: &str| {
        if text.contains(':') {
            replacement
        } else {
            replacement.strip_prefix(VANILLA).unwrap_or(replacement)
        }
        .to_owned()
    };
    let Answers {
        mapped,
        aliases,
        retired,
        suggestion,
        refused,
    } = *answers;
    let pairs_written = state_pairs(&source[written.end..with_literal.end]);
    let writes_every_refused_pair = refused
        .iter()
        .flat_map(|block| block_pairs(block))
        .all(|pair| pairs_written.contains(&pair));
    if !writes_every_refused_pair {
        return Vec::new();
    }
    let mapped_fixes = mapped.iter().map(|block| {
        let taken = block_pairs(block);
        let keeps_every_pair = pairs_written.iter().all(|pair| taken.contains(pair));
        let block = spelled(block);
        Fix {
            title: format!("Replace `{}` with `{block}`", &source[with_literal.clone()]),
            change: Change::Replace(with_literal.clone(), block),
            preferred: mapped.len() == 1 && keeps_every_pair,
        }
    });
    let aliases = if mapped.is_empty() { aliases } else { &[] };
    // `article` and `note` stand before and after the block in the title.
    let replaced = |id: &str, article: &str, note: &str, preferred: bool| {
        let block = spelled(id);
        let Some(literal) = refused.iter().find_map(|refused| {
            refused
                .strip_prefix(id)
                .filter(|rest| rest.starts_with('['))
        }) else {
            return Fix {
                title: format!("Replace `{text}` with {article}`{block}`{note}"),
                change: Change::Replace(written.clone(), block),
                preferred,
            };
        };
        let refuses = state_pairs(literal);
        let (dropped, kept): (Vec<_>, Vec<_>) = pairs_written
            .iter()
            .copied()
            .partition(|pair| refuses.contains(pair));
        let block = if kept.is_empty() {
            block
        } else {
            format!("{block}[{}]", joined(&kept))
        };
        Fix {
            title: format!(
                "Replace `{}` with {article}`{block}`{note}, dropping `{}`",
                &source[with_literal.clone()],
                joined(&dropped),
            ),
            change: Change::Replace(with_literal.clone(), block),
            preferred: false,
        }
    };
    let alias_fixes = aliases.iter().map(|alias| {
        if retired {
            // The block a retired id named may be the alias under a state, as a sticky piston's
            // head is `piston_head[type=sticky]`.
            replaced(alias, "", ", a block it named", false)
        } else {
            replaced(alias, "its alias ", "", aliases.len() == 1)
        }
    });
    let suggestion_fix = suggestion.map(|suggestion| replaced(suggestion, "", "", false));
    mapped_fixes
        .chain(alias_fixes)
        .chain(suggestion_fix)
        .collect()
}

/// `written`, an id in `span`, with the state literal that follows it to the end of `span`, or
/// `None` when the rest of `span` is not one whole state literal.
fn with_state_literal(source: &str, span: &Span, written: &Span) -> Option<Span> {
    let rest = &source[written.end..span.end];
    (rest.is_empty() || rest.starts_with('[') && rest.ends_with(']'))
        .then_some(written.start..span.end)
}

/// `pairs` as a state literal writes them, `facing=north,lit=false`.
fn joined(pairs: &[(&str, &str)]) -> String {
    let pairs: Vec<String> = pairs
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    pairs.join(",")
}

/// The pairs of the state literal `block`, an id such as `minecraft:oak_log[axis=x]`, ends with.
fn block_pairs(block: &str) -> Vec<(&str, &str)> {
    state_pairs(block.find('[').map_or("", |start| &block[start..]))
}

/// The `key=value` pairs of a state literal such as `[facing=north, lit=false]`, each trimmed.
fn state_pairs(literal: &str) -> Vec<(&str, &str)> {
    let inner = literal
        .strip_prefix('[')
        .and_then(|literal| literal.strip_suffix(']'))
        .unwrap_or_default();
    inner
        .split(',')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| (key.trim(), value.trim()))
        .collect()
}

/// Where `span`, a value such as `@grass[snowy=false]`, writes `id`: after any `@` and before any
/// state literal, or `None` when it writes another.
fn written_id(source: &str, span: &Span, id: &str) -> Option<Span> {
    let value = source.get(span.clone())?;
    let start = span.start + usize::from(value.starts_with('@'));
    let body = &source[start..span.end];
    let end = start + body.find('[').unwrap_or(body.len());
    let written = &source[start..end];
    let names = if written.contains(':') {
        written == id
    } else {
        id.strip_prefix(VANILLA) == Some(written)
    };
    (names && stands_alone(source, &(start..end), |c| is_identifier(c) || c == ':'))
        .then_some(start..end)
}

/// The suggested keyword in place of the one that opens `span`.
fn keyword_fix(source: &str, span: &Span, keyword: &str, suggestion: String) -> Option<Fix> {
    let end = span.start + keyword.len();
    let whole = source.get(span.start..end) == Some(keyword)
        && stands_alone(source, &(span.start..end), is_identifier);
    whole.then(|| Fix {
        title: format!("Change `{keyword}` to `{suggestion}`"),
        change: Change::Replace(span.start..end, suggestion),
        preferred: false,
    })
}

/// The suggested key in place of the one written before `value`'s `=`; the diagnostic's range is
/// the value, since the IR keeps no span for a key.
fn key_fix(source: &str, value: &Span, key: &str, suggestion: String) -> Option<Fix> {
    let before = source.get(..value.start)?;
    let before = before
        .trim_end_matches([' ', '\t'])
        .strip_suffix('=')?
        .trim_end_matches([' ', '\t']);
    let start = before.strip_suffix(key)?.len();
    if !stands_alone(source, &(start..start + key.len()), is_identifier) {
        return None;
    }
    Some(Fix {
        title: format!("Change `{key}=` to `{suggestion}=`"),
        change: Change::Replace(start..start + key.len(), suggestion),
        preferred: false,
    })
}

/// `floor`, as the payload renders it, lowered to `target` at the version its line ends with.
fn floor_fix(source: &str, span: &Span, floor: &str, target: &str) -> Option<Fix> {
    let (scope, version) = floor.rsplit_once(">=")?;
    let start = span.end.checked_sub(version.len())?;
    let whole = source.get(start..span.end) == Some(version)
        && stands_alone(source, &(start..span.end), |c| {
            c.is_ascii_alphanumeric() || c == '.' || c == '-'
        });
    whole.then(|| Fix {
        title: format!("Lower the floor to `{scope}>={target}`"),
        change: Change::Replace(start..span.end, target.to_owned()),
        preferred: false,
    })
}

/// Whether no character `continues` admits touches `span` on either side, so the text it holds is
/// the whole word and not part of a longer one.
fn stands_alone(source: &str, span: &Span, continues: impl Fn(char) -> bool) -> bool {
    !source[..span.start].ends_with(&continues) && !source[span.end..].starts_with(&continues)
}

/// Whether `c` can continue a keyword, a key or either half of a block id.
fn is_identifier(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `fix` as the quick-fix the protocol carries, for `diagnostic` in the document at `uri`.
#[expect(
    clippy::mutable_key_type,
    reason = "`WorkspaceEdit::changes` is keyed by `Uri`, which caches its authority in a `Cell`"
)]
fn addressed(
    uri: &lsp_types::Uri,
    source: &str,
    index: &LineIndex,
    diagnostic: &lsp_types::Diagnostic,
    fix: Fix,
) -> lsp_types::CodeActionOrCommand {
    let (edit, command) = match fix.change {
        Change::Replace(span, new_text) => {
            let edit = lsp_types::TextEdit {
                range: index.range(source, &span),
                new_text,
            };
            let changes = HashMap::from([(uri.clone(), vec![edit])]);
            let edit = lsp_types::WorkspaceEdit {
                changes: Some(changes),
                ..lsp_types::WorkspaceEdit::default()
            };
            (Some(edit), None)
        }
        Change::SetTarget(edition, version) => {
            let command = lsp_types::Command {
                title: fix.title.clone(),
                command: SET_TARGET.to_owned(),
                arguments: Some(vec![
                    serde_json::Value::String(edition),
                    serde_json::Value::String(version),
                ]),
            };
            (None, Some(command))
        }
    };
    lsp_types::CodeActionOrCommand::CodeAction(lsp_types::CodeAction {
        title: fix.title,
        kind: Some(lsp_types::CodeActionKind::QUICKFIX),
        diagnostics: Some(vec![diagnostic.clone()]),
        edit,
        command,
        is_preferred: fix.preferred.then_some(true),
        ..lsp_types::CodeAction::default()
    })
}

#[cfg(test)]
mod tests;
