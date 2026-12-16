//! Each struct's circuit laid under it, and which of its findings a run reports when it weighs
//! more than one edition.

use cairn_lang_core::block_array::{BlockArrayIr, TargetRegistry, lower_to_block_array};
use cairn_lang_core::error::Span;
use cairn_lang_core::intent::IntentModule;
use cairn_lang_core::resolve::resolve;
use cairn_lang_core::{Diagnostic, Edition, Severity};
use cairn_lang_redstone::{Diagnostic as CircuitDiagnostic, build_circuits, synthesize};

use crate::data_version::{ResolvedTarget, resolve_target};
use crate::registry::builtin_pack;

/// How far a run builds each struct's circuit for its findings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitStage {
    /// Synthesis alone, which reads the `logic` lines and bindings, takes no edition and lays
    /// nothing.
    Synthesized,
    /// Every pass, each circuit laid under its struct.
    Laid,
}

impl CircuitStage {
    /// The findings of building each struct's circuit in `built` as far as the stage goes, for
    /// `edition` with its ids read from `registry`, none when `built` holds an error.
    fn build(
        self,
        ir: &IntentModule,
        built: &mut BlockArrayIr,
        edition: Edition,
        registry: &dyn TargetRegistry,
    ) -> Vec<CircuitDiagnostic> {
        match self {
            Self::Synthesized => {
                synthesized(ir, built.diagnostics.iter().map(Diagnostic::severity))
            }
            Self::Laid => lay_circuits(ir, built, edition, registry),
        }
    }
}

/// What synthesizing each scope's `logic` lines and bindings finds, or nothing when `found`
/// holds an error, as [`lay_circuits`] lays nothing then.
#[must_use]
pub fn synthesized(
    ir: &IntentModule,
    found: impl IntoIterator<Item = Severity>,
) -> Vec<CircuitDiagnostic> {
    if found
        .into_iter()
        .any(|severity| severity == Severity::Error)
    {
        return Vec::new();
    }
    synthesize(ir).diagnostics
}

/// Lay each struct's circuit under it for `edition`, its ids read from `registry`, unless
/// `built` already holds an error: a member that failed to lower is not there to wire.
pub fn lay_circuits(
    ir: &IntentModule,
    built: &mut BlockArrayIr,
    edition: Edition,
    registry: &dyn TargetRegistry,
) -> Vec<CircuitDiagnostic> {
    if built
        .diagnostics
        .iter()
        .any(|d| d.severity() == Severity::Error)
    {
        return Vec::new();
    }
    build_circuits(ir, built, edition, Some(registry))
}

/// The circuit findings `cairn check` reports, each circuit built as far as `stage` goes: the
/// pinned edition's, at the pinned version when `target` names one it ships, or without a pin those
/// each edition raises at the same span and each edition's own, which touch a line only its build
/// reads (`spec/lint` "Error vs warning").
#[must_use]
pub fn check_circuits(
    ir: &IntentModule,
    edition: Option<Edition>,
    target: Option<&str>,
    stage: CircuitStage,
) -> Vec<CircuitDiagnostic> {
    EditionCircuits::build(ir, edition, target, stage).reported(ir)
}

/// The findings of building each struct's circuit for each edition a check weighs.
#[derive(Debug, Clone)]
pub struct EditionCircuits {
    /// Each weighed edition.
    editions: Vec<Edition>,
    /// The findings of each edition's build, in the order of `editions`.
    runs: Vec<Vec<CircuitDiagnostic>>,
}

impl EditionCircuits {
    /// The findings of building each struct's circuit as far as `stage` goes: for `edition` at the
    /// version `target` pins when it ships it, or for each edition at no version without one.
    #[must_use]
    pub fn build(
        ir: &IntentModule,
        edition: Option<Edition>,
        target: Option<&str>,
        stage: CircuitStage,
    ) -> Self {
        let resolved = edition
            .zip(target)
            .and_then(|(edition, target)| resolve_target(edition, target).ok());
        let pinned = resolved.as_ref().map(ResolvedTarget::mc_version);
        let editions = Edition::weighed(edition);
        let runs = editions
            .iter()
            .map(|&edition| {
                let registry = builtin_pack(edition).view(pinned);
                let mut built =
                    lower_to_block_array(ir, &resolve(ir, Some(edition)), Some(&registry));
                stage.build(ir, &mut built, edition, &registry)
            })
            .collect();
        Self { editions, runs }
    }

    /// The findings `cairn check` reports of these builds, as [`check_circuits`] says.
    #[must_use]
    pub fn reported(&self, ir: &IntentModule) -> Vec<CircuitDiagnostic> {
        let own_lines: Vec<Vec<&Span>> = self
            .editions
            .iter()
            .map(|&edition| ir.lines_read_only_by(edition))
            .collect();
        kept_findings(&self.runs, |run, finding| finding.touches(&own_lines[run]))
    }

    /// These builds read one edition at a time, or `None` when they weighed one edition alone.
    #[must_use]
    pub fn every_edition(&self) -> Option<EveryEdition<'_>> {
        let run = |edition: Edition| {
            self.editions
                .iter()
                .position(|&weighed| weighed == edition)
                .map(|at| &self.runs[at])
        };
        Some(EveryEdition {
            java: run(Edition::Java)?,
            bedrock: run(Edition::Bedrock)?,
        })
    }
}

/// The findings of building each struct's circuit for every edition at no version.
#[derive(Debug, Clone, Copy)]
pub struct EveryEdition<'a> {
    /// The findings of Java's build.
    java: &'a Vec<CircuitDiagnostic>,
    /// The findings of Bedrock's build.
    bedrock: &'a Vec<CircuitDiagnostic>,
}

impl EveryEdition<'_> {
    /// Each distinct finding of `edition`'s build, as a check pinned to it with no version reports
    /// them.
    #[must_use]
    pub fn of(self, edition: Edition) -> Vec<CircuitDiagnostic> {
        let run = match edition {
            Edition::Java => self.java,
            Edition::Bedrock => self.bedrock,
        };
        kept_findings(std::slice::from_ref(run), |_, _| true)
    }
}

/// Each distinct finding of `runs` that every other run raises with the same code at the same span.
#[must_use]
pub(crate) fn raised_by_each(runs: &[Vec<CircuitDiagnostic>]) -> Vec<CircuitDiagnostic> {
    kept_findings(runs, |_, _| false)
}

/// Each distinct finding of `runs` that `own` says is its run's own, or that every other run
/// raises with the same code at the same span.
fn kept_findings(
    runs: &[Vec<CircuitDiagnostic>],
    own: impl Fn(usize, &CircuitDiagnostic) -> bool,
) -> Vec<CircuitDiagnostic> {
    let mut kept: Vec<CircuitDiagnostic> = Vec::new();
    for (i, found) in runs.iter().enumerate() {
        for finding in found {
            let raised_by_each = runs
                .iter()
                .enumerate()
                .all(|(j, other)| j == i || other.iter().any(|o| same_place(o, finding)));
            if (own(i, finding) || raised_by_each) && !kept.contains(finding) {
                kept.push(finding.clone());
            }
        }
    }
    kept
}

/// Whether `a` and `b` are one finding: the same code at the same span.
#[must_use]
pub(crate) fn same_place(a: &CircuitDiagnostic, b: &CircuitDiagnostic) -> bool {
    a.code == b.code && a.span == b.span
}

#[cfg(test)]
mod tests;
