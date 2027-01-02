//! `cairn import`: a structure file written as a `.crn` of raw members, stamped with the target it
//! compiles for (`spec/ecosystem-interop` "Reverse direction: the compiler transliterates, an LLM
//! lifts").

use std::ffi::OsStr;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cairn_lang_core::check::LineStarts;
use cairn_lang_core::suggest::code_span;
use cairn_lang_formats::file_identity::{NamedFile, Reach, Unidentified};
use cairn_lang_formats::import::{ImportFormat, import_raw};
use cairn_lang_formats::lock_path::{default_lock_path, default_lock_refusal, shorter_lock_path};
use cairn_lang_formats::shell::shell_argument;
use cairn_lang_formats::write_path::{NotAFile, WritePath};

use crate::folders::{make_folders, remove_folders};
use crate::report::{path_span, report_diagnostics};
use crate::staging::{Kind, StagedSet, blocked_scratch};
use crate::structure_file::{file_name, open_structure, refuse_extension};

pub(crate) fn run_import(file: &Path, out: Option<&Path>) -> ExitCode {
    let Some(format) = ImportFormat::from_path(file) else {
        refuse_extension(file, "import");
        return ExitCode::from(2);
    };
    let flag = out;
    let out = out.map_or_else(|| default_out(file), Path::to_path_buf);
    // Opened first, so that a fault of its path is not reported as one of `--out`.
    let reader = match open_structure(file) {
        Ok(reader) => reader,
        Err(code) => return code,
    };
    if let Err(code) = check_file_is_left_alone(file, flag, &out) {
        return code;
    }
    if let Some(why) = NotAFile::at(&out) {
        report_not_a_file(file, flag, &out, why);
        return ExitCode::from(1);
    }
    let blocked = blocked_scratch(Kind::Source, &out);
    if !blocked.is_empty() {
        for scratch in &blocked {
            scratch.report("import");
        }
        return ExitCode::from(1);
    }
    let name = file_name(file);
    let import = match import_raw(reader, format, &name) {
        Ok(import) => import,
        Err(err) => {
            errln!("error: cannot import `{}`: {err}", file.display());
            return ExitCode::from(1);
        }
    };
    let source = &import.transliteration.source;
    if let Err(err) = write(&out, source) {
        errln!("error: {err}");
        return ExitCode::from(1);
    }
    crate::output::committed();
    for loss in &import.decoded.losses {
        errln!("warning[W_SEMANTIC_LOSS]: {loss}");
    }
    for renamed in &import.decoded.renamed {
        errln!("note: {renamed}");
    }
    let lines = LineStarts::new(source);
    report_diagnostics(&out, source, &lines, &import.transliteration.warnings);
    let stamp = &import.decoded.stamp;
    let (edition, version) = (stamp.edition(), stamp.mc_version());
    let target = format!("--edition {edition} --target {version}");
    errln!(
        "note: stamped {edition} {version}: {}; {}",
        stamp.reason(),
        built_by(&out, &target),
    );
    outln!("wrote {}", out.display());
    ExitCode::SUCCESS
}

/// What builds the source at `out` with the flags `target`, which a `--lock` joins where the file
/// system does not take a path `<out>.lock` is written through.
fn built_by(out: &Path, target: &str) -> String {
    let untaken = match default_lock_refusal(out) {
        Err(unidentified) if unidentified.is_untakable() => unidentified.path,
        _ => return format!("{} builds it", compile_command(out, target)),
    };
    let lock = shorter_lock_path(out).and_then(|lock| shell_argument(&lock));
    let builds = match lock {
        Some(lock) => {
            let flags = format!("{target} --lock {lock}");
            format!("{} builds it", compile_command(out, &flags))
        }
        None => format!(
            "{} builds it once a `--lock` path is added",
            compile_command(out, target),
        ),
    };
    format!(
        "{builds}, since the file system does not take {}, which {} is written through",
        path_span(&untaken),
        path_span(&default_lock_path(out)),
    )
}

/// The `cairn compile` of `source` with `flags`, as a command to paste, or in words that leave the
/// path out when no shell reads it back.
fn compile_command(source: &Path, flags: &str) -> String {
    shell_argument(source).map_or_else(
        || format!("`cairn compile` with {}", code_span(flags)),
        |argument| code_span(&format!("cairn compile {argument} {flags}")),
    )
}

/// Refuse an import that would write its source at `out`, which `--out` names when `flag` is
/// given, through a path reaching `file`, the structure file it reads.
fn check_file_is_left_alone(file: &Path, flag: Option<&Path>, out: &Path) -> Result<(), ExitCode> {
    let structure = match NamedFile::at(file) {
        Ok(Some(structure)) => structure,
        Ok(None) => return Ok(()),
        Err(unidentified) => return Err(report_unidentified(file, out, &unidentified)),
    };
    let reached = match WritePath::reaching(&structure, out) {
        Ok(None) => return Ok(()),
        Ok(Some(reached)) => reached,
        Err(unidentified) => return Err(report_unidentified(file, out, &unidentified)),
    };
    let shown = match flag {
        Some(_) => code_span(&format!("--out {}", out.display())),
        None => format!("source {}", path_span(out)),
    };
    match reached.path {
        WritePath::Final => errln!("error: {shown} names the file being imported"),
        WritePath::Scratch(scratch) => errln!(
            "error: {shown} would put its scratch file {} over the file being imported",
            path_span(&scratch.of(out)),
        ),
    }
    let fix = match reached.by {
        Reach::Name => "give `--out` a `.crn` path",
        Reach::Link => "a link makes them one file; give `--out` a `.crn` path elsewhere",
    };
    let default_free = flag.is_some()
        && WritePath::reaching(&structure, &default_out(file))
            .is_ok_and(|reached| reached.is_none());
    let leave_out = if default_free {
        ", or leave it out to write `<stem>.raw.crn`"
    } else {
        ""
    };
    errln!("  note: {fix}{leave_out}");
    Err(ExitCode::from(2))
}

/// Say why no source can be written at `out`, which `--out` names when `flag` is given, and which
/// path to give instead.
fn report_not_a_file(file: &Path, flag: Option<&Path>, out: &Path, why: NotAFile) {
    let shown = out.display();
    errln!("error: source `{shown}` {why}");
    let fix = if flag.is_none() {
        format!("move `{shown}` aside, or give `--out` a `.crn` path elsewhere")
    } else {
        let such = source_path_in_place_of(file, out, why)
            .and_then(|path| shell_argument(&path))
            .map_or_else(String::new, |argument| {
                format!(", such as {}", code_span(&argument))
            });
        format!("give `--out` a `.crn` path{such}")
    };
    errln!("  note: {fix}");
}

/// The `.crn` path to give an import of `file` in place of `out`, which is no file's for `why`: the
/// file a separator follows or one inside a directory, or `None` when neither can be written.
fn source_path_in_place_of(file: &Path, out: &Path, why: NotAFile) -> Option<PathBuf> {
    let entry = out.components().as_path();
    match why {
        NotAFile::Unnamed => return None,
        NotAFile::TrailingSeparator if entry.extension() == Some(OsStr::new("crn")) => {
            return leaves_file_alone(file, entry).then(|| entry.to_path_buf());
        }
        NotAFile::TrailingSeparator if fs::symlink_metadata(entry).is_ok() => return None,
        NotAFile::Directory | NotAFile::TrailingSeparator => {}
    }
    default_out(file).file_name().map(|name| out.join(name))
}

/// Whether no path a source at `out` is written through reaches `file`.
fn leaves_file_alone(file: &Path, out: &Path) -> bool {
    match NamedFile::at(file) {
        Ok(Some(structure)) => matches!(WritePath::reaching(&structure, out), Ok(None)),
        Ok(None) => true,
        Err(_) => false,
    }
}

/// Say that the file system cannot tell `unidentified`'s path, one the source at `out` is written
/// through, from `file`, the structure file being imported.
fn report_unidentified(file: &Path, out: &Path, unidentified: &Unidentified) -> ExitCode {
    if unidentified.is_untakable() {
        errln!(
            "error: source `{}` cannot be written: the file system does not take {unidentified}",
            out.display(),
        );
        errln!("  note: give `--out` a `.crn` path it takes, such as a shorter one");
        return ExitCode::from(1);
    }
    errln!(
        "error: cannot tell whether source `{}` would be written over `{}`, the file being \
         imported: {unidentified}",
        out.display(),
        file.display(),
    );
    errln!(
        "  note: check that `{}` can be read, or give `--out` a `.crn` path elsewhere",
        unidentified.path.display(),
    );
    ExitCode::from(1)
}

/// `<stem>.raw.crn` beside `file`.
fn default_out(file: &Path) -> PathBuf {
    let stem = file
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    file.with_file_name(format!("{stem}.raw.crn"))
}

/// Write `source` to `out` whole or not at all, making the directories it is in, which a failed
/// write removes.
fn write(out: &Path, source: &str) -> Result<(), String> {
    let mut made = Vec::new();
    let written = (|| {
        if let Some(parent) = out.parent()
            && !parent.as_os_str().is_empty()
        {
            make_folders(parent, &mut made)
                .map_err(|failure| format!("writing source `{}`: {failure}", out.display()))?;
        }
        let mut staged = StagedSet::default();
        staged
            .stage(out, Kind::Source, |file| file.write_all(source.as_bytes()))
            .map_err(|failure| failure.to_string())?;
        staged
            .commit()
            .map(drop)
            .map_err(|failure| failure.to_string())
    })();
    if written.is_err() {
        remove_folders(&made);
    }
    written
}
