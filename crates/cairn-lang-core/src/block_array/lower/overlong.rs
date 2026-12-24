//! Refusing a member whose sign, entity or `nbt=` keeps a string longer than the pinned target's
//! NBT holds (`spec/entities` "Two tiers").

use std::collections::HashSet;

use crate::block_array::args::diag_invalid_member;
use crate::block_array::material::TargetRegistry;
use crate::block_array::{AtCell, BlockArray, BlockEntity, Entity, Kept, OverlongString};
use crate::diagnostic::Diagnostic;
use crate::ids::excerpt;
use crate::intent::Member;

/// An `E_INVALID_MEMBER` for each member of `flattened` that keeps a string `registry` finds too
/// long, at the first of the `block_entities` and `entities` of `array` that holds one.
pub(super) fn overlong_strings(
    flattened: &[(u32, &Member)],
    entities: &[(u32, Entity)],
    block_entities: &[(u32, BlockEntity)],
    array: &BlockArray,
    registry: &dyn TargetRegistry,
) -> Vec<Diagnostic> {
    let blocks = block_entities
        .iter()
        .map(|(member, entity)| (*member, entity.pos, Kept::BlockEntity(&entity.data)));
    let entities = entities
        .iter()
        .map(|(member, entity)| (*member, entity.block_pos, Kept::Entity(entity)));
    let mut refused = HashSet::new();
    blocks
        .chain(entities)
        .filter_map(|(member, cell, kept)| {
            let found = registry.overlong_string(kept)?;
            if !refused.insert(member) {
                return None;
            }
            let (_, member) = flattened[member as usize];
            Some(diag_overlong(member, array.at_cell(cell), &found))
        })
        .collect()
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
