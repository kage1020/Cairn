use std::path::{Path, PathBuf};
use std::str::FromStr;

use cairn_lang_core::lock::{
    HashHex, LOCK_SCHEMA_VERSION, LockInputs, LockTarget, Lockfile, hash_source,
};
use cairn_lang_core::{CAIRN_VERSION, Edition, parse};
use cairn_lang_formats::build::artifact::prepare_artifact;
use cairn_lang_formats::build::lowering::lower_for_target;
use cairn_lang_formats::data_version::resolve_target;
use cairn_lang_formats::info::InfoDocument;
use cairn_lang_formats::lock_path::default_lock_path;
use serde_json::json;

use super::*;
use crate::test_fixtures::{CLEAN, DUPLICATE, SIGN};

/// [`CLEAN`] with a window whose `shape=` is no identifier, so its one finding is a warning.
const WARNED: &str = "theme t:\n  slot wall -> @stone\n\nstruct s size=3x3\n  walls \
                      mat_slot=wall height=3\n  window side=front offset=1 y=1 size=1x1 \
                      mat_slot=wall shape=1\n";

const SHOP: &str = "file:///no/such/dir/shop.crn";

/// The path [`SHOP`] names on this platform.
fn shop_path() -> PathBuf {
    PathBuf::from(if cfg!(windows) {
        r"\no\such\dir\shop.crn"
    } else {
        "/no/such/dir/shop.crn"
    })
}

fn uri(text: &str) -> lsp_types::Uri {
    lsp_types::Uri::from_str(text).expect("a valid URI")
}

/// A store holding `text` at `at`.
fn holding(at: &str, text: &str) -> DocumentStore {
    let mut store = DocumentStore::new();
    store.open(uri(at), text.to_owned());
    store
}

fn run(
    store: &DocumentStore,
    command: &str,
    arguments: &serde_json::Value,
) -> Result<serde_json::Value, CommandRefused> {
    let params = json!({ "command": command, "arguments": arguments });
    Command::from_params(store, params)?.run()
}

/// The `file:` URI naming `path`, an absolute path.
fn file_uri(path: &Path) -> String {
    let path = path.display().to_string();
    if cfg!(windows) {
        format!("file:///{}", path.replace('\\', "/"))
    } else {
        format!("file://{path}")
    }
}

/// What the library's `info` gives for `source` at `file` over `editions`, the lock beside it,
/// in the form a JSON run prints.
fn reported_at(file: &Path, source: &str, editions: &[&str]) -> Result<InfoDocument, String> {
    let editions: Vec<String> = editions.iter().map(|&e| e.to_owned()).collect();
    let editions = requested_editions(&editions).expect("the editions parse");
    let request = InfoRequest {
        file,
        source,
        editions: &editions,
        lock: None,
        format: ReportFormat::Json,
    };
    info(&request, &mut Unsent).map_err(|refused| {
        serde_json::to_string(&refused.document(source)).expect("the document serialises")
    })
}

/// [`reported_at`] [`shop_path`], as a JSON value.
fn reported(source: &str, editions: &[&str]) -> serde_json::Value {
    match reported_at(&shop_path(), source, editions) {
        Ok(document) => serde_json::to_value(document).expect("the document serialises"),
        Err(refused) => serde_json::from_str(&refused).expect("the document parses back"),
    }
}

/// A lock beside `file` recording a verified Java build of `source`.
fn lock_for(file: &Path, source: &str) {
    Lockfile {
        lock_schema_version: LOCK_SCHEMA_VERSION,
        source_hash: hash_source(source),
        cairn_version: CAIRN_VERSION.to_owned(),
        target: LockTarget {
            edition: Edition::Java,
            mc_version: "1.21.4".to_owned(),
            data_version: 4189,
        },
        inputs: LockInputs::zero(),
        resolved_ir_hash: HashHex::zero(),
        verified: true,
        member_version_sensitivity: Vec::new(),
        placements: Vec::new(),
        walkways: Vec::new(),
    }
    .write_to_path(&default_lock_path(file))
    .expect("the lock is written");
}

fn invalid(message: &str) -> Result<serde_json::Value, CommandRefused> {
    Err(CommandRefused {
        code: ErrorCode::InvalidParams as i32,
        message: message.to_owned(),
    })
}

#[test]
fn info_answers_with_the_report_cairn_info_prints_for_the_file() {
    let store = holding(SHOP, CLEAN);
    let answer = run(&store, INFO, &json!([{ "uri": SHOP }])).expect("a clean source is reported");
    assert_eq!(answer, reported(CLEAN, &["java", "bedrock"]));
    assert_eq!(
        answer["verified_target"],
        json!({
            "path": default_lock_path(&shop_path()).display().to_string(),
            "status": "missing",
        }),
    );
}

#[test]
fn info_reports_on_the_editions_its_argument_names() {
    let store = holding(SHOP, CLEAN);
    let answer = run(
        &store,
        INFO,
        &json!([{ "uri": SHOP, "editions": ["bedrock"] }]),
    )
    .expect("a clean source is reported");
    assert_eq!(answer, reported(CLEAN, &["bedrock"]));
    assert_ne!(answer, reported(CLEAN, &["java", "bedrock"]));
}

#[test]
fn info_keeps_the_key_order_cairn_info_prints() {
    let store = holding(SHOP, SIGN);
    let answer = run(&store, INFO, &json!([{ "uri": SHOP }])).expect("the source is reported");
    let printed =
        reported_at(&shop_path(), SIGN, &["java", "bedrock"]).expect("the source is reported");
    assert_eq!(
        serde_json::to_string_pretty(&answer).expect("the answer serialises"),
        serde_json::to_string_pretty(&printed).expect("the document serialises"),
    );
}

#[test]
fn info_reads_the_text_the_editor_holds_rather_than_the_file_on_disk() {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let file = dir.path().join("shop.crn");
    let at = file_uri(&file);
    let unchanged = |store: &DocumentStore| {
        let answer = run(store, INFO, &json!([{ "uri": at }])).expect("the source is reported");
        answer["verified_target"]["source_unchanged"].clone()
    };

    std::fs::write(&file, CLEAN).expect("the source is written");
    lock_for(&file, CLEAN);
    assert_eq!(unchanged(&holding(&at, SIGN)), json!(false));

    std::fs::write(&file, SIGN).expect("the source is written");
    assert_eq!(unchanged(&holding(&at, CLEAN)), json!(true));
}

#[test]
fn info_reports_a_source_whose_only_finding_is_a_warning() {
    let store = holding(SHOP, WARNED);
    let answer = run(&store, INFO, &json!([{ "uri": SHOP }])).expect("a warning is still a report");
    assert_eq!(answer, reported(WARNED, &["java", "bedrock"]));
    assert_eq!(answer.get("diagnostics"), None, "{answer}");
}

#[test]
fn info_answers_a_refused_source_with_the_failure_document() {
    let store = holding(SHOP, DUPLICATE);
    let answer =
        run(&store, INFO, &json!([{ "uri": SHOP }])).expect("a refusal is still an answer");
    assert_eq!(answer, reported(DUPLICATE, &["java", "bedrock"]));
    let codes: Vec<&str> = answer["diagnostics"]
        .as_array()
        .expect("a diagnostics array")
        .iter()
        .filter_map(|d| d["code"].as_str())
        .collect();
    assert_eq!(
        codes,
        [
            "E_DUPLICATE_SIZE",
            "E_MISSING_MATERIAL",
            "E_DUPLICATE_ARG",
            "E_DUPLICATE_ID",
            "E_INVALID_MEMBER",
            "E_INVALID_MEMBER",
        ],
    );
}

#[test]
fn info_carries_an_edition_refusal_in_the_document() {
    // Bedrock's variant leaves `floating_text` unbound, which only the per-edition walk sees.
    let source = "theme shop_java:\n  slot wall -> @cobblestone\n  slot floating_text -> \
                  @sign.oak\n\ntheme shop_bedrock:\n  slot wall -> @cobblestone\n\nstruct shop \
                  size=5x5\n  walls class=outer mat_slot=wall height=3\n  window class=display \
                  side=front offset=2 y=2 size=1x1 mat_slot=floating_text\n";
    let store = holding(SHOP, source);
    let answer =
        run(&store, INFO, &json!([{ "uri": SHOP }])).expect("a refusal is still an answer");
    assert_eq!(answer, reported(source, &["java", "bedrock"]));
    let codes: Vec<&str> = answer["diagnostics"]
        .as_array()
        .expect("a diagnostics array")
        .iter()
        .filter_map(|d| d["code"].as_str())
        .collect();
    assert_eq!(codes, ["E_UNRESOLVED_SLOT"]);
}

#[test]
fn info_answers_a_run_no_finding_refused_with_the_reason_it_has_no_report() {
    let source = "theme t:\n  slot step -> @oak_stairs[facing=up]\n\nstruct s size=3x3\n  floor mat_slot=step\n";
    let store = holding(SHOP, source);
    let refused = run(&store, INFO, &json!([{ "uri": SHOP }]))
        .expect_err("a refused palette has no report and no finding");
    assert_eq!(refused.code, ErrorCode::RequestFailed as i32);
    let mut lines = refused.message.lines();
    assert_eq!(
        lines.next(),
        Some(&*format!(
            "`cairn.info` has no report for {SHOP}, and no finding refused it:"
        )),
    );
    assert_eq!(
        lines.next(),
        Some(
            "error: the bedrock palette carries blockstates a registry pack is expected to \
             refuse, so this edition gets no portability figure:"
        ),
    );
}

#[test]
fn each_refusal_says_what_the_command_takes() {
    let store = holding(SHOP, CLEAN);
    let usage = "`cairn.info` takes one argument, `{ \"uri\": <document>, \"editions\"?: [...] }`";
    assert_eq!(
        run(&store, "cairn.lower", &json!([])),
        invalid("unknown command `cairn.lower`; this server runs `cairn.info`, `cairn.diffBlocks`"),
    );
    assert_eq!(
        run(&store, INFO, &json!([])),
        invalid(&format!("{usage}, and got 0"))
    );
    assert_eq!(
        run(&store, INFO, &json!([{ "uri": SHOP }, {}])),
        invalid(&format!("{usage}, and got 2")),
    );
    assert_eq!(
        run(&store, INFO, &json!([{ "uri": SHOP, "lock": "shop.lock" }])),
        invalid(&format!(
            "{usage}: unknown field `lock`, expected `uri` or `editions`"
        )),
    );
    assert_eq!(
        run(&store, INFO, &json!([{ "editions": ["java"] }])),
        invalid(&format!("{usage}: missing field `uri`")),
    );
    assert_eq!(
        run(&store, INFO, &json!([{ "uri": SHOP, "editions": "java" }])),
        invalid(&format!(
            "{usage}: invalid type: string \"java\", expected a sequence"
        )),
    );
    assert_eq!(
        run(&store, INFO, &json!([{ "uri": SHOP, "editions": [] }])),
        invalid(
            "`cairn.info` `editions` names no edition; list at least one of \"java\", \
             \"bedrock\", or leave it out for both"
        ),
    );
    assert_eq!(
        run(
            &store,
            INFO,
            &json!([{ "uri": SHOP, "editions": ["java", ""] }])
        ),
        invalid(
            "`cairn.info` `editions` holds an empty entry; each entry is \"java\" or \"bedrock\""
        ),
    );
    assert_eq!(
        run(
            &store,
            INFO,
            &json!([{ "uri": SHOP, "editions": ["pocket"] }])
        ),
        invalid(
            "`cairn.info` `editions`: unknown edition `pocket`. Valid: java, bedrock. Fix: pass \
             one of the supported edition names"
        ),
    );
    assert_eq!(
        run(
            &store,
            INFO,
            &json!([{ "uri": "file:///no/such/dir/other.crn" }])
        ),
        invalid(
            "`cairn.info` reports on a document the editor has open, and \
             file:///no/such/dir/other.crn is not open; send `textDocument/didOpen` for it first"
        ),
    );
    assert_eq!(
        Command::from_params(&store, json!({ "arguments": [] })).and_then(|read| read.run()),
        invalid("malformed `workspace/executeCommand` params: missing field `command`"),
    );
}

#[test]
fn info_needs_a_local_file_to_find_the_lock_beside() {
    let store = holding("untitled:Untitled-1", CLEAN);
    assert_eq!(
        run(&store, INFO, &json!([{ "uri": "untitled:Untitled-1" }])),
        invalid(
            "`cairn.info` reads the lock beside the source, so it needs a local `file:` URI, and \
             got untitled:Untitled-1"
        ),
    );
}

#[test]
fn a_file_uri_decodes_to_the_path_it_names() {
    let native =
        |unix: &str, windows: &str| Some(PathBuf::from(if cfg!(windows) { windows } else { unix }));
    assert_eq!(
        file_path(&uri("file:///site/my%20shop.crn")),
        native("/site/my shop.crn", r"\site\my shop.crn"),
    );
    assert_eq!(
        file_path(&uri("file:///C:/site/shop.crn")),
        native("/C:/site/shop.crn", r"C:\site\shop.crn"),
    );
    assert_eq!(
        file_path(&uri("file:///c%3A/site/shop.crn")),
        native("/c:/site/shop.crn", r"c:\site\shop.crn"),
    );
    assert_eq!(
        file_path(&uri("FILE://localhost/site/shop.crn")),
        native("/site/shop.crn", r"\site\shop.crn"),
    );
    assert_eq!(
        file_path(&uri("file://server/share/shop.crn")),
        cfg!(windows).then(|| PathBuf::from(r"\\server\share\shop.crn")),
    );
    assert_eq!(file_path(&uri("file://user@server/share/shop.crn")), None);
    assert_eq!(file_path(&uri("file://server:445/share/shop.crn")), None);
    assert_eq!(file_path(&uri("https://example.com/shop.crn")), None);
    assert_eq!(file_path(&uri("file:shop.crn")), None);
    assert_eq!(file_path(&uri("file:///site/%FF.crn")), None);
}

/// `CLEAN` with its walls a row short.
const SHORT_WALLS: &str = "\
theme t:
  slot wall -> @stone

struct s size=2x2
  floor mat_slot=wall
  walls height=3 mat_slot=wall
";

/// A directory holding `name`, the `.nbt` that `source` compiles to at Java 1.21.4.
fn structure_file(source: &str, name: &str) -> (tempfile::TempDir, PathBuf) {
    let module = parse(source).expect("the source parses");
    let target = resolve_target(Edition::Java, "1.21.4").expect("a shipped target");
    let lowered = lower_for_target(&module, Edition::Java, Ok(target.clone()));
    let (scope, array) = lowered.block_ir.structures.first().expect("one struct");
    let prepared =
        prepare_artifact(&lowered.block_ir, scope, array, &target).expect("the array prepares");
    let dir = tempfile::tempdir().expect("a temporary directory");
    let path = dir.path().join(name);
    let mut file = std::fs::File::create(&path).expect("the structure file is created");
    prepared
        .structure
        .write(&mut file)
        .expect("the structure file is written");
    (dir, path)
}

/// Each finding's code, line and column, as the failure document lists them.
fn listed(document: &serde_json::Value) -> Vec<(String, u64, u64)> {
    document["diagnostics"]
        .as_array()
        .expect("a diagnostics array")
        .iter()
        .map(|d| {
            (
                d["code"].as_str().expect("a code").to_owned(),
                d["line"].as_u64().expect("a line"),
                d["col"].as_u64().expect("a column"),
            )
        })
        .collect()
}

#[test]
fn diff_blocks_answers_with_the_report_cairn_diff_blocks_prints() {
    let (_dir, path) = structure_file(CLEAN, "s.nbt");
    let store = holding(SHOP, CLEAN);
    let answer = run(
        &store,
        DIFF_BLOCKS,
        &json!([{ "uri": SHOP, "structure": file_uri(&path) }]),
    )
    .expect("a lift is compared");
    assert_eq!(
        [
            &answer["structure"],
            &answer["target"],
            &answer["saved"],
            &answer["converged"],
            &answer["block_iou"],
            &answer["regions"],
        ],
        [
            &json!("s.nbt"),
            &json!({ "edition": "java", "version": "1.21.4" }),
            &json!("DataVersion 4189 (1.21.4)"),
            &json!(true),
            &json!(1.0),
            &json!([]),
        ],
    );
}

#[test]
fn diff_blocks_compares_the_text_the_editor_holds() {
    let (_dir, path) = structure_file(CLEAN, "s.nbt");
    let store = holding("untitled:Untitled-1", SHORT_WALLS);
    let answer = run(
        &store,
        DIFF_BLOCKS,
        &json!([{ "uri": "untitled:Untitled-1", "structure": file_uri(&path) }]),
    )
    .expect("a lift is compared");
    assert_eq!(
        [&answer["converged"], &answer["code"]],
        [&json!(false), &json!("E_DECOMPILE_DIFF")],
        "the editor's walls are a block short of the file's: {answer}",
    );
}

#[test]
fn diff_blocks_answers_a_refused_source_with_the_failure_document() {
    let (_dir, path) = structure_file(CLEAN, "s.nbt");
    let store = holding(SHOP, DUPLICATE);
    let answer = run(
        &store,
        DIFF_BLOCKS,
        &json!([{ "uri": SHOP, "structure": file_uri(&path) }]),
    )
    .expect("a refusal is still an answer");
    let listed = listed(&answer);
    let expected: Vec<(String, u64, u64)> = [
        ("E_DUPLICATE_SIZE", 1, 19),
        ("E_MISSING_MATERIAL", 2, 3),
        ("E_DUPLICATE_ARG", 2, 18),
        ("E_DUPLICATE_ID", 4, 8),
        ("E_INVALID_MEMBER", 3, 3),
        ("E_INVALID_MEMBER", 4, 3),
    ]
    .into_iter()
    .map(|(code, line, col)| (code.to_owned(), line, col))
    .collect();
    assert_eq!(listed, expected);
}

/// A site whose `b` builds nothing: `nada`'s one member is a plate whose slot binds a state.
const PARTIAL: &str = "theme t:\n  slot floor -> @oak_planks\n  slot plate -> \
                       @oak_pressure_plate[powered=false]\n\ndef box size=3x3:\n  floor \
                       mat_slot=floor\n\ndef nada size=3x3:\n  pressure_plate at=inside.front \
                       offset=1 mat_slot=plate\n\nsite s:\n  place id=a use=box theme=t \
                       at=origin\n  place id=b use=nada theme=t east_of=a gap=2\n";

#[test]
fn diff_blocks_answers_a_run_refused_whole_with_the_lines_that_refuse_it() {
    let (_dir, path) = structure_file(CLEAN, "s.nbt");
    let structure = file_uri(&path);
    let floor = format!("@requires version>=26.3\n{CLEAN}");
    let store = holding(SHOP, &floor);
    assert_eq!(
        run(
            &store,
            DIFF_BLOCKS,
            &json!([{ "uri": SHOP, "structure": structure }]),
        ),
        Err(CommandRefused {
            code: ErrorCode::RequestFailed as i32,
            message: format!(
                "`cairn.diffBlocks` has no report for {SHOP}, and no finding refused it:\n\
                 error[E_VERSION_CAP]: {}:1:1: this file requires version>=26.3 (target \
                 1.21.4).\n  valid java targets: 26.3, 26.4.1\n  fix: lower this floor to 1.21.4 or \
                 below, or save `s.nbt` at java 26.3\n  note: `cairn diff-blocks` builds the \
                 source at the stamp of `s.nbt`, java 1.21.4, so its floors must admit that \
                 target",
                shop_path().display()
            ),
        }),
    );
    let store = holding("untitled:Untitled-1", PARTIAL);
    assert_eq!(
        run(
            &store,
            DIFF_BLOCKS,
            &json!([{ "uri": "untitled:Untitled-1", "structure": structure }]),
        ),
        Err(CommandRefused {
            code: ErrorCode::RequestFailed as i32,
            message: "`cairn.diffBlocks` has no report for untitled:Untitled-1, and no finding \
                      refused it:\nerror[E_PARTIAL_BUILD]: untitled:Untitled-1: 1 of 2 \
                      requested scopes did not lower; refusing to compare a partial build\n  \
                      note: `site::s::b` produced no voxels"
                .to_owned(),
        }),
        "a document that names no file is named by its URI",
    );
}

#[test]
fn each_diff_blocks_refusal_says_what_the_command_takes() {
    let (dir, path) = structure_file(CLEAN, "s.nbt");
    let structure = file_uri(&path);
    let store = holding(SHOP, CLEAN);
    let usage = "`cairn.diffBlocks` takes one argument, `{ \"uri\": <document>, \"structure\": \
                 <file> }`";
    assert_eq!(
        run(&store, DIFF_BLOCKS, &json!([])),
        invalid(&format!("{usage}, and got 0")),
    );
    assert_eq!(
        run(&store, DIFF_BLOCKS, &json!([{ "uri": SHOP }])),
        invalid(&format!("{usage}: missing field `structure`")),
    );
    assert_eq!(
        run(
            &store,
            DIFF_BLOCKS,
            &json!([{ "uri": SHOP, "structure": structure, "format": "text" }]),
        ),
        invalid(&format!(
            "{usage}: unknown field `format`, expected `uri` or `structure`"
        )),
    );
    assert_eq!(
        run(
            &store,
            DIFF_BLOCKS,
            &json!([{ "uri": "file:///no/such/dir/other.crn", "structure": structure }]),
        ),
        invalid(
            "`cairn.diffBlocks` reports on a document the editor has open, and \
             file:///no/such/dir/other.crn is not open; send `textDocument/didOpen` for it first"
        ),
    );
    assert_eq!(
        run(
            &store,
            DIFF_BLOCKS,
            &json!([{ "uri": SHOP, "structure": "https://example.com/s.nbt" }]),
        ),
        invalid(
            "`cairn.diffBlocks` reads the structure file from disk, so `structure` needs a local \
             `file:` URI, and got https://example.com/s.nbt"
        ),
    );
    let refused = |path: &Path| {
        run(
            &store,
            DIFF_BLOCKS,
            &json!([{ "uri": SHOP, "structure": file_uri(path) }]),
        )
    };
    let schematic = dir.path().join("s.schematic");
    assert_eq!(
        refused(&schematic),
        invalid(&format!(
            "`cairn.diffBlocks` `structure`: `{}` is not a structure file this build reads; a \
             `.schematic` stores the numeric block ids of the releases before 1.13, which this \
             version does not read; save it as a `.schem` from WorldEdit 7 or later and name \
             that; name a `.nbt`, `.litematic`, `.schem` or `.mcstructure` file",
            schematic.display()
        )),
    );
    let missing = dir.path().join("missing.nbt");
    let not_found = std::fs::File::open(&missing).expect_err("the file is absent");
    assert_eq!(
        refused(&missing),
        invalid(&format!(
            "`cairn.diffBlocks` `structure`: cannot read `{}`: {not_found}",
            missing.display()
        )),
    );
    let truncated = dir.path().join("truncated.nbt");
    let bytes = std::fs::read(&path).expect("the structure file reads");
    std::fs::write(&truncated, &bytes[..bytes.len() / 2]).expect("the cut file is written");
    assert_eq!(
        refused(&truncated),
        invalid(&format!(
            "`cairn.diffBlocks` `structure`: cannot read `{}` as a Java structure file: nbt I/O: \
             incomplete deflate stream",
            truncated.display()
        )),
    );
}
