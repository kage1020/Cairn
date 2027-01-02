use super::*;

static REFERENCE_PAGE: Page = Page::new(
    "spec/syntax",
    "Syntax",
    "\
## 5.6 Keyword reference

- **`struct`.** One building.
- **`id=`.** The member's name.
- **`floor`.** One layer.
- **`roof`.** A roof.
  - **`kind=`.** Its shape.
  - **`slope_to=`.** The wall it rises toward.
- **`villager`.** A villager.
  - **`at=`.** Its cell.
",
);

fn found(markdown: &str) -> Vec<String> {
    let table = table(markdown).expect("a member table");
    compare("authoring.md", &table, &referenced(&REFERENCE_PAGE))
        .iter()
        .map(|finding| finding.render(RULE.name))
        .collect()
}

#[test]
fn a_table_whose_rows_together_hold_every_key_has_no_finding() {
    let markdown = "\
```
floor mat_slot=floor
```

```text
floor   mat_slot!=SLOT
roof    kind!=gable|flat mat_slot=(kind=any words)|SLOT
roof    kind!=shed
        slope_to!=SIDE id!=NAME
```

```
walls height=3
```
";
    assert_eq!(found(markdown), Vec::<String>::new());
}

#[test]
fn a_row_or_a_key_only_one_of_the_two_lists_is_a_finding() {
    let markdown = "\
```text
floor   mat_slot!=SLOT depth=1
rof     kind!=gable
villager at!=FACE
```
";
    assert_eq!(
        found(markdown),
        [
            "authoring.md: member-table: the member table gives `floor` the key `depth=`, which \
             the keyword reference does not list under it; correct the key or drop it",
            "authoring.md: member-table: the member table has a row `rof`, which the keyword \
             reference has no entry for; correct the keyword or drop the row",
            "authoring.md: member-table: the member table has no row `roof`, which the keyword \
             reference has an entry for; add one, or name it in the rule's `ELSEWHERE` if a house \
             does without it",
            "authoring.md: member-table: the member table has a row `villager`, which the rule's \
             `ELSEWHERE` says it leaves out; take it out of that list",
        ]
    );
}

#[test]
fn a_key_no_row_of_its_keyword_holds_is_a_finding() {
    assert_eq!(
        found("```text\nfloor mat_slot!=SLOT\nroof  kind!=gable\n```\n"),
        [
            "authoring.md: member-table: the member table gives `roof` no `slope_to=`, which the \
             keyword reference lists under it; add it to a `roof` row"
        ]
    );
}

#[test]
fn a_page_without_the_table_has_none() {
    assert_eq!(table("```\nwalls height=3\n```\n"), None);
}
