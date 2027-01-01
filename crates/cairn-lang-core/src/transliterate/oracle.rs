//! Compiling a written source at the stamped target, the check every transliteration passes.

use crate::block_array::{BlockArrayIr, TargetRegistry, lower_to_block_array};
use crate::diagnostic::{Diagnostic, Severity};
use crate::{check, lower, parse, resolve};

use super::{Stamp, TransliterateError};

/// The block arrays a source compiles to, with the warnings compiling it raised.
pub(super) struct Built {
    pub(super) ir: BlockArrayIr,
    pub(super) warnings: Vec<Diagnostic>,
}

/// `source` checked and lowered for `stamp`'s edition against `registry`, as `cairn compile`
/// builds it.
///
/// # Errors
///
/// [`TransliterateError::Miswritten`] when `source` does not parse or a scope it asks for holds no
/// block, and [`TransliterateError::Refused`] when any pass raises an error.
pub(super) fn compile(
    source: &str,
    stamp: &Stamp,
    registry: &dyn TargetRegistry,
) -> Result<Built, TransliterateError> {
    let module = parse(source).map_err(|error| TransliterateError::Miswritten {
        reason: format!("does not parse: {}", error.user_message()),
    })?;
    let edition = stamp.edition;
    let ir = lower(&module);
    let mut findings = check(&module, &ir, Some(edition));
    let resolution = resolve(&ir, Some(edition));
    let mut built = lower_to_block_array(&ir, &resolution, Some(registry));
    findings.append(&mut built.diagnostics);
    let (errors, warnings): (Vec<Diagnostic>, Vec<Diagnostic>) = findings
        .into_iter()
        .partition(|finding| finding.severity() == Severity::Error);
    if !errors.is_empty() {
        return Err(TransliterateError::Refused {
            target: format!("{edition} {}", stamp.mc_version),
            saved_there: stamp.saved_there,
            source: source.to_owned(),
            errors,
        });
    }
    if let Some(scope) = built.dropped_scopes(&resolution).first() {
        return Err(TransliterateError::Miswritten {
            reason: format!(
                "lowers `{scope}` to air and structure voids alone, which does not build \
                 (`E_PARTIAL_BUILD`)"
            ),
        });
    }
    Ok(Built {
        ir: built,
        warnings,
    })
}
