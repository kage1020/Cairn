//! `tavern.crn` places the defs of the furniture library, so the examples' load into the game
//! reads each placed def's blocks (`spec/components-editing-sites` "The furniture library").

use cairn_lang_core::ast::ValueKind;
use cairn_lang_core::intent::MemberRole;
use cairn_lang_core::{furniture, lower, parse};

use crate::common::read_example;

#[test]
fn the_tavern_places_every_def_of_the_furniture_library_but_the_wall_torch() {
    let module = parse(&read_example("tavern.crn")).expect("tavern.crn parses");
    let ir = lower(&module);
    let mut placed: Vec<&str> = ir
        .structs
        .iter()
        .flat_map(|scope| &scope.members)
        .filter(|member| matches!(member.role, MemberRole::Place))
        .filter_map(|member| match &member.arguments.get("use")?.value.kind {
            ValueKind::Ident(name) => Some(name.as_str()),
            _ => None,
        })
        .collect();
    placed.sort_unstable();
    placed.dedup();
    // Bedrock writes a wall torch as `torch`, which `cairn diff-blocks` compares as another block.
    let mut library: Vec<&str> = furniture::defs()
        .iter()
        .map(|def| def.name.as_str())
        .filter(|name| *name != "wall_torch")
        .collect();
    library.sort_unstable();
    assert_eq!(placed, library);
}
