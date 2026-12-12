//! Source text → LSP diagnostics, from the pipeline `cairn check` runs, or `cairn compile` for a
//! pinned target, with each struct's circuit synthesized and not laid.

use cairn_lang_core::check::LineStarts;
use cairn_lang_core::{Module, Severity, diagnose_parse_failure, parse};
use cairn_lang_formats::build::check::check_source;
use cairn_lang_formats::build::circuits::{CircuitStage, synthesized};
use cairn_lang_formats::build::finding::{Finding, Found};
use cairn_lang_formats::build::lowering::{Gated, gate_for_target};
use cairn_lang_formats::registry::BuiltinEditions;

use crate::line_index::LineIndex;
use crate::pin::{Pin, PinnedTarget};

/// The findings of `parse → lower → check` on `source`, of block-array lowering against what
/// `pin` pins, and of synthesizing its `logic` lines and bindings, as diagnostics in the document
/// at `uri`.
#[must_use]
pub fn compute_diagnostics(
    uri: &lsp_types::Uri,
    source: &str,
    pin: &Pin,
) -> Vec<lsp_types::Diagnostic> {
    let index = LineIndex::new(source);
    let module = match parse(source) {
        Ok(module) => module,
        Err(err) => {
            let lines = LineStarts::new(source);
            let diagnostic = Found::Core(diagnose_parse_failure(
                source,
                &lines,
                &err,
                Some(&BuiltinEditions),
            ));
            return vec![to_lsp_diagnostic(uri, source, &index, &diagnostic)];
        }
    };
    findings(&module, pin)
        .iter()
        .map(|d| to_lsp_diagnostic(uri, source, &index, d))
        .collect()
}

/// What `cairn check` reports on `module` with `pin`'s edition, or, for a target, what
/// `cairn compile` refuses on before it writes anything, circuits synthesized and not laid.
fn findings(module: &Module, pin: &Pin) -> Vec<Found> {
    let edition = match pin {
        Pin::Nothing => None,
        Pin::Edition(edition) => Some(*edition),
        Pin::Target(target) => return findings_at_target(module, target),
    };
    check_source(
        module,
        edition,
        None,
        CircuitStage::Synthesized,
        &|edition| format!("raised with `cairn.edition` set to `{edition}`"),
    )
    .findings
}

/// What `cairn compile` refuses on at `target` before it writes anything, its circuits synthesized
/// and not laid.
fn findings_at_target(module: &Module, target: &PinnedTarget) -> Vec<Found> {
    let Gated {
        ir,
        block_ir,
        floor_refusal,
        ..
    } = gate_for_target(
        module,
        target.edition(),
        Some(target.resolved()),
        &|version| format!("set `cairn.target` to {version}"),
    );
    let mut found: Vec<Found> = block_ir.diagnostics.into_iter().map(Found::Core).collect();
    let circuits = synthesized(&ir, found.iter().map(Found::severity));
    found.extend(circuits.into_iter().map(Found::Circuit));
    found.extend(floor_refusal.map(Found::Core));
    found
}

/// Map one finding into the LSP shape.
fn to_lsp_diagnostic(
    uri: &lsp_types::Uri,
    source: &str,
    index: &LineIndex,
    finding: &Found,
) -> lsp_types::Diagnostic {
    let data = match finding {
        Found::Core(d) => d.data.as_ref(),
        Found::Circuit(_) => None,
    };
    let severity = match finding.severity() {
        Severity::Error => lsp_types::DiagnosticSeverity::ERROR,
        Severity::Warning => lsp_types::DiagnosticSeverity::WARNING,
    };
    let mut message = finding.primary().to_owned();
    let mut related = Vec::new();
    for note in finding.notes() {
        if let Some(span) = &note.span {
            related.push(lsp_types::DiagnosticRelatedInformation {
                location: lsp_types::Location {
                    uri: uri.clone(),
                    range: index.range(source, span),
                },
                message: note.message.clone(),
            });
        } else {
            message.push_str("\nnote: ");
            message.push_str(&note.message);
        }
    }
    lsp_types::Diagnostic {
        range: index.range(source, finding.span()),
        severity: Some(severity),
        code: Some(lsp_types::NumberOrString::String(
            finding.code_str().to_owned(),
        )),
        source: Some("cairn".to_owned()),
        message,
        related_information: (!related.is_empty()).then_some(related),
        data: data.and_then(|data| {
            // Logged rather than dropped silently, since a quick-fix reads this payload.
            match serde_json::to_value(data) {
                Ok(value) => Some(value),
                Err(err) => {
                    eprintln!("cairn-lsp: dropping unserialisable diagnostic data payload: {err}");
                    None
                }
            }
        }),
        ..lsp_types::Diagnostic::default()
    }
}

#[cfg(test)]
mod tests;
