use super::*;

const LIBRARY_SOURCE: &str = "\
theme furniture:
  slot table_leg -> @oak_fence

def table size=1x1:
  fill id=leg mat_slot=table_leg from=0,0,0 to=0,0,0

def fireplace size=3x1:
  fill id=left mat_slot=table_leg from=0,0,0 to=0,2,0
";

fn found(rows: &str, list: &List) -> Vec<String> {
    let text = format!("## Furniture\n\n| Name | Size |\n|---|---|\n{rows}\n## Next\n");
    compare("authoring.md", &text, "Furniture", "the library", list)
        .iter()
        .map(|finding| finding.render(RULE.name))
        .collect()
}

#[test]
fn a_list_that_gives_every_def_its_size_has_no_finding() {
    assert_eq!(
        found(
            "| `table` | `1x1` |\n| `fireplace` | `3x1` |\n",
            &defs(LIBRARY_SOURCE)
        ),
        Vec::<String>::new()
    );
}

#[test]
fn a_row_that_differs_from_the_source_and_a_def_without_one_are_findings() {
    assert_eq!(
        found("| `table`, `sofa` | `1x2` |\n", &defs(LIBRARY_SOURCE)),
        [
            "authoring.md:5: authoring-lists: `## Furniture` gives `table` no `1x1`, as the \
             library has it",
            "authoring.md:5: authoring-lists: `## Furniture` lists `sofa`, which the library does \
             not have",
            "authoring.md: authoring-lists: `## Furniture` has no row for `fireplace`, which the \
             library has as `3x1`",
        ]
    );
}

#[test]
fn a_catalog_gives_the_tokens_that_name_a_purpose_by_their_canonical_block() {
    let catalog = r#"{"entries": [
        {"token": "wood.dark", "block": "dark_oak_planks"},
        {"token": "roof.warm_wood", "block": "stairs", "canonical": "oak_stairs"},
        {"token": "door.default", "block": "oak_door"}
    ]}"#;
    assert_eq!(
        purposes(catalog),
        Ok(List::from([
            ("@wood.dark".to_owned(), "dark_oak_planks".to_owned()),
            ("@roof.warm_wood".to_owned(), "oak_stairs".to_owned()),
        ]))
    );
}
