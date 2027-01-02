//! The `keyword_allowlist` pass: a member, theme selector or `edit` whose keyword is unknown. A
//! member's suggestions come from its own body's keywords, so `conect` in a `struct` is not offered
//! `connect`, and an edit's from those of `struct` and `def` bodies, the only ones it reaches.

use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticData, DiagnosticNote};
use crate::intent::{BodyKind, IntentModule, Member, MemberRole, known_keywords, role_of};
use crate::suggest::{did_you_mean_note, nearest_match};

use super::DiagnosticSink;

/// A word for a part that members under other keywords build.
struct PartWord {
    word: &'static str,
    /// The keyword offered for it, or `None` when none builds the part by itself.
    keyword: Option<&'static str>,
    /// How a body writes the part.
    written: &'static str,
}

/// How a body writes a wall between two rooms.
const INNER_WALL: &str = "a wall between two rooms is a `fill` one cell thick, as in `fill id=mid \
                          from=1,1,4 to=7,4,4 mat_slot=wall`, and `door side=mid at=center` cuts a \
                          door in it";

/// How a body writes the steps between two storeys.
const WAY_UP: &str = "steps up to the next `level` are a `staircase`, as in `staircase \
                      at=inside.back offset=2 mat_slot=step`, and a `ladder` takes one cell of the \
                      wall; `stair kind=stairs` is a band in the overhang outside one";

/// Every [`PartWord`] a `struct` or `def` body answers.
const PART_WORDS: [PartWord; 7] = [
    PartWord {
        word: "partition",
        keyword: None,
        written: INNER_WALL,
    },
    PartWord {
        word: "room",
        keyword: None,
        written: INNER_WALL,
    },
    PartWord {
        word: "wall",
        keyword: Some("walls"),
        written: INNER_WALL,
    },
    PartWord {
        word: "stairs",
        keyword: Some("staircase"),
        written: WAY_UP,
    },
    PartWord {
        word: "stairway",
        keyword: Some("staircase"),
        written: WAY_UP,
    },
    PartWord {
        word: "stairwell",
        keyword: Some("staircase"),
        written: WAY_UP,
    },
    PartWord {
        word: "steps",
        keyword: Some("staircase"),
        written: WAY_UP,
    },
];

pub(super) fn run(ir: &IntentModule, sink: &mut DiagnosticSink) {
    for body in ir.bodies() {
        walk(body.members, body.kind, sink);
    }
    for theme in &ir.themes {
        for rule in &theme.selectors {
            if matches!(role_of(&rule.keyword), MemberRole::Other(_)) && !rule.keyword.is_empty() {
                push_unknown_keyword(&rule.keyword, &rule.span, known_keywords(), None, sink);
            }
        }
    }
    for edit in &ir.edits {
        for (keyword, span) in edit.target.keywords() {
            if matches!(role_of(keyword), MemberRole::Other(_)) {
                let candidates = BodyKind::Geometry.allowed_keywords();
                push_unknown_keyword(keyword, span, &candidates, None, sink);
            }
        }
    }
}

fn walk(members: &[Member], body: BodyKind, sink: &mut DiagnosticSink) {
    for m in members {
        if let MemberRole::Other(kw) = &m.role {
            // An empty keyword is `intent::lower`'s placeholder, not a word the author wrote.
            if !kw.is_empty() {
                let candidates: Vec<&'static str> = match (&m.edition_guard, body) {
                    // What a guard holds is misplaced in a `site` body, guarded or not.
                    (Some(_), BodyKind::Site) => Vec::new(),
                    (Some(_), _) => known_keywords()
                        .iter()
                        .copied()
                        .filter(|keyword| {
                            let role = role_of(keyword);
                            role.is_escape_hatch() || role.reads_nbt()
                        })
                        .collect(),
                    (None, _) => body.allowed_keywords(),
                };
                let part = PART_WORDS
                    .iter()
                    .find(|part| part.word == kw)
                    .filter(|_| m.edition_guard.is_none() && body == BodyKind::Geometry);
                push_unknown_keyword(kw, &m.span, &candidates, part, sink);
            }
        }
        walk(&m.children.members, body, sink);
    }
}

fn push_unknown_keyword(
    keyword: &str,
    span: &crate::error::Span,
    candidates: &[&'static str],
    part: Option<&PartWord>,
    sink: &mut DiagnosticSink,
) {
    let suggestion = part.map_or_else(
        || nearest_match(keyword, candidates.iter().copied()),
        |part| part.keyword,
    );
    let mut notes = Vec::with_capacity(3);
    notes.extend(suggestion.map(did_you_mean_note));
    notes.extend(part.map(|part| DiagnosticNote {
        span: None,
        message: part.written.to_owned(),
    }));
    notes.push(DiagnosticNote {
        span: None,
        message: if candidates.is_empty() {
            "nothing builds under an `@edition` guard in a `site` body: the escape-hatch lines a \
             guard holds go in a `struct` or `def` body"
                .to_owned()
        } else {
            format!("expected one of: {}", candidates.join(", "))
        },
    });
    sink.push(Diagnostic {
        code: DiagnosticCode::UnknownKeyword,
        span: span.clone(),
        primary: format!("unknown keyword `{keyword}`"),
        notes,
        data: Some(DiagnosticData::UnknownKeyword {
            keyword: keyword.to_owned(),
            suggestion: suggestion.map(str::to_owned),
        }),
    });
}
