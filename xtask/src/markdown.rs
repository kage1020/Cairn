//! Just enough Markdown for the rules: sections, fences, headings, table rows and code spans.
//!
//! Fences and headings are read by `cairn-lang-docs`, whose reading `site-parity` holds to the
//! built site's.

pub use cairn_lang_docs::{heading, lines};

/// The numbered lines of the first level-`level` section whose title matches, fences left out.
pub fn section(
    text: &str,
    level: usize,
    title_matches: impl Fn(&str) -> bool,
) -> Option<Vec<(usize, &str)>> {
    let mut found: Option<Vec<(usize, &str)>> = None;
    for (index, line) in lines(text).enumerate() {
        if line.fenced {
            continue;
        }
        if let Some((depth, title)) = heading(line.text) {
            if found.is_some() && depth <= level {
                break;
            }
            if found.is_none() && depth == level && title_matches(title) {
                found = Some(Vec::new());
                continue;
            }
        }
        if let Some(lines) = &mut found {
            lines.push((index + 1, line.text));
        }
    }
    found
}

/// The text inside each code span of `text`, whose backticks pair up.
pub fn code_spans(text: &str) -> impl Iterator<Item = &str> {
    text.split('`').skip(1).step_by(2)
}

/// Whether `line` is a table row.
pub fn is_row(line: &str) -> bool {
    line.trim_start().starts_with('|')
}

/// Whether `line` is the `|---|` row under a table's header.
fn is_delimiter_row(line: &str) -> bool {
    is_row(line) && line.contains('-') && line.trim().chars().all(|c| "|-: ".contains(c))
}

/// The table rows among `lines`, without the header and `|---|` row a table opens with.
pub fn body_rows<'a>(lines: &[(usize, &'a str)]) -> Vec<(usize, &'a str)> {
    lines
        .chunk_by(|(above, row), (below, next)| above + 1 == *below && is_row(row) && is_row(next))
        .flat_map(|table| match table {
            [_, (_, second), body @ ..] if is_delimiter_row(second) => body,
            [(_, first), ..] if is_row(first) => table,
            _ => &[],
        })
        .copied()
        .collect()
}

/// The code spans in the first cell of a table row, or why the cell does not read as a list of them.
pub fn first_cell_spans(row: &str) -> Result<Vec<&str>, String> {
    let row = row.trim();
    let cell = row.strip_prefix('|').unwrap_or(row);
    let cell = cell.split('|').next().unwrap_or_default().trim();
    if !cell.matches('`').count().is_multiple_of(2) {
        return Err(format!(
            "unpaired backtick in a table row's first cell: {row:?}; close each code span"
        ));
    }
    let bare = cell
        .split('`')
        .step_by(2)
        .flat_map(|text| text.split([',', '、', '/']))
        .map(str::trim)
        .find(|text| !text.is_empty());
    if let Some(bare) = bare {
        return Err(format!(
            "a table row's first cell writes `{bare}` outside a code span; write each name as a \
             code span, separate them with `,`, `、` or `/`, and move other text to a later cell"
        ));
    }
    let spans: Vec<&str> = code_spans(cell).map(str::trim).collect();
    if spans.is_empty() {
        return Err(format!(
            "a table row's first cell names nothing: {row:?}; name the row's entry in a code span"
        ));
    }
    Ok(spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    const README: &str = "\
# crate

## Public API

Prose with `a::B` is not a row.

| Item | Role |
|---|---|
| `tag::Tag` / `tag::List` | Two items. |
| `tag::Kind`、`tag::Id` | Two more. |

```text
| `fenced::Row` | Not a row. |
```

### Details

| `nested::Row` | A subsection belongs to its section. |

## Next

| `next::Row` | Another section. |
";

    fn rows(text: &str) -> Vec<&str> {
        body_rows(&section(text, 2, |title| title == "Public API").unwrap())
            .into_iter()
            .flat_map(|(_, line)| first_cell_spans(line).unwrap())
            .collect()
    }

    #[test]
    fn a_section_runs_to_the_next_heading_of_its_level_and_skips_fences() {
        assert_eq!(
            rows(README),
            [
                "tag::Tag",
                "tag::List",
                "tag::Kind",
                "tag::Id",
                "nested::Row"
            ]
        );
    }

    #[test]
    fn a_heading_inside_a_fence_is_not_a_heading() {
        let text = "## A\n```md\n## B\n```\n| `a` |\n";
        assert_eq!(section(text, 2, |title| title == "B"), None);
        assert_eq!(
            section(text, 2, |title| title == "A").unwrap(),
            [(5, "| `a` |")]
        );
    }

    #[test]
    fn a_fence_closes_only_on_a_bare_marker_run_as_long_as_its_opening() {
        let text = "## A\n````\n```crn\n## B\n```\n````\n| `a` |\n";
        assert_eq!(section(text, 2, |title| title == "B"), None);
        assert_eq!(
            section(text, 2, |title| title == "A").unwrap(),
            [(7, "| `a` |")]
        );
    }

    #[test]
    fn a_tables_header_and_delimiter_are_not_body_rows() {
        let lines = [
            (1, "| Item | Role |"),
            (2, "|:---|---:|"),
            (3, "| `a` | One. |"),
            (4, "| - | A dash. |"),
            (5, ""),
            (6, "| `b` | No header. |"),
            (7, "| | |"),
            (8, "|---|---|"),
            (9, "Prose."),
            (10, "| Item | Role |"),
            (12, "|---|---|"),
        ];
        assert_eq!(
            body_rows(&lines),
            [
                (3, "| `a` | One. |"),
                (4, "| - | A dash. |"),
                (6, "| `b` | No header. |"),
                (7, "| | |"),
                (8, "|---|---|"),
                (10, "| Item | Role |"),
                (12, "|---|---|"),
            ]
        );
    }

    #[test]
    fn a_first_cell_that_is_not_a_list_of_code_spans_is_refused() {
        let bare = |text: &str| {
            format!(
                "a table row's first cell writes `{text}` outside a code span; write each name as \
                 a code span, separate them with `,`, `、` or `/`, and move other text to a later \
                 cell"
            )
        };
        let nothing = |row: &str| {
            format!(
                "a table row's first cell names nothing: {row:?}; name the row's entry in a code \
                 span"
            )
        };
        for (row, error) in [
            (
                "| `tag::Tag`, `tag::List | x |",
                "unpaired backtick in a table row's first cell: \"| `tag::Tag`, `tag::List | x \
                 |\"; close each code span"
                    .to_owned(),
            ),
            ("| `tag::Tag`, tag::List | x |", bare("tag::List")),
            ("| tag::Tag | x |", bare("tag::Tag")),
            ("| `tag::Tag` and `tag::List` | x |", bare("and")),
            ("| | x |", nothing("| | x |")),
            ("| , | x |", nothing("| , | x |")),
        ] {
            assert_eq!(first_cell_spans(row), Err(error));
        }
    }
}
