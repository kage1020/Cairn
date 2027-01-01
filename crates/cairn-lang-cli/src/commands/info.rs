//! `cairn info`: a source's version axes, with one portability, respelled and buildable-targets
//! row per requested edition.

use std::path::Path;
use std::process::ExitCode;

use cairn_lang_core::check::LineStarts;
use cairn_lang_core::ids::shown_text;
use cairn_lang_core::lock::LockReading;
use cairn_lang_core::resolve::{BuildableTargets, InferredRange, VersionAxes};
use cairn_lang_formats::info::{
    EditionsRefused, InfoRequest, ReportFormat, info, requested_editions,
};

use crate::cli::InfoFormat;
use crate::lockfile::describe_verified;
use crate::pipeline::read_source;
use crate::report::{Stderr, print_json, report_failure_document};

pub(crate) fn run_info(
    file: &Path,
    editions: &[String],
    lock: Option<&Path>,
    format: InfoFormat,
) -> ExitCode {
    let editions = match requested_editions(editions) {
        Ok(editions) => editions,
        Err(refused) => {
            errln!("error: {}", editions_refused(&refused));
            return ExitCode::from(2);
        }
    };
    let source = match read_source(file) {
        Ok(source) => source,
        Err(code) => return code,
    };
    let lines = LineStarts::new(&source);
    let request = InfoRequest {
        file,
        source: &source,
        editions: &editions,
        lock,
        format: match format {
            InfoFormat::Text => ReportFormat::Text,
            InfoFormat::Json => ReportFormat::Json,
        },
    };
    let mut stderr = Stderr {
        file,
        source: &source,
        lines: &lines,
    };
    let document = match info(&request, &mut stderr) {
        Ok(document) => document,
        Err(refused) => {
            return report_failure_document(
                file,
                &source,
                format.failure_report(),
                &refused.findings,
            );
        }
    };
    match format {
        InfoFormat::Text => {
            print_axes_report(&document.axes);
            outln!(
                "verified target:           {}",
                verified_target_text(&document.verified_target.reading)
            );
            ExitCode::SUCCESS
        }
        InfoFormat::Json => match print_json("version axes", &document) {
            Ok(()) => ExitCode::SUCCESS,
            Err(code) => code,
        },
    }
}

/// Why `--editions` names nothing to report on.
fn editions_refused(refused: &EditionsRefused) -> String {
    match refused {
        // clap's comma delimiter turns `java,,bedrock` into an empty entry.
        EditionsRefused::EmptyEntry => "--editions value must not contain empty entries".to_owned(),
        EditionsRefused::Empty => {
            "--editions value must name at least one of java, bedrock".to_owned()
        }
        EditionsRefused::Unknown(unknown) => unknown.to_string(),
    }
}

/// The `verified target` row's text after its label.
fn verified_target_text(reading: &LockReading) -> String {
    match reading {
        LockReading::Missing => "(no lock)".to_owned(),
        LockReading::Read {
            target,
            verified,
            source_unchanged,
            cairn_version,
            ..
        } => format!(
            "{}{}, source {}, written by Cairn {cairn_version}",
            describe_verified(target, true),
            if *verified { "" } else { " (not verified)" },
            if *source_unchanged {
                "unchanged"
            } else {
                "changed"
            },
        ),
        LockReading::NewerSchema {
            lock_schema_version,
            ..
        } => format!("(lock schema {lock_schema_version}, newer than this Cairn reads)"),
        LockReading::Unreadable { .. } => "(unreadable lock)".to_owned(),
    }
}

fn joined_or(empty: &str, separator: &str, items: impl IntoIterator<Item = String>) -> String {
    let items: Vec<String> = items.into_iter().collect();
    if items.is_empty() {
        empty.to_owned()
    } else {
        items.join(separator)
    }
}

fn print_axes_report(axes: &VersionAxes) {
    // One range for every edition: `spec/versioning-editions` "The `registry compatibility` row".
    outln!(
        "registry compatibility:    {} .. {}",
        axes.registry_compat.min,
        axes.registry_compat.max,
    );

    let inferred_line = joined_or(
        "(no editions requested)",
        "   ",
        axes.inferred_range.iter().map(|range| {
            format!(
                "{}: {}",
                capitalise(range.edition.as_str()),
                inferred_text(range)
            )
        }),
    );
    outln!("inferred range:            {inferred_line}");

    let portability_line = joined_or(
        "(no editions requested)",
        "   ",
        axes.edition_portability.iter().map(|ep| {
            format!(
                "{}: portable: {}  degraded: {}  unsupported: {}",
                capitalise(ep.edition.as_str()),
                ep.portable,
                ep.degraded,
                ep.unsupported,
            )
        }),
    );
    outln!("edition portability:       {portability_line}");

    let respelled_line = joined_or(
        "(no editions requested)",
        "   ",
        axes.respelled.iter().map(|row| {
            let mut ids: Vec<&str> = Vec::new();
            for token in &row.tokens {
                if !ids.contains(&token.id.as_str()) {
                    ids.push(&token.id);
                }
            }
            let ids = if ids.is_empty() {
                "none".to_owned()
            } else {
                ids.join(", ")
            };
            format!("{}: {ids}", capitalise(row.edition.as_str()))
        }),
    );
    outln!("respelled:                 {respelled_line}");

    let buildable_line = joined_or(
        "(no editions requested)",
        "   ",
        axes.buildable_targets.iter().map(|bt| {
            format!(
                "{}: {}",
                capitalise(bt.edition.as_str()),
                buildable_text(bt)
            )
        }),
    );
    outln!("buildable targets:         {buildable_line}");

    let intended_line = joined_or(
        "(none declared)",
        ", ",
        axes.intended_targets.iter().map(|label| shown_text(label)),
    );
    outln!("intended targets:          {intended_line}");

    let semantic_line = joined_or(
        "(no editions requested)",
        "   ",
        axes.edition_portability.iter().map(|ep| {
            let members = joined_or(
                "(none)",
                ", ",
                axes.semantic_sensitive
                    .iter()
                    .filter(|f| f.edition == ep.edition)
                    .map(|f| {
                        format!(
                            "{}({} @{})",
                            shown_text(&f.member),
                            f.reason,
                            f.boundary_version
                        )
                    }),
            );
            format!("{}: {members}", capitalise(ep.edition.as_str()))
        }),
    );
    outln!("semantic-sensitive:        {semantic_line}");

    let recommended_line = joined_or(
        "(no editions requested)",
        "   ",
        axes.recommended_test_targets.iter().map(|rt| {
            let versions = joined_or("(none)", ", ", rt.versions.iter().cloned());
            format!("{}: {versions}", capitalise(rt.edition.as_str()))
        }),
    );
    outln!("recommended test targets:  {recommended_line}");
}

/// One edition's inferred range as its edges, or `none` when no version can lie in it.
fn inferred_text(range: &InferredRange) -> String {
    if range.empty {
        "none".to_owned()
    } else {
        format!("{} .. {}", range.min, range.max)
    }
}

/// One edition's buildable versions, with the refusing ones named after them.
fn buildable_text(targets: &BuildableTargets) -> String {
    let refused: Vec<&str> = targets
        .considered
        .iter()
        .filter(|version| !targets.buildable.contains(version))
        .map(String::as_str)
        .collect();
    let built = if targets.buildable.is_empty() {
        String::from("none")
    } else {
        targets.buildable.join(", ")
    };
    if refused.is_empty() {
        return built;
    }
    let tail = if let [only] = refused.as_slice() {
        format!("{only} refuses")
    } else if targets.buildable.is_empty() {
        format!("{} all refuse", refused.join(", "))
    } else {
        format!("{} refuse", refused.join(", "))
    };
    format!("{built} ({tail})")
}

fn capitalise(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
