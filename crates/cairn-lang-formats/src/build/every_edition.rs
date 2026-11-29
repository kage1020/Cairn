//! The errors an unpinned check adds when it reports no other error but every edition refuses the
//! source (`spec/lint` "Error vs warning").

use cairn_lang_core::ast::Module;
use cairn_lang_core::check::DiagnosticNote;
use cairn_lang_core::intent::IntentModule;
use cairn_lang_core::{Edition, Severity};

use super::circuits::check_circuits;
use super::finding::{Finding, Found};
use super::gate::build_diagnostics;
use super::lowering::check_lowering;

/// Each edition's errors as a check pinned to it reports them, noted with what `raised` says of
/// that edition, or none when `reported` holds an error or some edition raises none; an edition's
/// circuit findings count only with `circuits` and no other error.
#[must_use]
pub fn refused_by_every_edition(
    module: &Module,
    ir: &IntentModule,
    reported: impl IntoIterator<Item = Severity>,
    circuits: bool,
    raised: &dyn Fn(Edition) -> String,
) -> Vec<Found> {
    if reported
        .into_iter()
        .any(|severity| severity == Severity::Error)
    {
        return Vec::new();
    }
    let mut refused = Vec::new();
    for edition in Edition::weighed(None) {
        let lowering = check_lowering(ir, Some(edition), None).diagnostics;
        let mut errors: Vec<Found> =
            build_diagnostics(module, ir, Some(edition), &[edition], lowering)
                .into_iter()
                .map(Found::Core)
                .filter(|d| d.severity() == Severity::Error)
                .collect();
        if errors.is_empty() && circuits {
            errors.extend(
                check_circuits(ir, Some(edition), None)
                    .into_iter()
                    .map(Found::Circuit)
                    .filter(|d| d.severity() == Severity::Error),
            );
        }
        if errors.is_empty() {
            return Vec::new();
        }
        let note = DiagnosticNote {
            span: None,
            message: format!(
                "{}; every edition refuses this source, each with errors of its own",
                raised(edition)
            ),
        };
        for error in &mut errors {
            match error {
                Found::Core(d) => d.notes.push(note.clone()),
                Found::Circuit(d) => d.notes.push(note.clone()),
            }
        }
        refused.extend(errors);
    }
    refused
}

#[cfg(test)]
mod tests;
