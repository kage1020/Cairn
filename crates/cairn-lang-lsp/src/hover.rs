//! Source text + cursor position → what is under the cursor: a keyword's or a `key=`'s entry in
//! `spec/syntax` "Keyword reference", the block a material token names on each edition, or a
//! member's `intent_state` and `resolved_state`.

use std::cell::OnceCell;
use std::num::NonZeroU32;

use cairn_lang_core::ast::{Arg, Edit, Item, Module, Statement, ThemeRule, Value, ValueKind};
use cairn_lang_core::block_array::resolve_block_state;
use cairn_lang_core::intent::{ValueWithSpan, role_of};
use cairn_lang_core::lines::position_at;
use cairn_lang_core::resolve::{TokenKind, classify_token, member_form};
use cairn_lang_core::{
    BlockArray, BlockArrayIr, BlockState, Edition, IntentModule, Member, MemberRole, PaletteIndex,
    Severity, Span, check, lower, lower_to_block_array, parse, resolve,
};
use cairn_lang_docs::Part;
use cairn_lang_formats::build::circuits::synthesized;
use cairn_lang_formats::build::finding::{Finding, Found};
use cairn_lang_formats::builtin_pack;
use cairn_lang_formats::registry::MaterialsIndex;

use crate::line_index::LineIndex;

/// The site the reference's links are relative to.
const SITE: &str = "https://cairn.kage1020.com";

/// The page that holds the keyword reference.
const REFERENCE: &str = "spec/syntax";

/// The editions a hover answers for, in the order it lists them.
const EDITIONS: [Edition; 2] = [Edition::Java, Edition::Bedrock];

/// What hovering `position` in `source` shows, as [`HoverDocument::hover`] answers it.
#[must_use]
pub fn hover(source: &str, position: lsp_types::Position) -> Option<lsp_types::Hover> {
    HoverDocument::new(source.to_owned()).hover(position)
}

/// One text of a document as hover reads it: its parse, and the lowering a member's line reads,
/// which is made the first time one is hovered and then kept.
#[derive(Debug)]
pub struct HoverDocument {
    source: String,
    index: LineIndex,
    module: Option<Module>,
    lowered: OnceCell<Lowered>,
}

impl HoverDocument {
    /// `source`, parsed and not yet lowered.
    #[must_use]
    pub fn new(source: String) -> Self {
        let index = LineIndex::new(&source);
        let module = parse(&source).ok();
        Self {
            source,
            index,
            module,
            lowered: OnceCell::new(),
        }
    }

    /// The text this document was made from.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Whether a hover has lowered this document yet.
    #[cfg(test)]
    pub(crate) fn is_lowered(&self) -> bool {
        self.lowered.get().is_some()
    }

    /// What hovering `position` shows, or `None` when nothing there has a description, the
    /// document does not parse, or it has no such position.
    #[must_use]
    pub fn hover(&self, position: lsp_types::Position) -> Option<lsp_types::Hover> {
        let source = self.source.as_str();
        let offset = self.index.offset_at(source, position)?;
        let module = self.module.as_ref()?;
        let target = target_at(module, source, offset)?;
        let lowered = || self.lowered.get_or_init(|| Lowered::of(module));
        let value = describe(&target, source, lowered)?;
        Some(lsp_types::Hover {
            contents: lsp_types::HoverContents::Markup(lsp_types::MarkupContent {
                kind: lsp_types::MarkupKind::Markdown,
                value,
            }),
            range: Some(self.index.range(source, target.span())),
        })
    }
}

/// A word the cursor can rest on, with the span it covers.
enum Target<'a> {
    /// The keyword opening a top-level item, an `edit` line or a theme's selector row, a member
    /// keyword an `edit`'s target names, or the member form a `slot` row binds.
    Keyword { keyword: &'a str, span: Span },
    /// A member's line, anywhere a key or a `connect`'s `path=` token does not cover.
    Member {
        keyword: &'a str,
        line: Span,
        span: Span,
    },
    /// The `set` of an `edit` line.
    Set { span: Span },
    /// The key of a `key=value` on a member's line, after an `edit`'s `set` or of a member form.
    Argument {
        keyword: &'a str,
        key: &'a str,
        span: Span,
    },
    /// A `@TOKEN` value, and what binds it.
    Token {
        value: &'a Value,
        binder: Binder<'a>,
    },
}

impl Target<'_> {
    fn span(&self) -> &Span {
        match self {
            Self::Keyword { span, .. }
            | Self::Set { span }
            | Self::Member { span, .. }
            | Self::Argument { span, .. } => span,
            Self::Token { value, .. } => &value.span,
        }
    }
}

/// What binds a material token.
enum Binder<'a> {
    /// A theme's `slot NAME -> @TOKEN` row.
    Slot { theme: &'a str, slot: &'a str },
    /// A `key=@TOKEN` binding on a theme's selector row, `row` being the selector as written,
    /// such as `walls[class=outer]`.
    Selector {
        theme: &'a str,
        keyword: &'a str,
        row: &'a str,
        key: &'a str,
    },
    /// A `connect` row's `path=`.
    Path,
}

fn target_at<'a>(module: &'a Module, source: &'a str, offset: usize) -> Option<Target<'a>> {
    for item in &module.items {
        let keyword = item.kind().keyword();
        if let Some(span) = keyword_span(source, item.span().start, keyword)
            && span.contains(&offset)
        {
            return Some(Target::Keyword { keyword, span });
        }
        let found = match item {
            Item::Theme { name, body, .. } => in_theme(name, body, source, offset),
            Item::Def { body, .. } | Item::Struct { body, .. } | Item::Site { body, .. } => {
                in_statements(body, source, offset)
            }
            _ => None,
        };
        if found.is_some() {
            return found;
        }
    }
    module
        .edits
        .iter()
        .find(|edit| edit.span.contains(&offset))
        .and_then(|edit| in_edit(edit, source, offset))
}

fn in_edit<'a>(edit: &'a Edit, source: &str, offset: usize) -> Option<Target<'a>> {
    if let Some(span) = keyword_span(source, edit.span.start, "edit")
        && span.contains(&offset)
    {
        return Some(Target::Keyword {
            keyword: "edit",
            span,
        });
    }
    if let Some((keyword, span)) = edit
        .target
        .keywords()
        .into_iter()
        .find(|(_, span)| span.contains(&offset))
    {
        return Some(Target::Keyword {
            keyword,
            span: span.clone(),
        });
    }
    let after = edit.target.span().end;
    let gap = source[after..].len() - source[after..].trim_start().len();
    if let Some(span) = keyword_span(source, after + gap, "set")
        && span.contains(&offset)
    {
        return Some(Target::Set { span });
    }
    key_at(&edit.set, edit.target.keyword(), offset)
}

/// The key of `args`, which are keys of `keyword`, that `offset` is in.
fn key_at<'a>(args: &'a [Arg], keyword: &'a str, offset: usize) -> Option<Target<'a>> {
    args.iter().find_map(|arg| {
        let span = arg.span.start..arg.span.start + arg.key.len();
        span.contains(&offset).then_some(Target::Argument {
            keyword,
            key: &arg.key,
            span,
        })
    })
}

fn in_theme<'a>(
    theme: &'a str,
    rules: &'a [ThemeRule],
    source: &'a str,
    offset: usize,
) -> Option<Target<'a>> {
    for rule in rules {
        match rule {
            ThemeRule::Slot {
                slot,
                value,
                arguments,
                span,
                ..
            } if span.contains(&offset) => {
                if !is_token(value) {
                    return on_member_form(value, arguments, offset);
                }
                return value.span.contains(&offset).then_some(Target::Token {
                    value,
                    binder: Binder::Slot { theme, slot },
                });
            }
            ThemeRule::Selector {
                keyword,
                bindings,
                span,
                ..
            } if span.contains(&offset) => {
                if let Some(span) = keyword_span(source, span.start, keyword)
                    && span.contains(&offset)
                {
                    return Some(Target::Keyword { keyword, span });
                }
                let row = bindings
                    .first()
                    .map_or(&source[span.clone()], |binding| {
                        &source[span.start..binding.span.start]
                    })
                    .trim_end();
                let row = row.strip_suffix("->").unwrap_or(row).trim_end();
                return bindings
                    .iter()
                    .find(|arg| is_token(&arg.value) && arg.value.span.contains(&offset))
                    .map(|arg| Target::Token {
                        value: &arg.value,
                        binder: Binder::Selector {
                            theme,
                            keyword,
                            row,
                            key: &arg.key,
                        },
                    });
            }
            _ => {}
        }
    }
    None
}

/// The keyword of the member form `value` names, or the key of `arguments` it takes, that
/// `offset` is in.
fn on_member_form<'a>(value: &'a Value, arguments: &'a [Arg], offset: usize) -> Option<Target<'a>> {
    let takes = member_form(value)?;
    let ValueKind::Ident(keyword) = &value.kind else {
        return None;
    };
    if value.span.contains(&offset) {
        return Some(Target::Keyword {
            keyword,
            span: value.span.clone(),
        });
    }
    key_at(arguments, keyword, offset)
        .filter(|target| matches!(target, Target::Argument { key, .. } if takes.contains(key)))
}

fn in_statements<'a>(
    statements: &'a [Statement],
    source: &str,
    offset: usize,
) -> Option<Target<'a>> {
    for statement in statements {
        let found = match statement {
            Statement::Generic {
                keyword,
                args,
                span,
                ..
            } if span.contains(&offset) => {
                Some(on_member_line(keyword, args, span, source, offset))
            }
            Statement::Generic { children, .. } | Statement::EditionGuard { children, .. } => {
                in_statements(children, source, offset)
            }
            _ => None,
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

fn on_member_line<'a>(
    keyword: &'a str,
    args: &'a [Arg],
    line: &Span,
    source: &str,
    offset: usize,
) -> Target<'a> {
    if let Some(key) = key_at(args, keyword, offset) {
        return key;
    }
    for arg in args {
        if keyword == "connect"
            && arg.key == "path"
            && is_token(&arg.value)
            && arg.value.span.contains(&offset)
        {
            return Target::Token {
                value: &arg.value,
                binder: Binder::Path,
            };
        }
    }
    let span = keyword_span(source, line.start, keyword)
        .filter(|span| span.contains(&offset))
        .unwrap_or_else(|| line.clone());
    Target::Member {
        keyword,
        line: line.clone(),
        span,
    }
}

/// The span of `keyword` at `start`, if the source spells it there.
fn keyword_span(source: &str, start: usize, keyword: &str) -> Option<Span> {
    let span = start..start + keyword.len();
    (source.get(span.clone()) == Some(keyword)).then_some(span)
}

fn is_token(value: &Value) -> bool {
    classify_token(value) != TokenKind::NotAToken
}

fn describe<'l>(
    target: &Target<'_>,
    source: &str,
    lowered: impl FnOnce() -> &'l Lowered,
) -> Option<String> {
    match target {
        Target::Keyword { keyword, .. } => entry(keyword, None).map(own_text),
        Target::Set { .. } => nested_entry("set", "edit"),
        Target::Argument { keyword, key, .. } => {
            let name = format!("{key}=");
            nested_entry(&name, keyword).or_else(|| entry(&name, None).map(own_text))
        }
        Target::Member { keyword, line, .. } => {
            let own = own_text(entry(keyword, None)?);
            let state = member_state(lowered(), line, source);
            Some(if state.is_empty() {
                own
            } else {
                format!("{own}\n\n---\n\n{state}")
            })
        }
        Target::Token { value, binder } => Some(describe_token(value, binder)),
    }
}

/// Every entry the keyword reference gives `name`, a keyword or a `key=`, with the term it nests
/// in, in page order.
fn entries(name: &str) -> Vec<(&'static str, Option<&'static str>)> {
    let Some(page) = cairn_lang_docs::page(REFERENCE) else {
        return Vec::new();
    };
    page.cited(&format!("`{name}`"))
        .into_iter()
        .filter_map(|part| match part {
            Part::Term {
                markdown, within, ..
            } => Some((markdown, within)),
            Part::Page | Part::Section(_) => None,
        })
        .collect()
}

/// The keyword reference's entry for `name`, the one nested in the entry for the keyword `within`
/// when given and one nested in none otherwise.
fn entry(name: &str, within: Option<&str>) -> Option<&'static str> {
    let within = within.map(|keyword| format!("`{keyword}`"));
    entries(name)
        .into_iter()
        .find(|(_, owner)| *owner == within.as_deref())
        .map(|(markdown, _)| markdown)
}

/// The own text of the entry for `name` in the one for the keyword `within`, then that keyword's.
fn nested_entry(name: &str, within: &str) -> Option<String> {
    let own = own_text(entry(name, Some(within))?);
    let owner = own_text(entry(within, None)?);
    Some(format!("{own}\n\n{owner}"))
}

/// An entry's own lines, without the entries nested under it, as one paragraph whose links reach
/// the site.
fn own_text(entry: &str) -> String {
    let mut lines = entry.lines().map(str::trim_start);
    let first = lines.next().unwrap_or_default();
    let mut text = first.strip_prefix("- ").unwrap_or(first).to_owned();
    for line in lines.take_while(|line| !line.is_empty() && !line.starts_with("- ")) {
        text.push(' ');
        text.push_str(line);
    }
    text.replace("](/", &format!("]({SITE}/"))
        .replace("](#", &format!("]({SITE}/{REFERENCE}/#"))
}

/// A document's Intent IR, and what lowering it to block arrays makes on each edition.
#[derive(Debug)]
struct Lowered {
    ir: IntentModule,
    editions: [EditionLowering; 2],
}

/// What lowering a document makes on one edition with no version pinned.
#[derive(Debug)]
struct EditionLowering {
    edition: Edition,
    /// The errors the checks and the lowering find, in source order, or when they find none those
    /// synthesizing the `logic` lines and bindings does.
    errors: Vec<Found>,
    built: BlockArrayIr,
}

impl Lowered {
    fn of(module: &Module) -> Self {
        let ir = lower(module);
        // Synthesis takes no edition.
        let synthesis = OnceCell::new();
        let editions = EDITIONS.map(|edition| {
            let resolution = resolve(&ir, Some(edition));
            let registry = builtin_pack(edition).view(None);
            let built = lower_to_block_array(&ir, &resolution, Some(&registry));
            let mut errors = errors(module, &ir, edition, &built);
            if errors.is_empty() {
                errors.clone_from(synthesis.get_or_init(|| synthesis_errors(&ir)));
            }
            EditionLowering {
                edition,
                errors,
                built,
            }
        });
        Self { ir, editions }
    }
}

/// The member whose own line starts at `start` among `members` and their children.
fn find(members: &[Member], start: usize) -> Option<&Member> {
    members.iter().find_map(|member| {
        if member.span.start == start {
            Some(member)
        } else {
            find(&member.children.members, start)
        }
    })
}

/// The member whose own line starts at `start`, in any body.
fn member_at(ir: &IntentModule, start: usize) -> Option<&Member> {
    ir.structs
        .iter()
        .find_map(|s| find(&s.members, start))
        .or_else(|| ir.defs.iter().find_map(|d| find(&d.members, start)))
        .or_else(|| ir.sites.iter().find_map(|s| find(&s.placements, start)))
}

/// The `id=` and `intent_state` of the member whose line is `line`, and on each edition its
/// `resolved_state` or why `cairn lower` refuses the document; empty when there is none of these.
fn member_state(lowered: &Lowered, line: &Span, source: &str) -> String {
    let member = member_at(&lowered.ir, line.start);
    let mut lines = Vec::new();
    if let Some(member) = member {
        if let Some(id) = &member.id {
            lines.push(format!("`id={id}`"));
        }
        let written: Vec<String> = member
            .intent_state
            .iter()
            .map(|(key, value)| format!("`{key}={}`", &source[value.span.clone()]))
            .collect();
        lines.push(if written.is_empty() {
            "**`intent_state`**: nothing written".to_owned()
        } else {
            format!("**`intent_state`**: {}", written.join(", "))
        });
    }
    for lowering in &lowered.editions {
        let edition = lowering.edition.as_str();
        if let Some(refused) = refusal(&lowering.errors, line, source) {
            lines.push(format!(
                "**`resolved_state`** on {edition}: `cairn lower --edition {edition}` refuses \
                 this document {refused}"
            ));
        } else if let Some(resolved) =
            member.and_then(|member| resolved_state(&lowered.ir, member, &lowering.built, source))
        {
            lines.push(format!(
                "**`resolved_state`** on {edition}, with no version pinned:{resolved}"
            ));
        }
    }
    lines.join("\n\n")
}

/// The errors the checks and `built`'s lowering find on `edition`, in source order.
fn errors(
    module: &Module,
    ir: &IntentModule,
    edition: Edition,
    built: &BlockArrayIr,
) -> Vec<Found> {
    in_source_order(
        check(module, ir, Some(edition))
            .into_iter()
            .chain(built.diagnostics.iter().cloned())
            .map(Found::Core),
    )
}

/// The errors synthesizing the `logic` lines and bindings of `ir` finds, in source order.
fn synthesis_errors(ir: &IntentModule) -> Vec<Found> {
    in_source_order(synthesized(ir, []).into_iter().map(Found::Circuit))
}

/// The errors among `found`, in source order.
fn in_source_order(found: impl Iterator<Item = Found>) -> Vec<Found> {
    let mut errors: Vec<Found> = found
        .filter(|finding| finding.severity() == Severity::Error)
        .collect();
    errors.sort_by_key(|error| (error.span().start, error.span().end));
    errors
}

/// What `errors` make `cairn lower` refuse the document for: the codes of those on `line`, else
/// the first one with its line, and how many more there are; `None` without an error.
fn refusal(errors: &[Found], line: &Span, source: &str) -> Option<String> {
    let first = errors.first()?;
    let here: Vec<&Found> = errors
        .iter()
        .filter(|error| line.contains(&error.span().start))
        .collect();
    let (named, place) = if here.is_empty() {
        let at = position_at(source, first.span().start);
        (vec![first], format!("line {}", at.line))
    } else {
        (here, "this line".to_owned())
    };
    let mut codes: Vec<String> = Vec::new();
    for error in &named {
        let code = format!("`{}`", error.code_str());
        if !codes.contains(&code) {
            codes.push(code);
        }
    }
    let more = match errors.len() - named.len() {
        0 => String::new(),
        1 => ", and 1 more error".to_owned(),
        more => format!(", and {more} more errors"),
    };
    Some(format!("for {} on {place}{more}", and_list(&codes)))
}

/// `items` as an English list: `a`, `a and b`, `a, b, and c`.
fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} and {second}"),
        [head @ .., last] => format!("{}, and {last}", head.join(", ")),
    }
}

/// What `member` holds in each structure `built` lays, to a line: each block state with its cell
/// count, or the line of each body `place` that builds its def there; `None` for a `site`'s
/// `place`, a `level` or a `circuit` row.
fn resolved_state(
    ir: &IntentModule,
    member: &Member,
    built: &BlockArrayIr,
    source: &str,
) -> Option<String> {
    let start = member.span.start;
    let scopes: Vec<String> = match &member.role {
        // A `level` paints nothing itself, and hover lays no circuit.
        MemberRole::Level | MemberRole::Circuit => return None,
        // Its def's own lines list the cells of the placement.
        MemberRole::Place
            if ir
                .sites
                .iter()
                .any(|site| find(&site.placements, start).is_some()) =>
        {
            return None;
        }
        MemberRole::Connect => built
            .walkways
            .iter()
            .filter(|(_, walkway)| walkway.span.start == start)
            .filter_map(|(scope, _)| {
                let array = built.structures.get(scope.as_str())?;
                Some(scope_line(scope.as_str(), &held(array)))
            })
            .collect(),
        _ => member_lines(built, start, &places_building(ir, start), source),
    };
    Some(if scopes.is_empty() {
        " no cell".to_owned()
    } else {
        format!("\n{}", scopes.join("\n"))
    })
}

/// A list item for each structure `built` lays cells of the member at `start` in, which an entity
/// has none of: each block state with its cell count, then the line of each of `places` that builds it there.
fn member_lines(built: &BlockArrayIr, start: usize, places: &[usize], source: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for (scope, members) in &built.members {
        for resolved in members
            .iter()
            .filter(|resolved| resolved.span.start == start && !resolved.resolved_state.is_empty())
        {
            let blocks: Vec<(&BlockState, u32)> = resolved
                .resolved_state
                .iter()
                .map(|block| (&block.state, block.runs.iter().map(|run| run.len).sum()))
                .collect();
            lines.push(scope_line(scope, &blocks));
        }
        let mut building: Vec<NonZeroU32> = members
            .iter()
            .filter(|resolved| places.contains(&resolved.span.start))
            .map(|resolved| position_at(source, resolved.span.start).line)
            .collect();
        building.sort_unstable();
        for line in building {
            lines.push(format!("- `{scope}`: built by the `place` on line {line}"));
        }
    }
    lines
}

/// Where each `place` in a `struct` or `def` body that builds the def holding the line at `start`
/// starts, since such a `place` builds every line of that def.
fn places_building(ir: &IntentModule, start: usize) -> Vec<usize> {
    let Some(def) = ir
        .defs
        .iter()
        .find(|def| find(&def.members, start).is_some())
    else {
        return Vec::new();
    };
    let mut places = Vec::new();
    let bodies = ir
        .structs
        .iter()
        .map(|s| s.members.as_slice())
        .chain(ir.defs.iter().map(|d| d.members.as_slice()));
    for body in bodies {
        places_of(body, &def.name, &mut places);
    }
    places
}

/// Adds to `places` where each `place` of `def` among `members` and their children starts.
fn places_of(members: &[Member], def: &str, places: &mut Vec<usize>) {
    for member in members {
        if matches!(member.role, MemberRole::Place) && member.used_def() == Some(def) {
            places.push(member.span.start);
        }
        places_of(&member.children.members, def, places);
    }
}

/// A list item naming `scope` and each block state with how many cells hold it.
fn scope_line(scope: &str, blocks: &[(&BlockState, u32)]) -> String {
    let blocks: Vec<String> = blocks
        .iter()
        .map(|(state, cells)| {
            let unit = if *cells == 1 { "cell" } else { "cells" };
            format!("`{}` in {cells} {unit}", spelled(state))
        })
        .collect();
    format!("- `{scope}`: {}", blocks.join(", "))
}

/// Each block state other than air and a structure void that `array` holds, with how many cells
/// hold it.
fn held(array: &BlockArray) -> Vec<(&BlockState, u32)> {
    let mut cells = vec![0_u32; array.palette.entries.len()];
    for voxel in array
        .voxels
        .iter()
        .filter(|voxel| **voxel != PaletteIndex::AIR)
    {
        cells[usize::from(voxel.0)] += 1;
    }
    array
        .palette
        .entries
        .iter()
        .zip(cells)
        .filter(|(state, cells)| *cells > 0 && !state.is_structure_void())
        .collect()
}

/// `state` as a block id with its state literal.
fn spelled(state: &BlockState) -> String {
    if state.properties.is_empty() {
        state.id.clone()
    } else {
        format!("{}[{}]", state.id, state.properties_text())
    }
}

fn describe_token(value: &Value, binder: &Binder<'_>) -> String {
    let ValueKind::Token(inner) = &value.kind else {
        unreachable!("a target's token is a `ValueKind::Token`");
    };
    let bound = match binder {
        Binder::Slot { theme, slot } => format!("bound to slot `{slot}` by theme `{theme}`"),
        Binder::Selector {
            theme,
            keyword,
            row,
            key,
        } => {
            let bound = format!("bound to `{key}=` by the `{row}` row of theme `{theme}`");
            if role_of(keyword).binding_key(key).is_none() {
                return format!(
                    "`@{inner}`, {bound}\n\n`{key}=` is not a key a theme binds on `{keyword}`, \
                     so this value lays nothing"
                );
            }
            bound
        }
        Binder::Path => "the `path=` of this `connect` row".to_owned(),
    };
    let editions: Vec<String> = EDITIONS
        .into_iter()
        .map(|edition| {
            let resolved = resolved_on(value, inner, edition);
            format!("- {}: {resolved}", edition.as_str())
        })
        .collect();
    format!("`@{inner}`, {bound}\n\n{}", editions.join("\n"))
}

/// The block `@inner` names on `edition` with no version pinned, with an abstract token's
/// per-version overrides, and where a version writes it under another id or refuses it.
fn resolved_on(value: &Value, inner: &str, edition: Edition) -> String {
    let pack = builtin_pack(edition);
    let written = |state: &BlockState| -> Vec<(&str, Option<String>)> {
        pack.blocks()
            .versions()
            .map(|version| (version, pack.view(Some(version)).written_id(state)))
            .collect()
    };
    if classify_token(value) == TokenKind::Abstract {
        return abstract_resolved(
            pack.materials(),
            |id| written(&BlockState::bare(id)),
            inner,
            edition,
        );
    }
    let Ok(state) = resolve_block_state(&ValueWithSpan::from_value(value.clone()), None) else {
        unreachable!("a canonical token resolves without a registry");
    };
    let mut said = vec![format!("`{}`", spelled(&state))];
    said.extend(exceptions(&state.id, &written(&state), edition));
    said.join(", ")
}

/// The block the abstract token `@inner` names in `materials` with no version pinned, where one
/// of the versions that build it writes it under another id or refuses it, then each `overrides`
/// row's block with its version; `written` is the id each version writes a block under.
fn abstract_resolved<'v>(
    materials: &MaterialsIndex,
    written: impl Fn(&str) -> Vec<(&'v str, Option<String>)>,
    inner: &str,
    edition: Edition,
) -> String {
    let Some(default) = materials.lookup_id(inner) else {
        return format!("the materials catalog has no `@{inner}`");
    };
    let overrides: Vec<(&str, &str)> = materials
        .mappings()
        .filter(|(token, _, _)| *token == inner)
        .filter_map(|(_, version, id)| Some((version?, id)))
        .collect();
    let mut defaulting = written(default);
    defaulting.retain(|(version, _)| !overrides.iter().any(|(at, _)| at == version));
    let mut said = vec![format!("`{default}`")];
    said.extend(exceptions(default, &defaulting, edition));
    said.extend(
        overrides
            .iter()
            .map(|(version, id)| format!("`{id}` at {version}")),
    );
    said.join(", ")
}

/// The phrases to say after the name of block `id`, which each version writes under the id `written`
/// pairs it with: the versions that build it when not all do, then each other id with the versions
/// that write it.
fn exceptions(id: &str, written: &[(&str, Option<String>)], edition: Edition) -> Vec<String> {
    let mut building = Vec::new();
    let mut others: Vec<(&str, Vec<&str>)> = Vec::new();
    for (version, spelling) in written {
        let Some(spelling) = spelling.as_deref() else {
            continue;
        };
        building.push(*version);
        if spelling == id {
            continue;
        }
        match others.iter_mut().find(|(other, _)| *other == spelling) {
            Some((_, versions)) => versions.push(version),
            None => others.push((spelling, vec![version])),
        }
    }
    if building.is_empty() {
        return vec![format!("which no {} version builds", edition.as_str())];
    }
    let mut said = Vec::new();
    if building.len() < written.len() {
        said.push(format!("built only at {}", building.join(", ")));
    }
    said.extend(
        others
            .iter()
            .map(|(other, versions)| format!("written `{other}` at {}", versions.join(", "))),
    );
    said
}

#[cfg(test)]
mod tests;
