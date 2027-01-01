//! What the path of a block id says about the block, whichever namespace spells it.

/// The path of `id`, without its namespace.
pub(super) fn path_of(id: &str) -> &str {
    id.rsplit_once(':').map_or(id, |(_, path)| path)
}

/// Whether `id` names a bed block: its path is `bed` or ends in `_bed`.
pub(super) fn is_bed(id: &str) -> bool {
    let path = path_of(id);
    path == "bed" || path.ends_with("_bed")
}
