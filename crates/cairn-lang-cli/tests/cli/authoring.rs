//! The authoring page's recipes, its drawings and its member table are what the compiler builds.

use std::collections::BTreeMap;

use cairn_lang_core::block_array::{BlockArray, BlockArrayIr};
use cairn_lang_core::{Edition, Severity, parse};
use cairn_lang_docs::page;
use cairn_lang_formats::build::finding::Finding;
use cairn_lang_formats::build::lowering::{Lowered, lower_for_target};
use cairn_lang_formats::data_version::resolve_target;

use crate::common::{Block, blocks};

const PAGES: [&str; 2] = ["authoring", "ja/authoring"];

const TARGETS: [(Edition, &str); 2] = [(Edition::Java, "1.21.4"), (Edition::Bedrock, "1.21.60")];

fn page_blocks(path: &str) -> Vec<Block<'static>> {
    let page = page(path).unwrap_or_else(|| panic!("this build embeds `{path}`"));
    blocks(page.markdown())
}

fn build(source: &str, (edition, version): (Edition, &str)) -> Lowered {
    let module = parse(source).unwrap_or_else(|error| panic!("{error}\n{source}"));
    lower_for_target(&module, edition, resolve_target(edition, version))
}

/// What a build reports, in order.
fn findings(built: &Lowered) -> Vec<&str> {
    let lowering = built.block_ir.diagnostics.iter().map(Finding::primary);
    let circuits = built.circuits.iter().map(Finding::primary);
    lowering.chain(circuits).collect()
}

/// The `id=` a line writes.
fn id(line: &str) -> Option<&str> {
    line.split_whitespace()
        .find_map(|word| word.strip_prefix("id="))
}

/// The page's house with a recipe's lines put where the page says they go.
fn with_recipe(house: &str, recipe: &str) -> String {
    let (theme, body) = house.split_once("\n\n").expect("a theme, then a struct");
    let (slots, lines) = recipe.split_once("\n\n").unwrap_or(("", recipe));
    let named = |line: &str| {
        let rest = line.trim_start().strip_prefix("slot ")?;
        rest.split_whitespace().next().map(str::to_owned)
    };
    let mut theme: Vec<&str> = theme.lines().collect();
    for slot in slots.lines() {
        theme.retain(|kept| named(kept).is_none() || named(kept) != named(slot));
        theme.push(slot);
    }
    let mut body: Vec<&str> = body.lines().collect();
    for line in lines.lines() {
        if line.starts_with("struct ") {
            body[0] = line;
        } else {
            body.retain(|kept| id(kept).is_none() || id(kept) != id(line));
            body.push(line);
        }
    }
    format!("{}\n\n{}\n", theme.join("\n"), body.join("\n"))
}

/// Hold each letter of a drawing to one block of the build, and each block to one letter.
fn assert_drawn(drawing: &str, array: &BlockArray, place: &str) {
    let mut lines = drawing.lines();
    let cut = lines.next().and_then(|line| line.split_whitespace().next());
    let (axis, cut) = coordinate(cut.expect("a drawing opens with its cut"));
    let mut letters: BTreeMap<char, &str> = BTreeMap::new();
    let mut ids: BTreeMap<&str, char> = BTreeMap::new();
    let mut rows = 0;
    for line in lines {
        let mut words = line.split_whitespace();
        let Some((across, row)) = words
            .next()
            .filter(|word| word.contains('='))
            .map(coordinate)
        else {
            continue;
        };
        rows += 1;
        let drawn = words.next().expect("a row of cells");
        for (x, letter) in (0_u32..).zip(drawn.chars()) {
            let (y, z) = match (axis, across) {
                ("y", "z") => (cut, row),
                ("z", "y") => (row, cut),
                _ => panic!("{place}: a drawing cuts at y= or z= and its rows run along the other"),
            };
            let id = id_at(array, (x, y, z));
            assert_eq!(
                (
                    *letters.entry(letter).or_insert(id),
                    *ids.entry(id).or_insert(letter)
                ),
                (id, letter),
                "{place}: `{letter}` at {x},{y},{z} of\n{drawing}",
            );
        }
    }
    assert!(rows > 0, "{place}: a drawing has rows:\n{drawing}");
}

/// The axis and the number of a word written `axis=number`.
fn coordinate(word: &str) -> (&str, u32) {
    let (axis, number) = word.split_once('=').expect("`axis=number`");
    (axis, number.parse().expect("a whole number"))
}

/// The id of the block at the cell an `at=` of the struct's body names.
fn id_at(array: &BlockArray, (x, y, z): (u32, u32, u32)) -> &str {
    let (from_x, from_y, from_z) = array.at_origin;
    let index = array.dims.index(from_x + x, from_y + y, from_z + z);
    let slot = array.voxels[index.expect("a cell of the struct")];
    &array.palette.entries[usize::from(slot.0)].id
}

#[test]
fn every_recipe_builds_without_a_warning_and_is_what_its_drawing_shows() {
    for path in PAGES {
        let mut house: Option<String> = None;
        let mut built: Option<Lowered> = None;
        let mut drawings = 0;
        for Block { language, text } in page_blocks(path) {
            match language {
                "" => {
                    let source = match &house {
                        None => text.clone(),
                        Some(_) if text.starts_with("theme ") => text.clone(),
                        Some(house) => with_recipe(house, &text),
                    };
                    house.get_or_insert_with(|| text.clone());
                    for target in TARGETS {
                        let lowered = build(&source, target);
                        let found = findings(&lowered);
                        assert!(
                            found.is_empty(),
                            "{path}: {found:?} at {target:?}\n{source}"
                        );
                        assert!(lowered.verdict().is_ok(), "{path}: {target:?}\n{source}");
                        built = Some(lowered);
                    }
                }
                "text" if text.starts_with("y=") || text.starts_with("z=") => {
                    let built = built.as_ref().expect("a listing before its drawing");
                    let array = &built.block_ir.structures[0];
                    assert_drawn(&text, array, path);
                    drawings += 1;
                }
                _ => {}
            }
        }
        assert_eq!(drawings, 9, "{path}");
    }
}

/// A key of a table row.
struct Key {
    name: String,
    /// Whether the table marks it `!`.
    required: bool,
    /// Whether `or` joins it to the key before it.
    instead: bool,
    /// What the table writes after its `=`, each `(…)` in words and every other one a value.
    values: Vec<String>,
}

impl Key {
    /// The value leaving the key out stands for, where it is one.
    fn default_value(&self) -> Option<&str> {
        let first = self.values.first()?;
        (!self.required && !first.starts_with('(')).then_some(first)
    }
}

/// A line of the table: a keyword with the keys one way of writing it takes.
struct Row {
    keyword: String,
    keys: Vec<Key>,
}

/// `text` cut at each `at` that stands outside brackets and quotes.
fn cut(text: &str, at: impl Fn(char) -> bool) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut depth = 0_u32;
    let mut quoted = false;
    for letter in text.chars() {
        match letter {
            '"' => quoted = !quoted,
            '(' | '[' if !quoted => depth += 1,
            ')' | ']' if !quoted => depth -= 1,
            _ => {}
        }
        if depth == 0 && !quoted && at(letter) {
            parts.push(String::new());
        } else {
            parts.last_mut().expect("one part").push(letter);
        }
    }
    parts.retain(|part| !part.is_empty());
    parts
}

/// The rows of the member table at `path`, each with it, a line that starts with a space going on with the one above it.
fn table<'a>(path: &&'a str) -> Vec<(&'a str, Row)> {
    let listed = page_blocks(path)
        .into_iter()
        .find(|block| block.language == "text" && block.text.starts_with("floor "))
        .unwrap_or_else(|| panic!("`{path}` has the member table"));
    let mut rows: Vec<Row> = Vec::new();
    for line in listed.text.lines() {
        let mut words = cut(line, char::is_whitespace).into_iter();
        if !line.starts_with(' ') {
            let keyword = words.next().expect("a keyword");
            rows.push(Row {
                keyword,
                keys: Vec::new(),
            });
        }
        let keys = &mut rows.last_mut().expect("a keyword first").keys;
        let mut instead = false;
        for word in words {
            if word == "or" {
                instead = true;
                continue;
            }
            let (name, values) = word.split_once('=').expect("`key=values`");
            keys.push(Key {
                name: name.trim_end_matches('!').to_owned(),
                required: name.ends_with('!'),
                instead: std::mem::take(&mut instead),
                values: cut(values, |letter| letter == '|'),
            });
        }
    }
    rows.into_iter().map(|row| (*path, row)).collect()
}

/// The body every row is tried in: two storeys under a flat roof wide enough to stand a fixture
/// beside the walls.
const HOST: &str = "\
theme t:
  slot s -> @oak_planks

def piece size=1x1:
  fill mat_slot=s from=0,0,0 to=0,0,0

struct host size=15x15
  floor mat_slot=s
  level id=ground y=0
    walls mat_slot=s height=5
    door  id=entry side=front at=center
    lever at=inside.front offset=2 y=1 facing=up -> sig.a
  level id=upper y=6
    floor mat_slot=s
    walls mat_slot=s height=4 to_roof=true
  place use=piece at=13,1,13
";

const ROOF: &str = "  roof kind=flat mat_slot=s overhang=3\n";

/// The body a `walls` line is tried in, under a roof its `to_roof=` reaches for.
const OPEN: &str = "\
theme t:
  slot s -> @oak_planks

struct host size=5x5
  roof kind=gable
";

/// The body a site's `place` line is tried in, and a line for it to stand beside.
const SITE: &str = "\
theme t:
  slot s -> @oak_planks

def piece size=3x3:
  floor mat_slot=s

site host:
";

const PLACED: &str = "  place id=upper use=piece theme=t at=origin\n";

/// What a row's placeholder stands for, on the keyword and the key named or on every one.
const SAMPLES: &[(&str, &str, &str, &str)] = &[
    ("*", "*", "N", "2"),
    ("*", "*", "SIDE", "back"),
    ("*", "*", "WALL", "back"),
    ("*", "*", "SLOT", "s"),
    ("*", "*", "WxH", "3x2"),
    ("*", "*", "X,Y,Z", "5,1,5"),
    ("*", "*", "FACE", "left.outside"),
    ("*", "*", "inside.SIDE", "inside.back"),
    ("*", "*", "COMPASS", "south"),
    ("*", "*", "ID", "upper"),
    ("*", "*", "DEF", "piece"),
    ("*", "*", "THEME", "t"),
    ("*", "*", "ITEM", "clock"),
    ("*", "*", "NAME", "kebab"),
    ("*", "*", "sig.NAME", "sig.a"),
    ("*", "*", "\"TEXT\"", "\"hi\""),
    ("*", "*", "[\"LINE\",\"LINE\"]", "[\"a\",\"b\"]"),
    ("arch", "to", "X,Y,Z", "8,4,7"),
    ("arch", "step", "X,Y,Z", "0,0,3"),
    ("beam", "at", "SIDE.top", "front.top"),
    ("beam", "at", "ID.top", "entry.top"),
    ("door", "offset", "N", "4"),
    ("column", "step", "X,Y,Z", "2,0,0"),
    ("ladder", "offset", "N", "9"),
    ("staircase", "offset", "N", "7"),
    ("place", "id", "NAME", "here"),
    ("window", "step", "N", "6"),
];

/// Keys a line needs beside the one named, where the table says the two go together.
const BESIDE: &[(&str, &str, &str)] = &[
    ("window", "step", "repeat=2"),
    ("window", "anchor", "offset=5"),
    ("column", "step", "repeat=2"),
    ("arch", "step", "repeat=2"),
];

fn sample(keyword: &str, key: &str, value: &str) -> String {
    let matches = |written: &str, asked: &str| written == asked;
    let found = SAMPLES
        .iter()
        .find(|(k, n, v, _)| matches(k, keyword) && matches(n, key) && matches(v, value))
        .or_else(|| SAMPLES.iter().find(|(k, _, v, _)| *k == "*" && *v == value));
    found.map_or(value, |(.., sample)| sample).to_owned()
}

/// A line of `row` with every key it requires, but the one `without` names, and those of `with`.
fn line(row: &Row, without: Option<&str>, with: &[(&str, &str)]) -> String {
    let mut words = vec![row.keyword.clone()];
    for key in &row.keys {
        let name = key.name.as_str();
        let given = with.iter().any(|(given, _)| *given == name);
        if key.required && !key.instead && !given && without != Some(name) {
            let value = sample(&row.keyword, name, &key.values[0]);
            words.push(format!("{name}={value}"));
        }
    }
    words.extend(with.iter().map(|(key, value)| format!("{key}={value}")));
    words.join(" ")
}

/// What the host builds with `line` in it, a value opening with `@` written through a slot.
fn tried(keyword: &str, line: &str) -> (Vec<(String, Severity)>, BlockArrayIr) {
    let (line, token) = match line.split_once("mat_slot=@") {
        Some((before, rest)) => {
            let (token, after) = rest.split_once(' ').unwrap_or((rest, ""));
            (format!("{before}mat_slot=built {after}"), Some(token))
        }
        None => (line.to_owned(), None),
    };
    let host = match keyword {
        "walls" => OPEN.to_owned(),
        "roof" => HOST.to_owned(),
        "place" if line.contains("at=origin") => SITE.to_owned(),
        "place" if line.contains("theme=") => format!("{SITE}{PLACED}"),
        _ => format!("{HOST}{ROOF}"),
    };
    let token = token.unwrap_or("oak_planks");
    let host = host.replacen('\n', &format!("\n  slot built -> @{token}\n"), 1);
    let children = if keyword == "level" {
        "    fill mat_slot=s from=1,1,1 to=1,1,1\n"
    } else {
        ""
    };
    let source = format!("{host}  {line}\n{children}");
    let built = build(&source, TARGETS[0]).block_ir;
    let found = built.diagnostics.iter();
    let found = found.map(|finding| (finding.primary.clone(), finding.severity()));
    (found.collect(), built)
}

fn errors(keyword: &str, line: &str) -> Vec<String> {
    let (found, _) = tried(keyword, line);
    let errors = found
        .into_iter()
        .filter(|(_, severity)| *severity == Severity::Error);
    errors.map(|(finding, _)| finding).collect()
}

#[test]
fn a_line_builds_with_the_keys_the_table_requires_and_not_without_one_of_them() {
    let mut wrong = Vec::new();
    for (path, row) in PAGES.iter().flat_map(|path| table(path)) {
        let whole = line(&row, None, &[]);
        let found = errors(&row.keyword, &whole);
        if !found.is_empty() {
            wrong.push(format!("{path}: `{whole}`: {found:?}"));
        }
        for key in row.keys.iter().filter(|key| key.required && !key.instead) {
            let short = line(&row, Some(&key.name), &[]);
            if errors(&row.keyword, &short).is_empty() {
                wrong.push(format!("{path}: `{short}` builds"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn leaving_a_key_out_builds_what_the_first_value_the_table_gives_it_builds() {
    let mut wrong = Vec::new();
    for (path, row) in PAGES.iter().flat_map(|path| table(path)) {
        let without = line(&row, None, &[]);
        let (_, left_out) = tried(&row.keyword, &without);
        for key in &row.keys {
            if let Some(value) = key.default_value() {
                let with = line(&row, None, &[(&key.name, value)]);
                let (_, written) = tried(&row.keyword, &with);
                if left_out.structures != written.structures {
                    wrong.push(format!("{path}: `{without}` and `{with}`"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_value_the_table_lists_is_one_its_key_takes() {
    let mut wrong = Vec::new();
    for (path, row) in PAGES.iter().flat_map(|path| table(path)) {
        for (at, key) in row.keys.iter().enumerate() {
            let beside = BESIDE
                .iter()
                .find(|(keyword, name, _)| *keyword == row.keyword && *name == key.name);
            let without = key.instead.then(|| row.keys[at - 1].name.as_str());
            for value in key.values.iter().filter(|value| !value.starts_with('(')) {
                let value = sample(&row.keyword, &key.name, value);
                let mut with = vec![(key.name.as_str(), value.as_str())];
                with.extend(beside.and_then(|(.., beside)| beside.split_once('=')));
                let whole = line(&row, without, &with);
                let found = errors(&row.keyword, &whole);
                if !found.is_empty() {
                    wrong.push(format!("{path}: `{whole}`: {found:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
