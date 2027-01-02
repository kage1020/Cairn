//! The `level`s of a body, and the one a `staircase` or `ladder` climbs to (`spec/blockstate`
//! "Derive by default, promote on override").

use crate::ast::ValueKind;
use crate::diagnostic::Diagnostic;
use crate::ids::shown_text;
use crate::intent::{Member, MemberRole};
use crate::suggest::{did_you_mean, nearest_match};

use crate::block_array::args::diag_invalid_member;

/// A `level` of a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Storey<'a> {
    /// Its `y=`, the row its members are measured from.
    pub(super) base: u32,
    id: Option<&'a str>,
}

impl Storey<'_> {
    /// The level as a message names it: `` `level id=upper y=4` ``.
    pub(super) fn named(self) -> String {
        match self.id {
            Some(id) => format!("`level id={} y={}`", shown_text(id), self.base),
            None => format!("`level y={}`", self.base),
        }
    }
}

/// Every `level` of `members` whose `y=` reads, in source order.
pub(super) fn storeys_of(members: &[Member]) -> Vec<Storey<'_>> {
    members
        .iter()
        .filter(|member| matches!(member.role, MemberRole::Level))
        .filter_map(|level| {
            Some(Storey {
                base: level.nonneg_u32("y")?,
                id: level.id.as_deref(),
            })
        })
        .collect()
}

/// The level of `storeys` that `member`, standing on the storey with base row `base`, climbs to:
/// the one its `to_level=` names, or the lowest above it; or the refusal of a line with none.
pub(super) fn climbed_to<'a>(
    member: &Member,
    base: u32,
    storeys: &[Storey<'a>],
) -> Result<Storey<'a>, Box<Diagnostic>> {
    let keyword = member.role.keyword();
    let refuse = |primary: String, mut notes: Vec<String>| {
        notes.push(levels_above(keyword, base, storeys));
        Err(Box::new(diag_invalid_member(member, primary, notes)))
    };
    let Some(written) = member.written("to_level") else {
        let next = storeys
            .iter()
            .filter(|storey| storey.base > base)
            .min_by_key(|storey| storey.base);
        return match next {
            Some(next) => Ok(*next),
            None => refuse(
                format!("{keyword} has no `level` above it to climb to"),
                Vec::new(),
            ),
        };
    };
    let ValueKind::Ident(name) = &written.value.kind else {
        return refuse(
            format!(
                "{keyword} `to_level=` must be the `id=` of a `level`, not {}",
                written.value.describe(),
            ),
            Vec::new(),
        );
    };
    let shown = shown_text(name);
    let Some(named) = storeys
        .iter()
        .find(|storey| storey.id == Some(name.as_str()))
    else {
        let ids = storeys.iter().filter_map(|storey| storey.id);
        return refuse(
            format!("{keyword} `to_level={shown}`: no `level` of this body has `id={shown}`"),
            nearest_match(name, ids)
                .map(|near| did_you_mean(&format!("to_level={}", shown_text(near))))
                .into_iter()
                .collect(),
        );
    };
    if named.base <= base {
        return refuse(
            format!(
                "{keyword} `to_level={shown}` names {}, which is not above row {base}, the base \
                 row of the storey it stands on",
                named.named(),
            ),
            Vec::new(),
        );
    }
    Ok(*named)
}

/// The note listing the levels of `storeys` a `keyword` line can climb to from row `base`.
fn levels_above(keyword: &str, base: u32, storeys: &[Storey<'_>]) -> String {
    let mut above: Vec<Storey<'_>> = storeys
        .iter()
        .copied()
        .filter(|storey| storey.base > base)
        .collect();
    above.sort_by_key(|storey| storey.base);
    if above.is_empty() {
        return format!(
            "a {keyword} climbs from the storey it is written in to a `level` above it: write that \
             storey as `level id=upper y=N`, with `N` over {base}"
        );
    }
    let named: Vec<String> = above.into_iter().map(Storey::named).collect();
    format!(
        "`to_level=` takes the `id=` of a `level` above this one, and with none the next one up: \
         {}",
        named.join(", "),
    )
}
