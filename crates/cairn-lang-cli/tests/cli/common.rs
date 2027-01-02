//! Helpers the test modules share: running the binary, the examples, and temp directories.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use tempfile::TempDir;

/// The `cairn` binary cargo built for this test run.
pub fn cargo_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_cairn"))
}

/// The number of `.crn` files `examples/` ships; bump it with the next example.
pub const SHIPPED_EXAMPLES: usize = 31;

/// One `struct hut` of walls, which builds cleanly on either edition and writes `hut.nbt` on Java.
pub const HUT: &str = concat!(
    "@cairn 2026.06\n",
    "\n",
    "theme t:\n",
    "  slot w -> @stone\n",
    "\n",
    "struct hut size=3x3\n",
    "  walls mat_slot=w height=2\n",
);

/// A lever too high on the wall for the circuit under the floor to read, on either edition: line
/// 8 is the lever's.
pub const WALL_LEVER: &str = concat!(
    "theme t:\n",
    "  slot wall -> @oak_planks\n",
    "\n",
    "struct room size=9x7\n",
    "  floor mat_slot=wall\n",
    "  walls mat_slot=wall height=3\n",
    "  door id=d side=front at=center\n",
    "  lever id=l at=inside.back offset=2 y=2 -> sig.a\n",
    "  door[id=d] opened_by=sig.a\n",
    "  circuit region=floor void=3\n",
);

/// A dispenser Java powers through the cell above it, by a lever too high for Bedrock's circuit
/// to read: Java refuses line 8, the dispenser's, and Bedrock line 9, the lever's.
pub const QUASI_CONNECTED_DISPENSER: &str = concat!(
    "theme t:\n",
    "  slot wall -> @cobblestone\n",
    "\n",
    "struct s size=7x5\n",
    "  floor mat_slot=wall\n",
    "  walls mat_slot=wall height=4\n",
    "  roof kind=flat mat_slot=wall overhang=1\n",
    "  dispenser id=p at=inside.back offset=2 y=1 fired_by=sig.p\n",
    "  lever id=sw at=inside.back offset=2 y=3 -> sig.a\n",
    "  logic sig.p = not sig.a\n",
    "  circuit region=floor void=4\n",
);

/// A build that paints `@stonebrick`, last declared at Bedrock 1.21.0, under three floors: line 1's
/// at that version, and line 2's and the line 8 `def cottage` floor above it.
pub const STONEBRICK_UNDER_THREE_FLOORS: &str = concat!(
    "@requires version>=1.21.0\n",
    "@requires bedrock version>=1.21.40\n",
    "\n",
    "theme t:\n",
    "  slot wall -> @stonebrick\n",
    "\n",
    "def cottage size=2x2:\n",
    "  requires bedrock version>=1.21.40\n",
    "  floor mat_slot=wall\n",
    "\n",
    "site hamlet:\n",
    "  place id=a use=cottage theme=t at=origin\n",
);

/// A `place` naming `shop_bedrock`, a theme for Bedrock alone that line 3 declares and no Java pin
/// binds.
pub const BEDROCK_ONLY_THEME: &str = concat!(
    "@cairn 2026.06\n",
    "\n",
    "theme shop_bedrock:\n",
    "  slot floor -> @dark_oak_planks\n",
    "\n",
    "def hut size=4x4:\n",
    "  floor mat_slot=floor\n",
    "\n",
    "site s:\n",
    "  place id=home use=hut theme=shop_bedrock at=origin\n",
);

/// The repository's `examples/` directory.
pub fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
}

/// Run the binary with `argv` and wait for it to exit.
pub fn cairn_argv(argv: &[&str]) -> Output {
    Command::new(cargo_bin())
        .args(argv)
        .output()
        .expect("failed to invoke cairn binary")
}

/// Run one subcommand of the binary and wait for it to exit.
pub fn cairn(subcommand: &str, args: &[&str]) -> Output {
    Command::new(cargo_bin())
        .arg(subcommand)
        .args(args)
        .output()
        .expect("failed to invoke cairn binary")
}

/// Copy `examples/<name>` into a fresh temp dir, so its lockfile stays out of the repository.
pub fn example_in_tempdir(name: &str) -> (TempDir, PathBuf) {
    let tmp = TempDir::new().expect("tempdir");
    let dst = tmp.path().join(name);
    fs::copy(examples_dir().join(name), &dst).expect("copy example");
    (tmp, dst)
}

/// Whether `dir` takes two names that differ only in letter case for one entry, found by a second
/// `create_new` under the other spelling; neither file is left behind.
pub fn folds_case(dir: &Path) -> bool {
    let create_new = |name: &str| {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join(name))
    };
    drop(create_new("case-oracle").expect("create the lower-case spelling"));
    let folds = match create_new("CASE-ORACLE") {
        Ok(file) => {
            drop(file);
            fs::remove_file(dir.join("CASE-ORACLE")).expect("remove the upper-case spelling");
            false
        }
        Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => true,
        Err(err) => panic!("create the upper-case spelling: {err}"),
    };
    fs::remove_file(dir.join("case-oracle")).expect("remove the lower-case spelling");
    folds
}

/// Every regular file directly in `dir`, keyed by name, or none when `dir` cannot be read.
pub fn snapshot(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_file() {
            let name = entry.file_name().to_string_lossy().into_owned();
            out.insert(name, fs::read(&path).expect("read artifact"));
        }
    }
    out
}

/// The name of every entry directly in `dir`, sorted.
///
/// # Panics
///
/// When `dir` or one of its entries cannot be read.
pub fn entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", dir.display()))
        .map(|entry| {
            entry
                .unwrap_or_else(|err| panic!("cannot read an entry of {}: {err}", dir.display()))
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// A directory holding [`HUT`] under each of `names`, in its subdirectory `sub`.
pub fn sources_in(sub: &str, names: &[&str]) -> TempDir {
    let dir = TempDir::new().expect("tempdir");
    fs::create_dir(dir.path().join(sub)).expect("make the source directory");
    for name in names {
        fs::write(dir.path().join(sub).join(name), HUT).expect("write source");
    }
    dir
}

/// A fenced block of a page: its language, empty with none, and its text.
pub struct Block<'a> {
    pub language: &'a str,
    pub text: String,
}

/// Every fenced block of `markdown`, in order.
pub fn blocks(markdown: &str) -> Vec<Block<'_>> {
    let mut lines = markdown.lines();
    let mut blocks = Vec::new();
    while let Some(line) = lines.next() {
        if let Some(language) = line.strip_prefix("```") {
            let mut text = String::new();
            for line in lines.by_ref().take_while(|line| *line != "```") {
                text.push_str(line);
                text.push('\n');
            }
            blocks.push(Block { language, text });
        }
    }
    blocks
}

/// The binary run from `dir` with `argv`, each path as spelled.
pub fn cairn_in(dir: &Path, argv: &[&str]) -> Run {
    Run::from(
        Command::new(cargo_bin())
            .current_dir(dir)
            .args(argv)
            .output()
            .expect("run cairn"),
    )
}

/// `cairn compile <source> --edition java <flags>`, run from `dir` with each path as spelled.
pub fn compile_in(dir: &Path, source: &str, flags: &[&str]) -> Run {
    cairn_in(
        dir,
        &[&["compile", source, "--edition", "java"], flags].concat(),
    )
}

/// Assert that [`compile_in`] exits `code` with `stderr` alone, leaving every file in `dir/sub`
/// for each of `subs` as it was, and the source byte for byte as it was.
pub fn assert_compile_refused(
    dir: &Path,
    source: &str,
    flags: &[&str],
    code: i32,
    stderr: &str,
    subs: &[&str],
) {
    let before: Vec<_> = subs.iter().map(|sub| snapshot(&dir.join(sub))).collect();
    let text = fs::read(dir.join(source)).expect("read source");

    let run = compile_in(dir, source, flags);

    assert_eq!(
        (run.code, run.stdout.as_str(), run.stderr.as_str()),
        (Some(code), "", stderr),
        "{source} {flags:?}",
    );
    let after: Vec<_> = subs.iter().map(|sub| snapshot(&dir.join(sub))).collect();
    assert_eq!(after, before, "{source} {flags:?}");
    assert_eq!(
        fs::read(dir.join(source)).expect("read source"),
        text,
        "{source} {flags:?}"
    );
}

/// Write `source` to `dir/name` and return the path.
pub fn write_source(dir: &Path, name: &str, source: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, source).expect("write source");
    path
}

/// Every `.crn` under `examples/`, sorted, refusing any count but [`SHIPPED_EXAMPLES`].
pub fn crn_examples() -> Vec<PathBuf> {
    let dir = examples_dir();
    let entries =
        fs::read_dir(&dir).unwrap_or_else(|err| panic!("cannot read {}: {err}", dir.display()));
    let mut found: Vec<PathBuf> = entries
        .map(|entry| {
            entry
                .unwrap_or_else(|err| panic!("cannot read an entry of {}: {err}", dir.display()))
                .path()
        })
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("crn"))
        .collect();
    found.sort();
    assert_eq!(
        found.len(),
        SHIPPED_EXAMPLES,
        "found {} examples under {}, not the {SHIPPED_EXAMPLES} shipped; bump SHIPPED_EXAMPLES \
         when adding one",
        found.len(),
        dir.display(),
    );
    found
}

/// A source plus the directory its artifacts would land in, removed when the test ends.
pub struct Fixture {
    dir: TempDir,
}

impl Fixture {
    /// Write `source` as `s.crn` in a fresh directory.
    pub fn new(source: &str) -> Self {
        let dir = TempDir::new().expect("tempdir");
        fs::write(dir.path().join("s.crn"), source).expect("write source");
        Self { dir }
    }

    pub fn source(&self) -> PathBuf {
        self.dir.path().join("s.crn")
    }

    pub fn lock(&self) -> PathBuf {
        self.dir.path().join("s.crn.lock")
    }

    pub fn out(&self) -> PathBuf {
        self.dir.path().join("out")
    }

    /// Every file the compile could have produced; an I/O error panics, never reads as none.
    pub fn artifacts(&self) -> Vec<String> {
        fn walk(dir: &Path, into: &mut Vec<String>) {
            let entries = fs::read_dir(dir)
                .unwrap_or_else(|err| panic!("cannot read {}: {err}", dir.display()));
            for entry in entries {
                let path = entry
                    .unwrap_or_else(|err| {
                        panic!("cannot read an entry of {}: {err}", dir.display())
                    })
                    .path();
                if path.is_dir() {
                    walk(&path, into);
                } else if path.extension().and_then(|e| e.to_str()) != Some("crn") {
                    into.push(path.file_name().expect("named").to_string_lossy().into());
                }
            }
        }
        let mut found = Vec::new();
        walk(self.dir.path(), &mut found);
        found.sort();
        found
    }
}

/// `cairn compile <src> --edition <edition> --target <target> --out <out> [--lock <lock>]`.
pub fn compile(src: &Path, edition: &str, target: &str, out: &Path, lock: Option<&Path>) -> Output {
    let mut command = Command::new(cargo_bin());
    command
        .arg("compile")
        .arg(src)
        .args(["--edition", edition, "--target", target])
        .arg("--out")
        .arg(out);
    if let Some(lock) = lock {
        command.arg("--lock").arg(lock);
    }
    command.output().expect("failed to invoke cairn binary")
}

/// `cairn compile` of the fixture's source, writing into the fixture's directory.
pub fn compile_as(fixture: &Fixture, edition: &str, target: &str) -> Output {
    compile(
        &fixture.source(),
        edition,
        target,
        &fixture.out(),
        Some(&fixture.lock()),
    )
}

/// A run's exit code and both streams as text.
pub struct Run {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

impl From<Output> for Run {
    fn from(out: Output) -> Self {
        Self {
            code: out.status.code(),
            stdout: String::from_utf8(out.stdout).expect("stdout utf-8"),
            stderr: String::from_utf8(out.stderr).expect("stderr utf-8"),
        }
    }
}

/// A run's stderr as text, for an assertion and its failure message.
pub fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// The `buildable targets:` row `cairn info` prints for the fixture's source.
pub fn buildable_row(fixture: &Fixture) -> String {
    let source = fixture.source();
    let out = cairn_argv(&["info", source.to_str().expect("utf-8 path")]);
    let stdout = String::from_utf8(out.stdout.clone()).expect("utf-8 stdout");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout: {stdout}\nstderr: {}",
        stderr_of(&out),
    );
    stdout
        .lines()
        .find(|line| line.starts_with("buildable targets:"))
        .unwrap_or_else(|| panic!("the row is printed: {stdout}"))
        .to_owned()
}

/// The gunzipped NBT inside a Java `.nbt` artifact.
pub fn nbt_body(path: &Path) -> Vec<u8> {
    let bytes = fs::read(path).expect("read artifact");
    let mut body = Vec::new();
    GzDecoder::new(bytes.as_slice())
        .read_to_end(&mut body)
        .expect("gzip decode");
    body
}

/// Where the payload of each tag of type `type_id` named `name` starts in an uncompressed NBT
/// `body`, in the order written; `little_endian` is Bedrock's byte order.
fn tag_payloads(body: &[u8], type_id: u8, name: &str, little_endian: bool) -> Vec<usize> {
    let name_length = u16::try_from(name.len()).expect("a tag name fits a u16");
    let mut header = vec![type_id];
    header.extend(if little_endian {
        name_length.to_le_bytes()
    } else {
        name_length.to_be_bytes()
    });
    header.extend(name.as_bytes());
    body.windows(header.len())
        .enumerate()
        .filter(|(_, window)| *window == header.as_slice())
        .map(|(at, _)| at + header.len())
        .collect()
}

/// The value of every string tag named `name` in an uncompressed NBT `body`, in the order written;
/// `little_endian` is Bedrock's byte order, as a `.mcstructure` writes it.
pub fn string_tags(body: &[u8], name: &str, little_endian: bool) -> Vec<String> {
    tag_payloads(body, 8, name, little_endian)
        .into_iter()
        .map(|start| {
            let pair = [body[start], body[start + 1]];
            let length = usize::from(if little_endian {
                u16::from_le_bytes(pair)
            } else {
                u16::from_be_bytes(pair)
            });
            String::from_utf8(body[start + 2..start + 2 + length].to_vec())
                .expect("utf-8 string tag")
        })
        .collect()
}

/// The value of every int tag named `name` in an uncompressed NBT `body`, in the order written;
/// `little_endian` is Bedrock's byte order.
pub fn int_tags(body: &[u8], name: &str, little_endian: bool) -> Vec<i32> {
    tag_payloads(body, 3, name, little_endian)
        .into_iter()
        .map(|start| {
            let bytes: [u8; 4] = body[start..start + 4].try_into().expect("four bytes");
            if little_endian {
                i32::from_le_bytes(bytes)
            } else {
                i32::from_be_bytes(bytes)
            }
        })
        .collect()
}

/// Whether `needle` occurs in `hay`; both writers store a block id as a string tag's bytes.
pub fn bytes_contain(hay: &[u8], needle: impl AsRef<[u8]>) -> bool {
    let needle = needle.as_ref();
    hay.windows(needle.len()).any(|w| w == needle)
}

/// A diagnostic as an assertion compares it: line, column, severity and code, without the prose.
///
/// A finding printed without a position, such as `E_PARTIAL_BUILD`, has line 0 and column 0.
pub type Reported = (u64, u64, String, String);

/// `expected` in the shape [`stderr_stream`] and [`json_stream`] return.
pub fn reported(expected: &[(u64, u64, &str, &str)]) -> Vec<Reported> {
    expected
        .iter()
        .map(|&(line, col, severity, code)| (line, col, severity.to_owned(), code.to_owned()))
        .collect()
}

/// Diagnostics from a `--format json` array on stdout, in emission order.
pub fn json_stream(stdout: &str) -> Vec<Reported> {
    let parsed: serde_json::Value = serde_json::from_str(stdout)
        .unwrap_or_else(|err| panic!("stdout is not JSON: {err}\n{stdout}"));
    parsed
        .as_array()
        .unwrap_or_else(|| panic!("stdout is not a JSON array: {stdout}"))
        .iter()
        .map(|d| {
            (
                d["line"].as_u64().expect("line"),
                d["col"].as_u64().expect("col"),
                d["severity"].as_str().expect("severity").to_owned(),
                d["code"].as_str().expect("code").to_owned(),
            )
        })
        .collect()
}

/// Diagnostics parsed back out of a command's stderr, in emission order.
///
/// # Panics
///
/// On an `error[` or `warning[` line that is not a finding.
pub fn stderr_stream(stderr: &str) -> Vec<Reported> {
    stderr
        .lines()
        .filter(|line| line.contains("error[") || line.contains("warning["))
        .map(|line| {
            finding_line(line)
                .or_else(|| refusal_line(line))
                .or_else(|| unpositioned_line(line))
                .unwrap_or_else(|| panic!("cannot parse the finding {line:?}; stderr:\n{stderr}"))
        })
        .collect()
}

/// `assert_eq!` of [`stderr_stream`] against `expected`, printing the whole stderr on failure.
#[track_caller]
pub fn assert_stream(stderr: &str, expected: &[(u64, u64, &str, &str)]) {
    assert_eq!(
        stderr_stream(stderr),
        reported(expected),
        "stderr:\n{stderr}"
    );
}

/// `FILE:LINE:COL: SEVERITY[CODE]: ...`.
fn finding_line(line: &str) -> Option<Reported> {
    // A path may contain `:` (`C:\...`), so anchor on the severity marker.
    let (head, tail) = ["error[", "warning["].iter().find_map(|marker| {
        let needle = format!(": {marker}");
        line.find(&needle)
            .map(|i| (&line[..i], &line[i + ": ".len()..]))
    })?;
    let (severity, code) = severity_and_code(tail)?;
    let (head, col) = head.rsplit_once(':')?;
    let (_, line_no) = head.rsplit_once(':')?;
    Some((line_no.parse().ok()?, col.parse().ok()?, severity, code))
}

/// `SEVERITY[CODE]: FILE:LINE:COL: ...`.
fn refusal_line(line: &str) -> Option<Reported> {
    if !(line.starts_with("error[") || line.starts_with("warning[")) {
        return None;
    }
    let (severity, code) = severity_and_code(line)?;
    let (_, rest) = line.split_once("]: ")?;
    // The file path may contain `:` too: take the first `:LINE:COL: `.
    rest.match_indices(':').find_map(|(i, _)| {
        let mut parts = rest[i + 1..].splitn(3, ':');
        let line_no = parts.next()?.parse().ok()?;
        let col = parts.next()?.parse().ok()?;
        parts
            .next()?
            .starts_with(' ')
            .then(|| (line_no, col, severity.clone(), code.clone()))
    })
}

/// `SEVERITY[CODE]: ...` with no position, such as `E_PARTIAL_BUILD` naming only the file.
fn unpositioned_line(line: &str) -> Option<Reported> {
    if !(line.starts_with("error[") || line.starts_with("warning[")) {
        return None;
    }
    let (severity, code) = severity_and_code(line)?;
    Some((0, 0, severity, code))
}

/// `SEVERITY` and `CODE` out of text starting `SEVERITY[CODE]`.
fn severity_and_code(text: &str) -> Option<(String, String)> {
    let (severity, tail) = text.split_once('[')?;
    let (code, _) = tail.split_once(']')?;
    Some((severity.to_owned(), code.to_owned()))
}

/// The gzipped `.nbt` at `path` with the bytes that follow its one `tag` overwritten by `value`.
pub fn with_overwritten(path: &Path, tag: &[u8], value: &[u8]) -> Vec<u8> {
    let mut body = nbt_body(path);
    let at = body
        .windows(tag.len())
        .position(|window| window == tag)
        .expect("the tag is in the body")
        + tag.len();
    body[at..at + value.len()].copy_from_slice(value);
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(&body).expect("the body gzips");
    gz.finish().expect("the gzip finishes")
}

/// The gzipped `.nbt` at `path` with its `DataVersion` set to `data_version`.
pub fn with_data_version(path: &Path, data_version: i32) -> Vec<u8> {
    with_overwritten(
        path,
        b"\x03\x00\x0bDataVersion",
        &data_version.to_be_bytes(),
    )
}
