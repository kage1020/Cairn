//! Refusing a member whose sign, entity, trade or `nbt=` keeps a string longer than NBT holds
//! (`spec/entities` "Two tiers").

use std::collections::HashSet;

use crate::block_array::args::diag_invalid_member;
use crate::block_array::material::TargetRegistry;
use crate::block_array::{AtCell, BlockArray, BlockEntity, Entity, Kept, OverlongString, Trade};
use crate::diagnostic::Diagnostic;
use crate::ids::excerpt;
use crate::intent::Member;

/// What the members of a body keep strings in, each with the index of its member.
pub(super) struct KeptByMember<'a, T> {
    pub(super) block_entities: &'a [(u32, BlockEntity)],
    pub(super) entities: &'a [(u32, Entity)],
    /// The trades, each with its villager's cell.
    pub(super) trades: T,
}

/// An `E_INVALID_MEMBER` for each member of `flattened` that keeps a string `registry` finds too
/// long, at the cell of `array` that keeps the first one.
pub(super) fn overlong_strings<'a>(
    flattened: &[(u32, &Member)],
    kept: KeptByMember<'a, impl Iterator<Item = (u32, (u32, u32, u32), &'a Trade)>>,
    array: &BlockArray,
    registry: &dyn TargetRegistry,
) -> Vec<Diagnostic> {
    let blocks = kept
        .block_entities
        .iter()
        .map(|(member, entity)| (*member, entity.pos, Kept::BlockEntity(&entity.data)));
    let entities = kept
        .entities
        .iter()
        .map(|(member, entity)| (*member, entity.block_pos, Kept::Entity(entity)));
    let trades = kept
        .trades
        .map(|(member, villager, trade)| (member, villager, Kept::Trade(trade)));
    let mut refused = HashSet::new();
    let mut diagnostics = Vec::new();
    for (member, cell, kept) in blocks.chain(entities).chain(trades) {
        let found = registry.overlong_strings(kept);
        if found.is_empty() || !refused.insert(member) {
            continue;
        }
        let (_, member) = flattened[member as usize];
        let refusals = found
            .iter()
            .map(|found| diag_overlong(member, array.at_cell(cell), found));
        diagnostics.extend(refusals);
    }
    diagnostics
}

fn diag_overlong(member: &Member, cell: AtCell, found: &OverlongString) -> Diagnostic {
    let mut notes = Vec::new();
    if found.as_json {
        notes.push(
            "the target saves text as a JSON string, whose quotes and escapes count too".to_owned(),
        );
    }
    notes.push("shorten the string".to_owned());
    diag_invalid_member(
        member,
        format!(
            "`{}` at {cell} keeps the string `{}`, which takes {} bytes of {}, past the {} an NBT \
             string holds",
            member.role.keyword(),
            excerpt(&found.text),
            found.bytes,
            found.encoding,
            u16::MAX,
        ),
        notes,
    )
}
