//! A `raw_repeat`'s copies and a `column` or `arch` series, and the rows an imported raw member
//! sizes the volume to (`spec/materials-themes` "Raw blocks").

use std::collections::HashMap;

use crate::ast::ValueKind;
use crate::diagnostic::Diagnostic;
use crate::intent::{Member, MemberRole};

use crate::block_array::IMPORTED_ORIGIN;
use crate::block_array::args::diag_invalid_member;

/// How many times a line is written, and how far each copy lies from the one before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Repeat {
    count: u32,
    step: (u32, u32, u32),
    series: Series,
}

/// Which line asks for the copies, which a finding names when it tells how to change them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Series {
    /// The `raw_repeat` a raw member is indented under, with its `count=` and `step=`.
    RawRepeat,
    /// The member's own `repeat=` and `step=`.
    Own,
}

/// The repeat of each raw member a `raw_repeat` holds, by the span start of the member's line.
pub(super) type Repeats = HashMap<usize, Repeat>;

impl Repeat {
    /// The line written once, as a raw member outside a `raw_repeat` is.
    pub(super) const ONCE: Self = Self {
        count: 1,
        step: (0, 0, 0),
        series: Series::RawRepeat,
    };

    /// Whether more than one copy is written.
    pub(super) fn repeats(self) -> bool {
        self.count > 1
    }

    /// How far each copy lies from the one before.
    pub(super) fn step(self) -> (u32, u32, u32) {
        self.step
    }

    /// How far the last copy lies from the first.
    pub(super) fn reach(self) -> (u64, u64, u64) {
        let copies = u64::from(self.count.saturating_sub(1));
        let (x, y, z) = self.step;
        (
            copies * u64::from(x),
            copies * u64::from(y),
            copies * u64::from(z),
        )
    }

    /// The copies as a finding counts them: "4 `raw_repeat` copies" or "4 copies".
    pub(super) fn copies(self) -> String {
        match self.series {
            Series::RawRepeat => format!("{} `raw_repeat` copies", self.count),
            Series::Own => format!("{} copies", self.count),
        }
    }

    /// The keys a finding asks to change to move the copies, after a determiner.
    pub(super) fn keys(self) -> &'static str {
        match self.series {
            Series::RawRepeat => "`raw_repeat`'s `count=` or `step=`",
            Series::Own => "`repeat=` or `step=`",
        }
    }

    /// Each copy's shift from the first, the first's `(0, 0, 0)` included.
    pub(super) fn shifts(self) -> impl Iterator<Item = (u32, u32, u32)> {
        let (x, y, z) = self.step;
        (0..self.count).map(move |k| {
            (
                k.saturating_mul(x),
                k.saturating_mul(y),
                k.saturating_mul(z),
            )
        })
    }
}

/// The note on a `raw_repeat` refused for its `count=` or `step=`, saying what each is.
const REPEAT_FORM: &str = "write `count=N step=dx,dy,dz`: the raw members indented under the \
                           `raw_repeat` are written `N` times, each copy `dx,dy,dz` past the one \
                           before";

/// The copies a `raw_repeat`'s `count=` and `step=` ask for.
///
/// # Errors
///
/// The `E_INVALID_MEMBER` for a `count=` or `step=` that is missing or does not read, or for a
/// zero step between copies.
pub(super) fn read_repeat(member: &Member) -> Result<Repeat, Box<Diagnostic>> {
    let refuse = |primary: String, note: &str| {
        Box::new(diag_invalid_member(member, primary, vec![note.to_owned()]))
    };
    let count = match member.arguments.get("count") {
        None => {
            return Err(refuse(
                "raw_repeat has no `count=`, so nothing says how many copies it writes".to_owned(),
                REPEAT_FORM,
            ));
        }
        Some(raw) => match raw.value.kind {
            ValueKind::Int(n) if n >= 1 => u32::try_from(n).ok(),
            _ => None,
        }
        .ok_or_else(|| {
            refuse(
                format!(
                    "raw_repeat `count=` must be a positive integer that fits in u32, not {}",
                    raw.value.describe(),
                ),
                REPEAT_FORM,
            )
        })?,
    };
    let step = match member.arguments.get("step") {
        None => {
            return Err(refuse(
                "raw_repeat has no `step=`, so nothing says where each copy goes".to_owned(),
                REPEAT_FORM,
            ));
        }
        Some(raw) => match raw.value.kind {
            ValueKind::Coord { x, y, z } => u32::try_from(x)
                .ok()
                .zip(u32::try_from(y).ok())
                .zip(u32::try_from(z).ok())
                .map(|((x, y), z)| (x, y, z)),
            _ => None,
        }
        .ok_or_else(|| {
            refuse(
                format!(
                    "raw_repeat `step=` must be a coordinate triple whose components fit in u32, \
                     not {}",
                    raw.value.describe(),
                ),
                REPEAT_FORM,
            )
        })?,
    };
    if count > 1 && step == (0, 0, 0) {
        return Err(refuse(
            format!(
                "raw_repeat `step=0,0,0` puts each of its {count} copies in the cells of the first"
            ),
            "give `step=` the distance from one copy to the next, or write the raw members once \
             without a `raw_repeat`",
        ));
    }
    Ok(Repeat {
        count,
        step,
        series: Series::RawRepeat,
    })
}

/// The series a `column` or `arch` line's `repeat=` and `step=` ask for, once when it writes no
/// `repeat=` (`spec/blockstate` "Derive by default, promote on override").
///
/// # Errors
///
/// The `E_INVALID_MEMBER` for a `repeat=` or `step=` that does not read, or for a series of more
/// than one with no step or a zero one.
pub(super) fn read_series(member: &Member) -> Result<Repeat, Box<Diagnostic>> {
    let keyword = member.role.keyword();
    let form = format!(
        "write `repeat=N step=dx,dy,dz`: the {keyword} is written `N` times, each copy `dx,dy,dz` \
         past the one before"
    );
    let refuse =
        |primary: String| Box::new(diag_invalid_member(member, primary, vec![form.clone()]));
    let count = match member.arguments.get("repeat") {
        None => 1,
        Some(raw) => match raw.value.kind {
            ValueKind::Int(n) if n >= 1 => u32::try_from(n).ok(),
            _ => None,
        }
        .ok_or_else(|| {
            refuse(format!(
                "{keyword} `repeat=` must be a positive integer that fits in u32, not {}",
                raw.value.describe(),
            ))
        })?,
    };
    let step = match member.arguments.get("step") {
        None if count > 1 => {
            return Err(refuse(format!(
                "{keyword} has `repeat={count}` and no `step=`, so nothing says where each copy \
                 goes"
            )));
        }
        None => (0, 0, 0),
        Some(raw) => match raw.value.kind {
            ValueKind::Coord { x, y, z } => u32::try_from(x)
                .ok()
                .zip(u32::try_from(y).ok())
                .zip(u32::try_from(z).ok())
                .map(|((x, y), z)| (x, y, z)),
            _ => None,
        }
        .ok_or_else(|| {
            refuse(format!(
                "{keyword} `step=` must be a coordinate triple whose components fit in u32, not {}",
                raw.value.describe(),
            ))
        })?,
    };
    if count > 1 && step == (0, 0, 0) {
        return Err(refuse(format!(
            "{keyword} `step=0,0,0` puts each of its {count} copies in the cells of the first"
        )));
    }
    Ok(Repeat {
        count,
        step,
        series: Series::Own,
    })
}

/// The refusal of a `raw_repeat` with no raw member indented under it.
pub(super) fn diag_empty_repeat(member: &Member) -> Diagnostic {
    diag_invalid_member(
        member,
        "raw_repeat has no `raw_block` or `raw_fill` indented under it, so it writes nothing"
            .to_owned(),
        vec![
            "indent the `raw_block` and `raw_fill` lines to repeat under the `raw_repeat`"
                .to_owned(),
        ],
    )
}

/// Whether a raw member's line carries `origin=imported`, the mark of a line `cairn import`
/// wrote.
pub(super) fn is_imported(member: &Member) -> bool {
    member.ident_value("origin") == Some(IMPORTED_ORIGIN)
}

/// The refusal of a raw member's `origin=` that is not `imported`, or `None`.
pub(super) fn origin_refusal(member: &Member) -> Option<Diagnostic> {
    let written = member.arguments.get("origin")?;
    if is_imported(member) {
        return None;
    }
    Some(diag_invalid_member(
        member,
        format!(
            "{} `origin=` must be `imported`, not {}",
            member.role.keyword(),
            written.value.describe(),
        ),
        vec![
            "`origin=imported` marks a line `cairn import` wrote; leave `origin=` out of a line \
             written by hand"
                .to_owned(),
        ],
    ))
}

/// The member whose rows reach highest of those [`highest_member`] reads.
#[derive(Clone, Copy)]
pub(super) struct HighestMember<'a> {
    pub(super) member: &'a Member,
    /// The offset of the `level` it is written under, `0` in the body.
    pub(super) y_offset: u32,
    /// One more than the highest row it reaches with every copy, counting its `level`.
    pub(super) rows: u128,
    pub(super) repeat: Repeat,
}

impl HighestMember<'_> {
    /// The `y` extent it reaches, saturating at `u32::MAX`.
    pub(super) fn extent(self) -> u32 {
        u32::try_from(self.rows).unwrap_or(u32::MAX)
    }
}

/// The member of `flattened` whose rows reach highest with every copy, of the floors `paints` says
/// are painted and the imported raw members, the first of a tie, or `None` with none.
pub(super) fn highest_member<'a>(
    flattened: &[(u32, &'a Member)],
    repeats: &Repeats,
    paints: impl Fn(&Member) -> bool,
) -> Option<HighestMember<'a>> {
    flattened
        .iter()
        .filter_map(|&(y_offset, member)| {
            let top = match member.role {
                MemberRole::Floor if paints(member) => 0,
                MemberRole::RawBlock if is_imported(member) => top_row(member, &["at"])?,
                MemberRole::RawFill if is_imported(member) => top_row(member, &["from", "to"])?,
                _ => return None,
            };
            let repeat = repeats
                .get(&member.span.start)
                .copied()
                .unwrap_or(Repeat::ONCE);
            // A row and its copies' reach can pass `u64`.
            let rows = u128::from(top) + u128::from(repeat.reach().1) + u128::from(y_offset) + 1;
            Some(HighestMember {
                member,
                y_offset,
                rows,
                repeat,
            })
        })
        .reduce(|highest, next| {
            if next.rows > highest.rows {
                next
            } else {
                highest
            }
        })
}

/// The highest `y` of the cells `member` writes at `keys`, or `None` when one does not read.
fn top_row(member: &Member, keys: &[&str]) -> Option<u64> {
    keys.iter()
        .map(|key| match member.arguments.get(*key)?.value.kind {
            ValueKind::Coord { y, .. } => Some(y),
            _ => None,
        })
        .collect::<Option<Vec<u64>>>()?
        .into_iter()
        .max()
}
