//! A pinned target held to the version floors its edition's build declares
//! (`spec/versioning-editions` "The declared floor is enforced").

use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticData, DiagnosticNote};
use crate::edition::Edition;
use crate::resolve::{FloorOrigin, VersionFloor, versions_satisfying};
use crate::version::{FloorPlacement, FloorVerdict, VersionOrder};

use super::VersionTables;

/// The finding that refuses `target` for `floors`, or `None` when every floor admits it.
///
/// `floors` and `other_floors` are the floors builds of `edition` and of the other edition are
/// held to, and `pin_target` words how the front end's user pins a version, as `--target 1.21.4`.
///
/// # Panics
///
/// When every floor is placeable and `target` names no row of `edition`'s table.
#[must_use]
pub fn weigh_target(
    floors: &[VersionFloor],
    other_floors: &[VersionFloor],
    edition: Edition,
    target: &str,
    tables: &VersionTables<'_>,
    pin_target: &dyn Fn(&str) -> String,
) -> Option<Diagnostic> {
    if floors.is_empty() {
        return None;
    }
    let order = (tables.order_of)(edition);
    // No higher target meets a floor the table cannot place, so it is named ahead of any cap.
    if let Some(floor) = floors
        .iter()
        .find(|floor| order.place(&floor.version) == FloorPlacement::Unplaceable)
    {
        return Some(requires_unorderable(
            floor,
            other_floors,
            edition,
            &order,
            tables.order_of,
        ));
    }
    let key = order
        .key_of(target)
        .unwrap_or_else(|| panic!("`{target}` is not a row of {edition}'s version table"));
    let below = floors
        .iter()
        .find(|floor| order.verdict(&floor.version, key) == FloorVerdict::Below)?;
    let targetable = (tables.targetable_of)(edition);
    let valid = versions_satisfying(&order, floors, &targetable);
    let (floor, offer) = if valid.is_empty() {
        // Lowering a floor some target meets would leave the build refused all the same.
        // INVARIANT(structural): the floors are lower bounds on one order, so the highest is above
        // `target` and every target, or the newest target would meet them all.
        let blocking = floors
            .iter()
            .find(|floor| {
                order.verdict(&floor.version, key) == FloorVerdict::Below
                    && versions_satisfying(&order, std::slice::from_ref(*floor), &targetable)
                        .is_empty()
            })
            .expect("with no valid target, the highest floor is above the target and every target");
        (
            blocking,
            edition_meeting(other_floors, edition.other(), tables),
        )
    } else {
        (below, None)
    };
    Some(version_cap(
        floor,
        edition,
        target,
        valid,
        &targetable,
        offer,
        pin_target,
    ))
}

/// `edition`, when one of its targets meets every floor of `floors`, the floors its build is held
/// to.
fn edition_meeting(
    floors: &[VersionFloor],
    edition: Edition,
    tables: &VersionTables<'_>,
) -> Option<Edition> {
    let order = (tables.order_of)(edition);
    let meets = |label: &String| {
        order.key_of(label).is_some_and(|key| {
            floors
                .iter()
                .all(|floor| order.verdict(&floor.version, key) == FloorVerdict::Satisfied)
        })
    };
    (tables.targetable_of)(edition)
        .iter()
        .any(meets)
        .then_some(edition)
}

/// `E_VERSION_CAP`: `target` is below `floor`, `valid` holds the targets every floor admits, and
/// `offer` is the other edition when `valid` is empty and a target of it meets every floor its
/// build is held to.
fn version_cap(
    floor: &VersionFloor,
    edition: Edition,
    target: &str,
    valid: Vec<&str>,
    targetable: &[String],
    offer: Option<Edition>,
    pin_target: &dyn Fn(&str) -> String,
) -> Diagnostic {
    let mut notes = spanless(floor.inheritance().into_iter().collect());
    if let FloorOrigin::Def(name) = &floor.origin {
        notes.extend(floor.edits.iter().map(|edit| DiagnosticNote {
            span: Some(edit.clone()),
            message: format!(
                "this `edit` sets `use={name}`, so the `place` it selects builds `def {name}` and \
                 inherits its floor"
            ),
        }));
    }
    let keyword = floor.keyword();
    if let Some(lowest) = valid.first() {
        notes.push(spanless_note(format!(
            "valid {edition} targets: {}",
            valid.join(", ")
        )));
        notes.push(spanless_note(format!(
            "fix: {}, or lower the {keyword} floor",
            pin_target(lowest),
        )));
    } else {
        // `latest` is a `--target` value too, so it is listed with the versions.
        notes.push(spanless_note(format!(
            "supported {edition} targets: {}, latest; none meets every floor this build is held to",
            targetable.join(", "),
        )));
        notes.push(spanless_note(match offer {
            Some(other) => format!("fix: lower the {keyword} floor, or build against {other}"),
            None => format!("fix: lower the {keyword} floor"),
        }));
    }
    Diagnostic {
        code: DiagnosticCode::VersionCap,
        span: floor.span.clone(),
        primary: format!(
            "{} requires {} (target {target})",
            floor.declarer(),
            floor.rendered(),
        ),
        notes,
        data: Some(DiagnosticData::VersionCap {
            edition: edition.as_str().to_owned(),
            target: target.to_owned(),
            floor: floor.rendered(),
            valid: valid.into_iter().map(str::to_owned).collect(),
        }),
    }
}

/// `E_REQUIRES_UNORDERABLE`: `floor` names no release `order` holds, `other_floors` being the
/// floors a build of the other edition is held to.
fn requires_unorderable(
    floor: &VersionFloor,
    other_floors: &[VersionFloor],
    edition: Edition,
    order: &VersionOrder,
    order_of: &dyn Fn(Edition) -> VersionOrder,
) -> Diagnostic {
    let mut notes: Vec<String> = floor.inheritance().into_iter().collect();
    notes.push(match order.neighbours(&floor.version) {
        (Some(below), Some(above)) => format!(
            "{edition} ships {below} and then {above}, and nothing between them; Cairn orders \
             versions by DataVersion and a label that names no release has none",
        ),
        _ => format!(
            "{edition} releases: {}",
            order
                .rows()
                .map(|(label, _)| label)
                .collect::<Vec<_>>()
                .join(", "),
        ),
    });
    // An edition scope is offered only where a build of the other edition is held to the floor and
    // that edition names the label; elsewhere the floor would go inert.
    let other = edition.other();
    if other_floors.iter().any(|held| held.span == floor.span)
        && order_of(other).place(&floor.version).names_release()
    {
        notes.push(format!(
            "`{}` is a {other} release; if that is the numbering this floor is written in, say so",
            floor.version,
        ));
        notes.push(format!(
            "fix: `{} {other} version>={}`, or name a {edition} release",
            floor.keyword().trim_matches('`'),
            floor.version,
        ));
    } else {
        notes.push(format!("fix: name a {edition} release"));
    }
    Diagnostic {
        code: DiagnosticCode::RequiresUnorderable,
        span: floor.span.clone(),
        primary: format!(
            "{} requires {}, which names no {edition} release",
            floor.declarer(),
            floor.rendered(),
        ),
        notes: spanless(notes),
        data: None,
    }
}

fn spanless(messages: Vec<String>) -> Vec<DiagnosticNote> {
    messages.into_iter().map(spanless_note).collect()
}

fn spanless_note(message: String) -> DiagnosticNote {
    DiagnosticNote {
        span: None,
        message,
    }
}
