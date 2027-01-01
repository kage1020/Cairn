//! Block ids as the structure backends write them and the Java readers read them.

/// Whether `id` is a `namespace:path` id with both sides non-empty, not an unresolved token.
pub(crate) fn is_concrete_id(id: &str) -> bool {
    let mut parts = id.splitn(2, ':');
    let ns = parts.next().unwrap_or("");
    let path = parts.next();
    matches!(path, Some(p) if !ns.is_empty() && !p.is_empty())
}

/// `id` as Java reads a resource location, in `namespace` when it names none or an empty one.
pub(crate) fn namespaced(namespace: &str, id: &str) -> String {
    match id.split_once(':') {
        Some(("", path)) => format!("{namespace}:{path}"),
        Some(_) => id.to_owned(),
        None => format!("{namespace}:{id}"),
    }
}

#[cfg(test)]
mod tests {
    use super::namespaced;

    #[test]
    fn an_id_naming_no_namespace_or_an_empty_one_is_read_in_the_given_one() {
        assert_eq!(
            ["stone", ":stone", "minecraft:stone", "cairn:block_1", ""]
                .map(|id| namespaced("minecraft", id)),
            [
                "minecraft:stone",
                "minecraft:stone",
                "minecraft:stone",
                "cairn:block_1",
                "minecraft:",
            ],
        );
    }
}
