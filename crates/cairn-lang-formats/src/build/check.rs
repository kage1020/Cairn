//! What `cairn check` reports on a source, with each circuit laid, or only synthesized as the
//! language server asks.

use cairn_lang_core::ast::Module;
use cairn_lang_core::{Edition, Severity, lower};

use super::circuits::{CircuitStage, EditionCircuits};
use super::every_edition::refused_by_every_edition;
use super::finding::{Finding, Found};
use super::gate::build_diagnostics;
use super::lowering::{CheckLowering, check_lowering};
use crate::data_version::UnsupportedTarget;

/// What [`check_source`] found, and what the run owes a refusal for.
#[derive(Debug)]
pub struct Checked {
    /// Every finding, in the order the passes ran.
    pub findings: Vec<Found>,
    /// Scopes that produced no voxels at the pinned target, empty without one.
    pub dropped_scopes: Vec<String>,
    /// How many scopes lowered at the pinned target, so the refusal can say "1 of 2"; 0 without
    /// one.
    pub built_scopes: usize,
    /// Why the target did not resolve.
    pub unsupported: Option<UnsupportedTarget>,
}

/// The findings of `cairn check`'s passes on `module`, with `edition` and `target` pinned or not,
/// each struct's circuit built as far as `circuits` goes, and with no edition each edition's errors
/// noted with what `raised` says of it when every edition refuses the source.
#[must_use]
pub fn check_source(
    module: &Module,
    edition: Option<Edition>,
    target: Option<&str>,
    circuits: CircuitStage,
    raised: &dyn Fn(Edition) -> String,
) -> Checked {
    let ir = lower(module);
    let CheckLowering {
        diagnostics: lowering,
        dropped_scopes,
        built_scopes,
        unsupported,
    } = check_lowering(&ir, edition, target);
    let mut findings: Vec<Found> =
        build_diagnostics(module, &ir, edition, &Edition::weighed(edition), lowering)
            .into_iter()
            .map(Found::Core)
            .collect();
    // A member that failed to lower is not there for the circuit to wire.
    let built = (!findings.iter().any(|d| d.severity() == Severity::Error))
        .then(|| EditionCircuits::build(&ir, edition, target, circuits));
    if let Some(built) = &built {
        findings.extend(built.reported(&ir).into_iter().map(Found::Circuit));
        if edition.is_none() {
            let refused = refused_by_every_edition(
                module,
                &ir,
                findings.iter().map(Found::severity),
                built,
                raised,
            );
            findings.extend(refused);
        }
    }
    Checked {
        findings,
        dropped_scopes,
        built_scopes,
        unsupported,
    }
}

#[cfg(test)]
mod tests;
