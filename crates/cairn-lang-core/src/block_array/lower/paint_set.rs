//! The paint set of a body: its members with every `level` and `raw_repeat` flattened, and the
//! sections they stand in.

use crate::diagnostic::Diagnostic;
use crate::intent::{Member, MemberRole};

use crate::block_array::args::diag_deferred_member_noted;
use crate::block_array::geometry::Plot;
use crate::block_array::level::level_place;

use super::repeat::{Repeats, diag_empty_repeat, read_repeat};
use super::roof_kind::roof_line_refused;

/// A part of a body with a footprint, walls and a roof of its own: the body with the `level`s
/// that stand on its whole footprint, or one `level` that writes a footprint.
#[derive(Debug, Clone, Copy)]
pub(super) struct Section<'a> {
    /// The `level` that writes the footprint, `None` for the body.
    pub(super) level: Option<&'a Member>,
    /// The row its members are measured from, outside a `level` of the body.
    pub(super) base: u32,
    /// Its columns, from the low corner of the body's `size=`.
    pub(super) footprint: Plot,
}

/// The members of a body that lowering builds.
#[derive(Default)]
pub(super) struct PaintSet<'a> {
    /// Each member with its level's `y` offset, in the order a canvas numbers them.
    pub(super) members: Vec<(u32, &'a Member)>,
    /// Per member, its section's index in [`Self::sections`].
    pub(super) section_of: Vec<usize>,
    /// The body's sections, its own first and each `level`'s in source order.
    pub(super) sections: Vec<Section<'a>>,
    /// The copies of each raw member a `raw_repeat` holds.
    pub(super) repeats: Repeats,
}

impl<'a> PaintSet<'a> {
    /// The paint set of a body of `size`, reporting each `level` and `raw_repeat` its own line
    /// keeps from building.
    ///
    /// Sizing reads the same list, so the volume and the paint agree on which members count.
    pub(super) fn of(
        members: &'a [Member],
        size: (u32, u32),
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Self {
        let mut set = Self {
            sections: vec![Section {
                level: None,
                base: 0,
                footprint: Plot::of_size(size),
            }],
            ..Self::default()
        };
        let roofed_at = roofed_at(members, size);
        for member in members {
            if !matches!(member.role, MemberRole::Level) {
                set.push(0, member, 0, diagnostics);
                continue;
            }
            let place = match level_place(member, size) {
                Ok(place) => place,
                Err(refusal) => {
                    // `check` refuses a level with members under it and no row as
                    // `E_UNSUPPORTED_NESTING`.
                    if member.level_row().is_some() || member.children.members.is_empty() {
                        diagnostics.push(*refusal);
                    }
                    continue;
                }
            };
            let section = place.footprint.map_or(0, |footprint| {
                set.sections.push(Section {
                    level: Some(member),
                    base: place.y,
                    footprint,
                });
                set.sections.len() - 1
            });
            for child in &member.children.members {
                // `check` refuses a level inside a level as `E_UNSUPPORTED_NESTING`.
                if matches!(child.role, MemberRole::Level) {
                    continue;
                }
                let over_a_lower_storey =
                    section == 0 && matches!(child.role, MemberRole::Roof) && place.y != roofed_at;
                if over_a_lower_storey {
                    // A roof's own line is read first, so the deferral hides none of its faults.
                    if !roof_line_refused(child, diagnostics) {
                        diagnostics.push(diag_deferred_member_noted(
                            child,
                            "a `roof` over a lower storey is not yet supported",
                            &lower_roof_note(roofed_at),
                        ));
                    }
                    continue;
                }
                set.push(place.y, child, section, diagnostics);
            }
        }
        set
    }

    /// Add `member` at `y_offset` to `section`, or for a `raw_repeat`, the raw members under it
    /// with its copies.
    fn push(
        &mut self,
        y_offset: u32,
        member: &'a Member,
        section: usize,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if !matches!(member.role, MemberRole::RawRepeat) {
            self.members.push((y_offset, member));
            self.section_of.push(section);
            return;
        }
        let repeat = match read_repeat(member) {
            Ok(repeat) => repeat,
            Err(refusal) => {
                diagnostics.push(*refusal);
                return;
            }
        };
        // `check` refuses any other line under a `raw_repeat` as `E_UNSUPPORTED_NESTING`.
        let held = || {
            let children = member.children.members.iter();
            children.filter(|child| child.role.is_repeatable())
        };
        if held().next().is_none() {
            diagnostics.push(diag_empty_repeat(member));
            return;
        }
        for child in held() {
            self.repeats.insert(child.span.start, repeat);
            self.members.push((y_offset, child));
            self.section_of.push(section);
        }
    }

    /// The members of each section, in [`Self::sections`] order, each with its level's `y` offset.
    pub(super) fn by_section(&self) -> Vec<Vec<(u32, &'a Member)>> {
        let mut sections = vec![Vec::new(); self.sections.len()];
        for (&member, &section) in self.members.iter().zip(&self.section_of) {
            sections[section].push(member);
        }
        sections
    }
}

/// The `y` offset of the `roof` members built over the body's own footprint: `0` while the body
/// writes one, else that of the highest `level` on that footprint that does.
fn roofed_at(members: &[Member], size: (u32, u32)) -> u32 {
    let offset_of = |member: &Member| match member.role {
        MemberRole::Roof => Some(0),
        MemberRole::Level => member
            .children
            .members
            .iter()
            .any(|child| matches!(child.role, MemberRole::Roof))
            .then(|| level_place(member, size).ok())
            .flatten()
            .filter(|place| place.footprint.is_none())
            .map(|place| place.y),
        _ => None,
    };
    let offsets: Vec<u32> = members.iter().filter_map(offset_of).collect();
    if offsets.contains(&0) {
        return 0;
    }
    offsets.into_iter().max().unwrap_or(0)
}

/// The note on a `roof` left unbuilt for the one written at `roofed_at`.
fn lower_roof_note(roofed_at: u32) -> String {
    let built = match roofed_at {
        0 => "the `roof` in the body".to_owned(),
        y => format!("the `roof` under `level y={y}`"),
    };
    format!(
        "a `roof` seats on the tallest walls of its footprint, and this one has {built}; remove \
         this one, lay it with a `fill`, or give its storey a footprint of its own with \
         `level at=x,y,z size=WxH`"
    )
}
