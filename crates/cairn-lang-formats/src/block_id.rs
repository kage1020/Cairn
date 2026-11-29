//! Block ids as the structure backends write them and the Java readers read them.

/// Whether `id` is a `namespace:path` id with both sides non-empty, not an unresolved token.
pub(crate) fn is_concrete_id(id: &str) -> bool {
    let mut parts = id.splitn(2, ':');
    let ns = parts.next().unwrap_or("");
    let path = parts.next();
    matches!(path, Some(p) if !ns.is_empty() && !p.is_empty())
}

/// `id` as Java reads a stored block id, with `minecraft` for a namespace it leaves out.
pub(crate) fn namespaced(id: &str) -> String {
    if id.contains(':') {
        id.to_owned()
    } else {
        format!("minecraft:{id}")
    }
}
