//! Every member keyword is written by an example, so the Minecraft load check reads what each
//! builds.

use std::collections::BTreeSet;

use cairn_lang_core::intent::{Member, known_keywords};
use cairn_lang_core::resolve::{form_word, member_form};

use crate::common::{examples, ir};

/// Keywords no example writes: a `raw_fill` writes its block as a `raw_block` does, which
/// `cloister.crn` writes.
const UNWRITTEN: &[&str] = &["raw_fill"];

/// Add the keyword of each of `members`, and of each member nested under one, to `written`.
fn collect(members: &[Member], written: &mut BTreeSet<String>) {
    for member in members {
        written.insert(member.role.keyword().to_owned());
        collect(&member.children.members, written);
    }
}

#[test]
fn the_examples_write_every_member_keyword_but_the_unwritten_ones() {
    let mut written = BTreeSet::new();
    for (_, source) in examples() {
        let module = ir(&source);
        let bodies = (module.structs.iter().map(|scope| &scope.members))
            .chain(module.defs.iter().map(|def| &def.members))
            .chain(module.sites.iter().map(|site| &site.placements));
        for members in bodies {
            collect(members, &mut written);
        }
        // A `hologram` is built as the member form its theme binds.
        let forms = module.themes.iter().flat_map(|theme| theme.slots.values());
        for bound in forms.filter(|bound| member_form(&bound.value).is_some()) {
            written.insert(form_word(&bound.value));
        }
    }
    let expected: BTreeSet<String> = known_keywords()
        .iter()
        .filter(|keyword| !UNWRITTEN.contains(keyword))
        .map(|keyword| (*keyword).to_owned())
        .collect();
    assert_eq!(written, expected);
}
