//! `cairn lower`: the block-array IR of a source, as an ASCII slice dump, JSON or debug output.

use std::path::Path;
use std::process::ExitCode;

use cairn_lang_core::block_array::{
    BlockArray, BlockArrayIr, findings_under_guards, lower_to_block_array,
};
use cairn_lang_core::check::LineStarts;
use cairn_lang_core::intent::{IntentModule, circuit_lines};
use cairn_lang_core::resolve::resolve;
use cairn_lang_core::{Edition, Severity, lower};
use cairn_lang_formats::build::circuits::lay_circuits;
use cairn_lang_formats::build::finding::{Finding, Found};
use cairn_lang_formats::build::gate::build_diagnostics;
use cairn_lang_formats::build::run_level::unsupported_target;
use cairn_lang_formats::data_version::{ResolvedTarget, resolve_target};
use cairn_lang_formats::registry::{BuiltinEditions, builtin_pack};

use crate::cli::LowerFormat;
use crate::pipeline::load_module;
use crate::report::{print_json, report_diagnostics, report_failure_document, report_run_level};

pub(crate) fn run_lower(
    file: &Path,
    edition: Option<Edition>,
    target: Option<&str>,
    format: LowerFormat,
) -> ExitCode {
    let (source, module) = match load_module(file, format.failure_report()) {
        Ok(loaded) => loaded,
        Err(code) => return code,
    };
    // clap refuses `--target` without `--edition` (`spec/compilation` "Target axes"). An unshipped
    // target lowers unpinned, as `cairn check` does, so the source's findings come before it.
    let resolved = edition
        .zip(target)
        .map(|(edition, target)| resolve_target(edition, target));
    let pinned = resolved
        .as_ref()
        .and_then(|resolved| resolved.as_ref().ok());
    let ir = lower(&module);
    let resolution = resolve(&ir, edition);
    let asked = Edition::weighed(edition);
    let registry = builtin_pack(edition.unwrap_or(Edition::Java))
        .view(pinned.map(ResolvedTarget::mc_version))
        .standing_for(&asked);
    let mut block_ir = lower_to_block_array(&ir, &resolution, Some(&registry));
    // With no edition pinned the guarded lines are left out, but an error on one still fails the
    // command.
    if edition.is_none() {
        block_ir
            .diagnostics
            .extend(findings_under_guards(&ir, &BuiltinEditions));
    }
    // Check findings lead, ahead of the lowering deferrals they cascade into.
    block_ir.diagnostics = build_diagnostics(
        &module,
        &ir,
        edition,
        &asked,
        std::mem::take(&mut block_ir.diagnostics),
    );
    let circuits = edition.map_or_else(Vec::new, |edition| {
        lay_circuits(&ir, &mut block_ir, edition, &registry)
    });
    let findings: Vec<Found> = block_ir
        .diagnostics
        .iter()
        .cloned()
        .map(Found::Core)
        .chain(circuits.into_iter().map(Found::Circuit))
        .collect();

    let lines = LineStarts::new(&source);
    let unsupported = resolved
        .as_ref()
        .and_then(|resolved| resolved.as_ref().err())
        .map(unsupported_target);
    // Refuse before printing: `> ir.json` gets the failure document, not IR of a rejected source.
    if unsupported.is_some() || findings.iter().any(|d| d.severity() == Severity::Error) {
        let code = report_failure_document(file, &source, format.failure_report(), &findings);
        if let Some(refusal) = &unsupported {
            report_run_level(file, &source, &lines, refusal);
        }
        return code;
    }

    // Warnings go to stderr as text in every format.
    report_diagnostics(file, &source, &lines, &findings);
    if edition.is_none() {
        report_left_out(&ir);
    }

    match format {
        LowerFormat::Ascii => {
            print_block_ir_ascii(&block_ir);
            ExitCode::SUCCESS
        }
        LowerFormat::Json => match print_json("block-array IR", &block_ir) {
            Ok(()) => ExitCode::SUCCESS,
            Err(code) => code,
        },
        LowerFormat::Debug => {
            outln!("{block_ir:#?}");
            ExitCode::SUCCESS
        }
    }
}

/// The notes saying what a lowering with no edition pinned leaves out.
fn report_left_out(ir: &IntentModule) {
    let guarded = ir.guarded_members().len();
    if guarded > 0 {
        errln!(
            "note: no edition is pinned here, so the {guarded} {} under `@edition` guards {} \
             left out; `cairn lower --edition E` lowers the ones E's guards hold",
            if guarded == 1 { "member" } else { "members" },
            if guarded == 1 { "is" } else { "are" },
        );
    }
    let circuits = circuit_lines(ir).iter().filter(|line| line.is_ok()).count();
    if circuits > 0 {
        errln!(
            "note: no edition is pinned here, so the {} left out; `cairn lower --edition E` lays \
             the ones E builds",
            if circuits == 1 {
                "circuit of the scope with a `circuit` line is".to_owned()
            } else {
                format!("circuits of the {circuits} scopes with a `circuit` line are")
            },
        );
    }
}

fn print_block_ir_ascii(block_ir: &BlockArrayIr) {
    if block_ir.structures.is_empty() {
        outln!("(no structures lowered)");
        return;
    }
    for (key, array) in &block_ir.structures {
        outln!(
            "{key}  dims={}x{}x{}",
            array.dims.x,
            array.dims.y,
            array.dims.z
        );
        let glyphs = ascii_glyphs(array.palette.entries.len());
        outln!("  palette:");
        for (i, state) in array.palette.entries.iter().enumerate() {
            let glyph = &glyphs[i];
            if state.properties.is_empty() {
                outln!("    [{i:>3}] {glyph}  {}", state.id);
            } else {
                outln!(
                    "    [{i:>3}] {glyph}  {}[{}]",
                    state.id,
                    state.properties_text()
                );
            }
        }
        let members = block_ir.members.get(key).map_or(&[][..], Vec::as_slice);
        if !members.is_empty() {
            outln!("  members:");
        }
        for member in members {
            let address = member.address.as_ref().map_or_else(
                || format!("{} (no address)", member.role),
                ToString::to_string,
            );
            match &member.id {
                Some(id) => outln!("    {address}  id={id}"),
                None => outln!("    {address}"),
            }
        }
        for y in 0..array.dims.y {
            outln!("  y={y}");
            print_y_slice(array, y, &glyphs);
        }
    }
}

/// The glyphs of the palette entries past air: every printable ASCII character but `.`, which is
/// air's, `?` and the space, which would read as an unknown block and as no cell.
const ASCII_ALPHABET: &[u8] =
    b"#abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ!\"$%&'()*+,-/:;<=>@[\\]^_`{|}~";

/// The glyph of each of a palette's `entries`, all as wide as it takes to give each its own: `.`
/// for air at index 0, then one character per entry from [`ASCII_ALPHABET`] while it has enough,
/// and past that the entry's digits in the alphabet's base.
fn ascii_glyphs(entries: usize) -> Vec<String> {
    let base = ASCII_ALPHABET.len();
    let mut width = 1;
    let mut capacity = base;
    while capacity < entries.saturating_sub(1) {
        width += 1;
        capacity = capacity.saturating_mul(base);
    }
    (0..entries)
        .map(|index| {
            if index == 0 {
                return ".".repeat(width);
            }
            let mut digits = vec![0; width];
            let mut code = index - 1;
            for digit in digits.iter_mut().rev() {
                *digit = ASCII_ALPHABET[code % base];
                code /= base;
            }
            digits.into_iter().map(char::from).collect()
        })
        .collect()
}

fn print_y_slice(array: &BlockArray, y: u32, glyphs: &[String]) {
    for z in 0..array.dims.z {
        let mut row = String::with_capacity(array.dims.x as usize * glyphs[0].len());
        for x in 0..array.dims.x {
            let i = array.dims.index(x, y, z).expect("in-range coordinate");
            row.push_str(&glyphs[usize::from(array.voxels[i].0)]);
        }
        outln!("    {row}");
    }
}

#[cfg(test)]
mod tests;
