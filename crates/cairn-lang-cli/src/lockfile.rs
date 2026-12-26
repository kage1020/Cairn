//! The lockfile a compile writes, and what it says about the one it replaces.

use std::path::Path;

use cairn_lang_core::block_array::BlockArrayIr;
use cairn_lang_core::ids::shown_text;
use cairn_lang_core::lock::{
    LOCK_SCHEMA_VERSION, LockError, LockInputs, LockPlacement, LockTarget, LockWalkway, Lockfile,
    LockfileRead, MemberSensitivity, hash_resolved_ir, hash_source,
};
use cairn_lang_core::resolve::{
    FloorPlacement, FloorVerdict, SemanticSensitiveFinding, compare_versions,
};
use cairn_lang_core::{CAIRN_VERSION, Edition};
use cairn_lang_formats::data_version::ResolvedTarget;
use cairn_lang_formats::registry::{builtin_constraints, builtin_pack};

/// The findings of each member of `block_ir` the constraint catalog lists as meaning something
/// else across a boundary version of `edition`, the edition `target` is a version of.
pub(crate) fn sensitive_members(
    block_ir: &BlockArrayIr,
    edition: Edition,
    target: &ResolvedTarget,
) -> Vec<Vec<SemanticSensitiveFinding>> {
    builtin_pack(edition)
        .view(Some(target.mc_version()))
        .semantic_sensitive(builtin_constraints(), block_ir)
}

/// Warn where the lockfile at `lock_path` records another target than this build's, whose
/// [`sensitive_members`] are `sensitive`, or cannot be read, as `spec/versioning-editions`
/// "Provenance and lock" does.
pub(crate) fn report_previous_target(
    lock_path: &Path,
    edition: Edition,
    target: &ResolvedTarget,
    sensitive: &[Vec<SemanticSensitiveFinding>],
) {
    let path = lock_path.display();
    let previous = match LockfileRead::from_path(lock_path) {
        Ok(Some(previous)) => previous,
        Ok(None) => return,
        Err(err) => {
            errln!(
                "warning: {path}: the existing lockfile could not be read ({}), so its target is \
                 not compared with this build's",
                LockError::from(err),
            );
            return;
        }
    };
    match previous {
        LockfileRead::Valid(previous) => {
            report_target_change(
                &previous.target,
                previous.verified,
                sensitive,
                edition,
                target,
            );
        }
        LockfileRead::RefusedIdentifier(refused) => {
            errln!(
                "warning: {path}: the existing lockfile records an identifier this build refuses \
                 ({}) but is otherwise valid, as one an earlier Cairn wrote would be; it is being \
                 replaced",
                refused.error,
            );
            report_target_change(
                &refused.target,
                refused.verified,
                sensitive,
                edition,
                target,
            );
        }
        LockfileRead::NewerSchema { found, supported } => errln!(
            "warning: {path}: the existing lockfile is schema version {found} and this build reads \
             {supported}; it was written by a newer Cairn and is being replaced",
        ),
        LockfileRead::Invalid(err) => errln!(
            "warning: {path}: the existing lockfile could not be read ({err}), so its target is \
             not compared with this build's; replacing it",
        ),
    }
}

/// Warn where `recorded`, the previous lockfile's target, differs from this build's, wording it as
/// one nothing verified unless `verified`, and naming the members of `sensitive` whose boundary
/// lies between the two.
fn report_target_change(
    recorded: &LockTarget,
    verified: bool,
    sensitive: &[Vec<SemanticSensitiveFinding>],
    edition: Edition,
    target: &ResolvedTarget,
) {
    let now = LockTarget {
        edition,
        mc_version: target.mc_version().to_owned(),
        data_version: target.version_int(),
    };
    if is_same_target(recorded, &now) {
        return;
    }
    let show_edition = recorded.edition != now.edition;
    let (said, unverified) = if verified {
        ("verified", "")
    } else {
        ("recorded", " (not verified)")
    };
    errln!(
        "W_PREVIOUSLY_VERIFIED_TARGET: {said} for {}{unverified}, now {}.",
        describe_verified(recorded, show_edition),
        describe_now(&now, show_edition),
    );
    let listed: Vec<String> = sensitive
        .iter()
        .filter_map(|findings| {
            let crossed = crossed(findings, recorded, edition, target);
            let first = crossed.first()?;
            let changes: Vec<String> = crossed.iter().map(|finding| change(finding)).collect();
            Some(format!(
                "{} ({})",
                shown_text(&first.member),
                changes.join(", ")
            ))
        })
        .collect();
    if listed.is_empty() {
        return;
    }
    errln!(
        "W_SEMANTIC_SENSITIVITY: {} member{} may resolve differently: {}",
        listed.len(),
        if listed.len() == 1 { "" } else { "s" },
        listed.join(", "),
    );
}

/// Whether two targets are one, their labels read as `spec/versioning-editions` "The target is a
/// compile-time parameter" reads them: `1.21.0` is `1.21`.
fn is_same_target(a: &LockTarget, b: &LockTarget) -> bool {
    a.edition == b.edition
        && a.data_version == b.data_version
        && compare_versions(&a.mc_version, &b.mc_version).is_eq()
}

/// What `finding` says changes, and where: `item format at 1.20.5`.
fn change(finding: &SemanticSensitiveFinding) -> String {
    format!("{} at {}", finding.reason, finding.boundary_version)
}

/// The findings of `sensitive`, all of `edition`, whose boundary `target` and `recorded` lie on
/// different sides of; every one when `recorded` names no release of the edition's table, and none
/// when it is of the other edition.
fn crossed<'s>(
    sensitive: &'s [SemanticSensitiveFinding],
    recorded: &LockTarget,
    edition: Edition,
    target: &ResolvedTarget,
) -> Vec<&'s SemanticSensitiveFinding> {
    if recorded.edition != edition {
        return Vec::new();
    }
    let order = builtin_pack(edition).version_order();
    let before = match order.place(&recorded.mc_version) {
        FloorPlacement::At(key) => Some(key),
        FloorPlacement::BelowEvery | FloorPlacement::AboveEvery | FloorPlacement::Unplaceable => {
            None
        }
    };
    let after = order
        .key_of(target.mc_version())
        .expect("a resolved target is a row of its edition's version order");
    let below = |boundary: &str, key| order.verdict(boundary, key) == FloorVerdict::Below;
    sensitive
        .iter()
        .filter(|finding| {
            before.is_none_or(|before| {
                below(&finding.boundary_version, before) != below(&finding.boundary_version, after)
            })
        })
        .collect()
}

/// A lock's target in its verified spelling, `1.20.4/DataVersion 3700`, led by the edition when
/// `show_edition`.
pub(crate) fn describe_verified(target: &LockTarget, show_edition: bool) -> String {
    let field = match target.edition {
        Edition::Java => "DataVersion",
        Edition::Bedrock => "block version",
    };
    format!(
        "{}{}/{} {}",
        edition_prefix(target, show_edition),
        target.mc_version,
        field,
        target.data_version,
    )
}

/// The right half of the warning: `1.21.4/4189`.
fn describe_now(target: &LockTarget, show_edition: bool) -> String {
    format!(
        "{}{}/{}",
        edition_prefix(target, show_edition),
        target.mc_version,
        target.data_version,
    )
}

fn edition_prefix(target: &LockTarget, show_edition: bool) -> String {
    if show_edition {
        format!("{} ", target.edition.as_str())
    } else {
        String::new()
    }
}

pub(crate) fn build_lockfile(
    source: &str,
    block_ir: &BlockArrayIr,
    edition: Edition,
    target: &ResolvedTarget,
) -> Result<Lockfile, cairn_lang_core::lock::HashError> {
    Ok(Lockfile {
        lock_schema_version: LOCK_SCHEMA_VERSION,
        source_hash: hash_source(source),
        cairn_version: CAIRN_VERSION.to_owned(),
        target: LockTarget {
            edition,
            mc_version: target.mc_version().to_owned(),
            data_version: target.version_int(),
        },
        inputs: LockInputs {
            registry_pack_hash: target.registry_pack().bytes_hash().clone(),
            constraint_catalog_hash: builtin_constraints().hash().clone(),
        },
        resolved_ir_hash: hash_resolved_ir(block_ir)?,
        verified: true,
        member_version_sensitivity: sensitive_members(block_ir, edition, target)
            .iter()
            .flatten()
            .map(|finding| MemberSensitivity {
                id: finding.member.clone(),
                reason: change(finding),
            })
            .collect(),
        placements: block_ir
            .placements
            .values()
            .map(|p| LockPlacement {
                site: p.site.clone(),
                id: p.place_id.clone(),
                def: p.source_def.clone(),
                theme: p.theme.clone(),
                origin: [p.origin.0, p.origin.1, p.origin.2],
                dims: [p.dims.x, p.dims.y, p.dims.z],
            })
            .collect(),
        walkways: block_ir
            .walkways
            .values()
            .map(|walkway| {
                let dims = walkway.footprint.to_dims_y1();
                LockWalkway {
                    site: walkway.site.clone(),
                    from: walkway.from.clone(),
                    to: walkway.to.clone(),
                    path_material: walkway.path_material.clone(),
                    origin: [walkway.origin.0, walkway.origin.1, walkway.origin.2],
                    dims: [dims.x, dims.y, dims.z],
                }
            })
            .collect(),
    })
}
