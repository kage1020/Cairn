//! The findings a command must report before it builds anything: a parse failure, or `check`'s,
//! `@intended_targets` weighed per edition, then the lowering's.

use cairn_lang_core::ast::Module;
use cairn_lang_core::check::{LineStarts, check_with_intended_targets};
use cairn_lang_core::intent::IntentModule;
use cairn_lang_core::{Diagnostic, Edition, ParseError, diagnose_parse_failure};

use crate::registry::{BuiltinEditions, builtin_version_tables};

/// Every diagnostic a command must report, in the order the passes ran: `check`'s, which include
/// the resolver's, with `@intended_targets` weighed in each edition of `asked`, then `lowering`'s.
#[must_use]
pub fn build_diagnostics(
    module: &Module,
    ir: &IntentModule,
    edition: Option<Edition>,
    asked: &[Edition],
    lowering: Vec<Diagnostic>,
) -> Vec<Diagnostic> {
    let mut combined = check_with_intended_targets(
        module,
        ir,
        edition,
        asked,
        &builtin_version_tables(),
        &BuiltinEditions,
    );
    combined.extend(lowering);
    combined
}

/// The `E_PARSE` a command reports for `err`, a block id a slot row binds answered with the token
/// each edition's built-in pack reads it as.
#[must_use]
pub fn parse_failure(source: &str, lines: &LineStarts, err: &ParseError) -> Diagnostic {
    diagnose_parse_failure(source, lines, err, &BuiltinEditions)
}
