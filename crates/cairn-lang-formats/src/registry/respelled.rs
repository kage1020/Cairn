//! How a version writes a canonical token whose id its `blocks` table does not declare for the
//! token's own block, trying the pack's tables in the order `spec/materials-themes` "Mappings
//! across version and edition" gives.

use super::aliases::AliasIndex;
use super::blocks::BlocksIndex;
use super::states::StateMapIndex;

/// How a version writes a canonical block it does not write under the token's own id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Respelled<'a> {
    /// The version declares this other spelling of the block's `aliases` group.
    Renamed(&'a str),
    /// The version writes another Java block under the token's id, and this one as this Bedrock
    /// block.
    Displaced(&'a str),
    /// The version's state map writes the Java block as Bedrock blocks of its own.
    Apart,
}

/// How `version` writes the canonical block `id` names: where it declares `id` for another block, as
/// the Bedrock block its state map gives; else under the one spelling of its alias group it
/// declares, or apart through its state map. `None` when it writes the block under `id`, has no
/// `blocks` table, or writes it no way.
pub(crate) fn respelled_at<'a>(
    blocks: &'a BlocksIndex,
    aliases: &'a AliasIndex,
    states: Option<&'a StateMapIndex>,
    version: &str,
    id: &str,
) -> Option<Respelled<'a>> {
    let ids = blocks.ids_for(version)?;
    let states = states.and_then(|states| states.at(version));
    if ids.binary_search_by(|known| known.as_str().cmp(id)).is_ok() {
        return states?.displaced(id).map(Respelled::Displaced);
    }
    if let Some(spelling) = aliases.renamed(blocks, ids, id) {
        return Some(Respelled::Renamed(spelling));
    }
    states?.writes_apart(id).then_some(Respelled::Apart)
}
