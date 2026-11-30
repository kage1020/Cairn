//! What `cairn check` reports on a source, which the language server reports too while it pins no
//! target.

use cairn_lang_core::ast::Module;
use cairn_lang_core::intent::IntentModule;
use cairn_lang_core::{Edition, Severity};

use super::circuits::{CircuitStage, check_circuits, synthesized};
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

/// What `cairn check` reports on `module`, whose Intent IR is `ir`, with `edition` and `target`
/// pinned or not, each struct's circuit built as far as `circuits` goes, and with no edition each
/// edition's errors noted with what `raised` says of it when every edition refuses the source.
#[must_use]
pub fn check_source(
    module: &Module,
    ir: &IntentModule,
    edition: Option<Edition>,
    target: Option<&str>,
    circuits: CircuitStage,
    raised: &dyn Fn(Edition) -> String,
) -> Checked {
    let CheckLowering {
        diagnostics: lowering,
        dropped_scopes,
        built_scopes,
        unsupported,
    } = check_lowering(ir, edition, target);
    let mut findings: Vec<Found> =
        build_diagnostics(module, ir, edition, &Edition::weighed(edition), lowering)
            .into_iter()
            .map(Found::Core)
            .collect();
    let circuit_findings = match circuits {
        CircuitStage::Synthesized => synthesized(ir, findings.iter().map(Found::severity)),
        // A member that failed to lower is not there for the circuit to wire.
        CircuitStage::Laid if findings.iter().any(|d| d.severity() == Severity::Error) => {
            Vec::new()
        }
        CircuitStage::Laid => check_circuits(ir, edition, target),
    };
    findings.extend(circuit_findings.into_iter().map(Found::Circuit));
    if edition.is_none() {
        // Synthesis reads no edition, so its errors are among those reported already.
        let refused = refused_by_every_edition(
            module,
            ir,
            findings.iter().map(Found::severity),
            circuits == CircuitStage::Laid,
            raised,
        );
        findings.extend(refused);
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
