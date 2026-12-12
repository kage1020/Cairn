//! Sentence fragments shared by the diagnostic builders in `check` and `resolve`.

use indexmap::IndexMap;

use crate::ast::{Arg, Value, ValueKind};
use crate::ids::{shown_text, windows_device_names_listed};
use crate::intent::ValueWithSpan;

/// Render `items` as an English list — `a`, `a and b`, `a, b, and c` — or `None` when empty.
pub(crate) fn and_list(items: &[String]) -> Option<String> {
    join_list(items, "and")
}

/// Render `items` as an English alternation — `a`, `a or b`, `a, b, or c`.
pub(crate) fn or_list(items: &[String]) -> Option<String> {
    join_list(items, "or")
}

fn join_list(items: &[String], conjunction: &str) -> Option<String> {
    Some(match items.split_last()? {
        (last, []) => last.clone(),
        (last, [only]) => format!("{only} {conjunction} {last}"),
        (last, head) => format!("{}, {conjunction} {last}", head.join(", ")),
    })
}

/// The note on `name`, the `subject` that is an artifact file's stem, refused as a Windows device.
pub(crate) fn windows_device_name_note(subject: &str, noun: &str, name: &str) -> String {
    let renamed = format!("{name}_1");
    // Only a string literal can carry a superscript digit.
    let renamed = if renamed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        renamed
    } else {
        format!("\"{renamed}\"")
    };
    format!(
        "{subject} is the stem of the artifact file written into `--out`, and Windows reserves \
         {devices}, in any letter case, as device names, so the {noun} is refused on every host, \
         not only on Windows; rename it, for example to `{renamed}`",
        devices = windows_device_names_listed(),
    )
}

/// Render a `KEYWORD[attrs]` selector from its attributes, one value per key, in source order.
pub(crate) fn selector_text(keyword: &str, attrs: &IndexMap<String, ValueWithSpan>) -> String {
    bracketed(
        keyword,
        attrs
            .iter()
            .map(|(key, value)| (key.as_str(), &value.value)),
    )
}

/// Render a `KEYWORD[attrs]` selector with every attribute its line writes, a repeated key each
/// time, in one bracket.
pub(crate) fn written_selector_text(keyword: &str, attrs: &[Arg]) -> String {
    bracketed(
        keyword,
        attrs.iter().map(|arg| (arg.key.as_str(), &arg.value)),
    )
}

fn bracketed<'a>(keyword: &str, attrs: impl Iterator<Item = (&'a str, &'a Value)>) -> String {
    let rendered: Vec<String> = attrs
        .map(|(key, value)| format!("{key}={}", value_text(value)))
        .collect();
    format!("{keyword}[{}]", rendered.join(","))
}

/// Render a value as the surface grammar spells it, a string literal's unshown characters escaped.
fn value_text(value: &Value) -> String {
    match &value.kind {
        ValueKind::Ident(name) => name.clone(),
        ValueKind::Bool(flag) => flag.to_string(),
        ValueKind::Int(number) => number.to_string(),
        ValueKind::Size { w, h } => format!("{w}x{h}"),
        ValueKind::Coord { x, y, z } => format!("{x},{y},{z}"),
        ValueKind::Token(token) => format!("@{token}"),
        ValueKind::Decimal(text) | ValueKind::BlockId(text) | ValueKind::Nbt(text) => text.clone(),
        ValueKind::DotRef(reference) => reference.to_string(),
        ValueKind::Str(text) => format!("\"{}\"", shown_text(text)),
        ValueKind::List(items) => {
            let rendered: Vec<String> = items.iter().map(value_text).collect();
            format!("[{}]", rendered.join(","))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{and_list, or_list, selector_text, value_text};
    use crate::{lower, parse};

    fn of(items: &[&str]) -> Option<String> {
        let owned: Vec<String> = items.iter().map(|s| (*s).to_owned()).collect();
        and_list(&owned)
    }

    fn either_of(items: &[&str]) -> Option<String> {
        let owned: Vec<String> = items.iter().map(|s| (*s).to_owned()).collect();
        or_list(&owned)
    }

    #[test]
    fn every_arity_reads() {
        assert_eq!(of(&[]), None);
        assert_eq!(of(&["a"]).as_deref(), Some("a"));
        assert_eq!(of(&["a", "b"]).as_deref(), Some("a and b"));
        assert_eq!(of(&["a", "b", "c"]).as_deref(), Some("a, b, and c"));
        assert_eq!(of(&["a", "b", "c", "d"]).as_deref(), Some("a, b, c, and d"));
    }

    #[test]
    fn every_arity_reads_with_the_other_conjunction() {
        assert_eq!(either_of(&[]), None);
        assert_eq!(either_of(&["a"]).as_deref(), Some("a"));
        assert_eq!(either_of(&["a", "b"]).as_deref(), Some("a or b"));
        assert_eq!(either_of(&["a", "b", "c"]).as_deref(), Some("a, b, or c"));
    }

    #[test]
    fn every_value_kind_renders_as_written() {
        let written = "@cairn 2026.06\n\ntheme t:\n  \
             window[id=front,class=\"small\",y=2,sym=true,size=2x2,\
             mat_slot=@oak_planks,tags=[a,b],port=inside.front] -> frame=@spruce_wood\n";
        let module = parse(written).expect("parses");
        let ir = lower(&module);
        let rule = &ir.themes[0].selectors[0];
        let rendered: Vec<String> = rule
            .attrs
            .iter()
            .map(|(key, value)| format!("{key}={}", value_text(&value.value)))
            .collect();
        assert_eq!(
            rendered,
            [
                "id=front",
                "class=\"small\"",
                "y=2",
                "sym=true",
                "size=2x2",
                "mat_slot=@oak_planks",
                "tags=[a,b]",
                "port=inside.front",
            ],
        );
        assert_eq!(
            selector_text(&rule.keyword, &rule.attrs),
            "window[id=front,class=\"small\",y=2,sym=true,size=2x2,\
             mat_slot=@oak_planks,tags=[a,b],port=inside.front]",
        );
    }

    #[test]
    fn a_string_value_quotes_what_would_not_read_as_itself_as_its_escape() {
        let module = parse("theme t:\n  door[id=\"ev\u{202e}il\",class=\"a b\"] -> frame=@a\n")
            .expect("parses");
        let ir = lower(&module);
        let rule = &ir.themes[0].selectors[0];
        assert_eq!(
            selector_text(&rule.keyword, &rule.attrs),
            "door[id=\"ev\\u{202e}il\",class=\"a b\"]",
        );
    }

    #[test]
    fn an_empty_selector_keeps_its_brackets() {
        let module = parse("theme t:\n  window[] -> frame=@a\n").expect("parses");
        let ir = lower(&module);
        let rule = &ir.themes[0].selectors[0];
        assert_eq!(selector_text(&rule.keyword, &rule.attrs), "window[]");
    }
}
