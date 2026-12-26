//! What a finding another target would clear says to do where the stamp of a structure file pins
//! the target (`spec/ecosystem-interop` "The report").

use cairn_lang_core::block_array::{
    BlockArrayIr, BlockIdSet, BlockState, DeclaredElsewhere, DomainFault, OutOfDomain,
    PaintingLookup, StampedFile, StateDomain, TargetRegistry, UnmappedState, lower_to_block_array,
};
use cairn_lang_core::{DiagnosticCode, Edition, lower, parse, resolve};

use crate::common::findings;

/// The versions of the edition, each with those a file saved at it can be stamped with.
const STAMPS: [(&str, &[&str]); 5] = [
    ("1.0", &["1.0"]),
    ("2.0", &["2.0"]),
    ("3.0", &["3.0"]),
    ("4.0", &["4.0", "5.0"]),
    ("5.0", &["4.0", "5.0"]),
];

/// `java 2.0`, pinned by the stamp of `s.nbt`, beside versions that take what it does not.
struct Stamped {
    file: StampedFile,
    ids: Vec<String>,
    /// The other versions that take the block, the state or the painting a line names.
    others: Vec<String>,
}

impl Stamped {
    fn beside(others: &[&str]) -> Self {
        let owned = |versions: &[&str]| versions.iter().map(|v| (*v).to_owned()).collect();
        Self {
            file: StampedFile {
                name: "s.nbt".to_owned(),
                edition: Edition::Java,
                mc_version: "2.0".to_owned(),
                stamps: STAMPS
                    .iter()
                    .map(|(target, stamps)| ((*target).to_owned(), owned(stamps)))
                    .collect(),
            },
            ids: vec!["minecraft:lamp".to_owned(), "minecraft:stone".to_owned()],
            others: owned(others),
        }
    }
}

impl TargetRegistry for Stamped {
    fn lookup(&self, _token: &str) -> Option<BlockState> {
        None
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        Some(BlockIdSet::new("java 2.0", &self.ids))
    }

    fn stamped_file(&self) -> Option<&StampedFile> {
        Some(&self.file)
    }

    fn declared_elsewhere(&self, _id: &str) -> Option<DeclaredElsewhere> {
        let (before, after) = self
            .others
            .iter()
            .cloned()
            .partition(|v| v.as_str() < "2.0");
        DeclaredElsewhere::among(Edition::Java, before, after)
    }

    fn state_domain(&self, state: &BlockState) -> StateDomain {
        let outside = state.properties.get("lit").map(|value| OutOfDomain {
            key: "lit".to_owned(),
            value: value.clone(),
            fault: DomainFault::UnknownProperty {
                properties: Vec::new(),
            },
            valid_at: self.others.clone(),
        });
        StateDomain::Checked(outside.into_iter().collect())
    }

    fn unmapped_state(&self, state: &BlockState) -> Option<UnmappedState> {
        (state.id == "minecraft:lamp").then(|| UnmappedState {
            registry: "java 2.0".to_owned(),
            reason: "its map has no lamp".to_owned(),
            mapped_at: self.others.clone(),
        })
    }

    fn painting(&self, _variant: &str) -> PaintingLookup {
        PaintingLookup::Unknown {
            registry: "java 2.0".to_owned(),
            known: vec!["kebab".to_owned()],
            elsewhere: self.others.clone(),
        }
    }
}

fn lowered_beside(source: &str, others: &[&str]) -> BlockArrayIr {
    let module = parse(source).unwrap_or_else(|e| panic!("parse failed: {e}\nsource:\n{source}"));
    let ir = lower(&module);
    lower_to_block_array(&ir, &resolve(&ir, None), Some(&Stamped::beside(others)))
}

/// The notes of the one finding, `code`, of `source` at the stamp, `others` taking what it names.
fn notes(source: &str, code: DiagnosticCode, others: &[&str]) -> Vec<String> {
    let out = lowered_beside(source, others);
    let found = findings(source, &out);
    let [(raised, _, _, notes)] = found.as_slice() else {
        panic!("one finding: {found:#?}");
    };
    assert_eq!(*raised, code);
    notes.iter().map(|note| (*note).to_owned()).collect()
}

fn floored(block: &str) -> String {
    format!("theme t:\n  slot f -> @{block}\n\nstruct s size=3x3\n  floor mat_slot=f\n")
}

#[test]
fn an_undeclared_id_is_replaced_or_the_file_saved_where_every_stamp_it_can_get_writes_it() {
    for (others, written, save) in [
        (
            &["3.0", "4.0", "5.0"][..],
            "the first target that writes `minecraft:vane` is java 3.0",
            ", or save `s.nbt` at java 3.0",
        ),
        (
            &["4.0", "5.0"],
            "the first target that writes `minecraft:vane` is java 4.0",
            ", or save `s.nbt` at java 4.0",
        ),
        (
            &["5.0"],
            "the first target that writes `minecraft:vane` is java 5.0",
            "",
        ),
        (
            &["1.0"],
            "the last target that writes `minecraft:vane` is java 1.0",
            ", or save `s.nbt` at java 1.0",
        ),
        (
            &["1.0", "3.0"],
            "java 1.0 writes `minecraft:vane` before this target and 3.0 after it",
            ", or save `s.nbt` at java 3.0",
        ),
        (
            &["1.0", "5.0"],
            "java 1.0 writes `minecraft:vane` before this target and 5.0 after it",
            ", or save `s.nbt` at java 1.0",
        ),
    ] {
        assert_eq!(
            notes(&floored("vane"), DiagnosticCode::UnknownId, others),
            [format!(
                "{written}, and the source is built at the stamp of `s.nbt`, java 2.0: pick a \
                 block java 2.0 has{save}"
            )],
            "{others:?}",
        );
    }
}

#[test]
fn a_state_the_stamp_does_not_take_is_corrected_or_the_file_saved_again() {
    for (others, fix) in [
        (
            &["3.0", "4.0"][..],
            "`lit=true` is valid at 3.0, 4.0: save `s.nbt` at java 3.0, or remove `lit` from the \
             state literal",
        ),
        (
            &["5.0"],
            "`lit=true` is valid at 5.0: remove `lit` from the state literal",
        ),
    ] {
        assert_eq!(
            notes(
                &floored("stone[lit=true]"),
                DiagnosticCode::StateDomain,
                others
            ),
            [fix],
        );
    }
}

#[test]
fn a_state_with_no_form_at_the_stamp_is_rebound_or_the_file_saved_again() {
    for (others, fix) in [
        (
            &["3.0"][..],
            "save `s.nbt` at java 3.0, whose state map carries the block, or bind the material \
             to a block java 2.0 has a form for",
        ),
        (&[], "bind the material to a block java 2.0 has a form for"),
    ] {
        assert_eq!(
            notes(&floored("lamp"), DiagnosticCode::StateUnmapped, others),
            [fix],
        );
    }
}

#[test]
fn a_painting_the_stamp_lacks_is_replaced_or_the_file_saved_again() {
    let source = "theme t:\n  slot f -> @stone\n\nstruct s size=5x5\n  walls mat_slot=f height=3\n  \
                  painting at=inside.back offset=2 y=1 variant=dennis\n";
    for (others, fix) in [
        (
            &["3.0"][..],
            "`dennis` is a painting of 3.0: save `s.nbt` at java 3.0, or pick another",
        ),
        (&["5.0"], "`dennis` is a painting of 5.0: pick another"),
    ] {
        assert_eq!(notes(source, DiagnosticCode::InvalidMember, others), [fix]);
    }
}

#[test]
fn a_file_saved_within_the_admitted_versions_is_never_stamped_outside_them() {
    let all = ["1.0", "3.0", "4.0", "5.0"].map(str::to_owned);
    let resaved = |admitted: &[&str]| {
        let file = Stamped::beside(&[]).file.saved_within(admitted);
        file.resave_at(&all).map(str::to_owned)
    };
    assert_eq!(resaved(&["1.0", "2.0", "3.0"]), Some("3.0".to_owned()));
    assert_eq!(resaved(&["1.0", "2.0", "4.0"]), Some("1.0".to_owned()));
    assert_eq!(resaved(&["2.0", "4.0", "5.0"]), Some("4.0".to_owned()));
    assert_eq!(resaved(&["2.0", "4.0"]), None);
}
