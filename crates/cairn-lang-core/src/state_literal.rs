//! A state literal as a token or block id folds it in, `head[key=value,...]`, read back into its
//! pairs.

use indexmap::IndexMap;

/// `folded` split into the text before its state literal and the literal's pairs, in written
/// order, a malformed pair skipped.
pub(crate) fn split_folded(folded: &str) -> (&str, IndexMap<String, String>) {
    let Some((head, tail)) = folded.split_once('[') else {
        return (folded, IndexMap::new());
    };
    let body = tail.strip_suffix(']').unwrap_or(tail);
    let mut pairs = IndexMap::new();
    for pair in body.split(',') {
        if let Some((key, value)) = pair.trim().split_once('=') {
            pairs.insert(key.trim().to_owned(), value.trim().to_owned());
        }
    }
    (head, pairs)
}
