//! Source text + cursor position → the closed-vocabulary set valid there: whole for a keyword, a
//! slot name or a selector row's binding key, and for a material token the tokens matching what is
//! typed, bounded.
//!
//! The context is read from the text, not a parse: a document mid-keystroke rarely parses, and
//! Cairn is line-oriented (`spec/syntax` "Lexical").

use std::collections::{BTreeSet, HashSet};
use std::sync::OnceLock;

use cairn_lang_core::Edition;
use cairn_lang_core::Span;
use cairn_lang_core::ast::{BodyLevel, ItemKind, NonMemberKeyword};
use cairn_lang_core::block_array::BlockState;
use cairn_lang_core::intent::{BindingKey, BodyKind, MemberRole, role_of};
use cairn_lang_core::lex::scan_line;
use cairn_lang_core::parse::{EDIT, SET};
use cairn_lang_formats::builtin_pack;
use cairn_lang_formats::registry::{MaterialsIndex, PackView};

use crate::line_index::LineIndex;

/// Where the cursor sits, and the byte span of the partial token to replace.
enum Context {
    /// First word of an indent-0 line: a top-level item keyword, or `edit`.
    TopLevelKeyword { replace: Span },
    /// The word after an `edit` line's target: `set`.
    EditSet { replace: Span },
    /// The word after `edit`: the member keyword of the line the patch edits.
    EditTarget { replace: Span },
    /// First word of an indented line in the body of an item of `kind`, standing at `level`: a
    /// member keyword that body reads (in a `theme`, `slot` or a selector's), or another keyword
    /// whose line stands there.
    MemberKeyword {
        replace: Span,
        kind: ItemKind,
        level: BodyLevel,
        members: Members,
    },
    /// First word of an indented line under a header that does not resolve: any member keyword.
    UnscopedMemberKeyword { replace: Span },
    /// A key position right of a `theme` selector row's arrow: a key that row's keyword binds and
    /// the row does not bind yet.
    BindingKey {
        replace: Span,
        keys: Vec<BindingKey>,
    },
    /// Value position of `mat_slot=`: a slot name declared by a theme.
    SlotName { replace: Span },
    /// Right after `@` outside the header position: a material token.
    MaterialToken { replace: Span },
    /// Right after the `@` that opens an indented line: `edition`, the only guard there is.
    GuardWord { replace: Span },
    /// The word after an indented line's `@edition`: an edition.
    EditionName { replace: Span },
    /// First word of a line indented under an `@edition` guard: a keyword of the escape-hatch
    /// layer, or an entity's, whose line stands there when it writes `nbt=`.
    GuardedMemberKeyword { replace: Span },
    /// First word of a line indented under a `raw_repeat`: a raw member it writes again.
    RepeatedMemberKeyword { replace: Span },
}

/// Which of the members its item's body reads a body line may hold (`spec/syntax` "Nesting").
#[derive(Clone, Copy, PartialEq, Eq)]
enum Members {
    /// All of them, at the body's own level.
    Every,
    /// Those a `level` groups, under one of the body's own.
    Grouped,
    /// None, under a member that groups nothing.
    Nothing,
}

impl Members {
    /// Whether a line may hold the member `keyword` opens.
    fn admit(self, keyword: &str) -> bool {
        match self {
            Self::Every => true,
            Self::Grouped => !matches!(role_of(keyword), MemberRole::Level | MemberRole::Circuit),
            Self::Nothing => false,
        }
    }
}

/// A `slot NAME -> TARGET` declaration found by the document scan.
struct SlotDecl {
    name: String,
    /// The arrow's right side, comment stripped.
    target: String,
    theme: Option<String>,
}

/// The most items a material-token answer holds; a longer answer is cut there and marked incomplete.
pub const MATERIAL_ITEM_LIMIT: usize = 100;

/// The completion candidates at `position`, or `None` when the document has no such position.
#[must_use]
pub fn completions(
    source: &str,
    position: lsp_types::Position,
) -> Option<lsp_types::CompletionList> {
    let index = LineIndex::new(source);
    let offset = index.offset_at(source, position)?;
    let whole = |items| lsp_types::CompletionList {
        is_incomplete: false,
        items,
    };
    Some(match context_at(source, offset) {
        None => whole(Vec::new()),
        Some(Context::TopLevelKeyword { replace }) => whole(keyword_items(
            &index,
            source,
            &replace,
            ItemKind::ALL
                .into_iter()
                .map(|kind| (kind.keyword(), "top-level item"))
                .chain(std::iter::once((EDIT, "edit patch"))),
        )),
        Some(Context::EditSet { replace }) => whole(keyword_items(
            &index,
            source,
            &replace,
            std::iter::once((SET, "keys the edit sets")),
        )),
        Some(Context::EditTarget { replace }) => whole(keyword_items(
            &index,
            source,
            &replace,
            member_commands(BodyKind::Geometry),
        )),
        Some(Context::MemberKeyword {
            replace,
            kind,
            level,
            members,
        }) => whole(keyword_items(
            &index,
            source,
            &replace,
            body_keywords(kind)
                .into_iter()
                .filter(|(keyword, _)| members.admit(keyword))
                .chain(non_member_keywords(kind, level)),
        )),
        Some(Context::UnscopedMemberKeyword { replace }) => whole(keyword_items(
            &index,
            source,
            &replace,
            cairn_lang_core::intent::known_keywords()
                .iter()
                .map(|kw| (*kw, "member command")),
        )),
        Some(Context::BindingKey { replace, keys }) => {
            whole(binding_key_items(&index, source, &replace, keys))
        }
        Some(Context::SlotName { replace }) => whole(slot_name_items(&index, source, &replace)),
        Some(Context::MaterialToken { replace }) => {
            material_items(&index, source, &replace, offset)
        }
        Some(Context::GuardWord { replace }) => whole(keyword_items(
            &index,
            source,
            &replace,
            std::iter::once(("edition", "edition guard")),
        )),
        Some(Context::EditionName { replace }) => whole(keyword_items(
            &index,
            source,
            &replace,
            [Edition::Java, Edition::Bedrock]
                .into_iter()
                .map(|edition| (edition.as_str(), "edition")),
        )),
        Some(Context::GuardedMemberKeyword { replace }) => {
            whole(keyword_items(&index, source, &replace, guarded_keywords()))
        }
        Some(Context::RepeatedMemberKeyword { replace }) => whole(keyword_items(
            &index,
            source,
            &replace,
            cairn_lang_core::intent::known_keywords()
                .iter()
                .filter(|kw| role_of(kw).is_repeatable())
                .map(|kw| (*kw, "repeated raw member")),
        )),
    })
}

/// Each member keyword a `body` reads, with its completion detail.
fn member_commands(body: BodyKind) -> impl Iterator<Item = (&'static str, &'static str)> {
    body.allowed_keywords()
        .into_iter()
        .map(|kw| (kw, "member command"))
}

/// Each member keyword the body of an item of `kind` reads, with its completion detail.
fn body_keywords(kind: ItemKind) -> Vec<(&'static str, &'static str)> {
    match kind {
        ItemKind::Theme => std::iter::once(("slot", "slot binding"))
            .chain(
                cairn_lang_core::intent::known_keywords()
                    .iter()
                    .map(|kw| (*kw, "theme selector")),
            )
            .collect(),
        ItemKind::Site => member_commands(BodyKind::Site).collect(),
        ItemKind::Struct | ItemKind::Def => member_commands(BodyKind::Geometry).collect(),
    }
}

/// Each keyword other than a member's whose line stands in the body of an item of `kind` at
/// `level`, with its completion detail.
fn non_member_keywords(
    kind: ItemKind,
    level: BodyLevel,
) -> impl Iterator<Item = (&'static str, &'static str)> {
    NonMemberKeyword::ALL
        .into_iter()
        .filter(move |keyword| keyword.stands_in(kind, level))
        // A `site` reads these lines, but has no base plane to lay a circuit under.
        .filter(move |keyword| {
            kind != ItemKind::Site
                || !matches!(keyword, NonMemberKeyword::Logic | NonMemberKeyword::Assert)
        })
        .map(|keyword| {
            let detail = match keyword {
                NonMemberKeyword::Logic => "logic binding",
                NonMemberKeyword::Assert => "assertion",
                NonMemberKeyword::Requires => "version floor",
            };
            (keyword.keyword(), detail)
        })
}

/// Each keyword whose line an `@edition` guard may hold, with its completion detail.
fn guarded_keywords() -> impl Iterator<Item = (&'static str, &'static str)> {
    cairn_lang_core::intent::known_keywords()
        .iter()
        .filter(|kw| role_of(kw).is_escape_hatch() || role_of(kw).reads_nbt())
        .map(|kw| {
            let role = role_of(kw);
            let detail = if role.is_tier0_part() {
                "Tier 0 part"
            } else if role.is_escape_hatch() && role.places_an_entity() {
                "entity by id"
            } else if role.places_an_entity() {
                "entity with nbt="
            } else {
                "raw member"
            };
            (*kw, detail)
        })
}

/// Characters a partial token may contain, the dot for abstract material tokens.
fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '.'
}

/// Byte offset of the first `#` in `line` that opens a comment.
fn comment_start(line: &str) -> Option<usize> {
    scan_line(line).comment
}

/// Classify the cursor's byte offset into a completion [`Context`].
fn context_at(source: &str, offset: usize) -> Option<Context> {
    let line_start = cairn_lang_core::lines::start_of(source, offset);
    let (outside, in_table) = lines_outside_truth_tables(&source[..line_start]);
    // A truth table's rows are bits, which no vocabulary completes.
    if in_table {
        return None;
    }
    let prefix = &source[line_start..offset];
    // Comments, strings and NBT compounds take free-form text.
    let scan = scan_line(prefix);
    if scan.comment.is_some() || scan.in_literal {
        return None;
    }
    let token_start = line_start + token_start_of(prefix);
    let token_end = offset
        + source[offset..]
            .find(|c: char| !is_token_char(c))
            .unwrap_or(source.len() - offset);
    let replace = token_start..token_end;
    let before_token = &source[line_start..token_start];
    if let Some(head) = before_token.strip_suffix('@') {
        // `@` opening a line is a header directive, or in a body an edition guard.
        if head.is_empty() {
            return None;
        }
        if head.trim_start().is_empty() {
            return guard_may_open(&outside, head.len()).then_some(Context::GuardWord { replace });
        }
        return Some(Context::MaterialToken { replace });
    }
    if before_token.starts_with(char::is_whitespace)
        && before_token.ends_with(char::is_whitespace)
        && before_token.trim().strip_prefix('@').map(str::trim_start) == Some("edition")
    {
        let indent = before_token.len() - before_token.trim_start().len();
        return guard_may_open(&outside, indent).then_some(Context::EditionName { replace });
    }
    if let Some(head) = before_token.strip_suffix('=') {
        return match &head[token_start_of(head)..] {
            // Not where `mat_slot=` is unread: `check` would report any slot offered as ignored.
            "mat_slot"
                if role_of(
                    edit_target_keyword(before_token).unwrap_or(line_keyword(before_token)),
                )
                .unread_argument("mat_slot")
                .is_none() =>
            {
                Some(Context::SlotName { replace })
            }
            _ => None,
        };
    }
    if enclosing_item_keyword(&outside) == Some("theme")
        && let Some(keys) = unbound_keys(before_token)
    {
        return Some(Context::BindingKey { replace, keys });
    }
    if let Some(rest) = before_token.strip_prefix(EDIT)
        && rest.starts_with(char::is_whitespace)
    {
        return edit_line_context(rest, replace);
    }
    if !before_token.trim_start().is_empty() {
        return None;
    }
    let indent = before_token.len();
    if indent == 0 {
        return Some(Context::TopLevelKeyword { replace });
    }
    body_line_context(&outside, indent, replace)
}

/// What the first word of a line indented `indent` after `lines` takes: a word of the line it
/// stands under, or of the item whose body holds it.
fn body_line_context(lines: &[&str], indent: usize, replace: Span) -> Option<Context> {
    let parent = parent_line(lines, indent);
    if parent.is_some_and(|(_, line)| line_keyword(line) == "raw_repeat")
        && matches!(enclosing_item_keyword(lines), Some("struct" | "def"))
    {
        return Some(Context::RepeatedMemberKeyword { replace });
    }
    if parent.is_some_and(|(_, line)| opens_a_guard(line)) {
        // What a guard holds is misplaced in a `site` body, guarded or not.
        return (enclosing_item_keyword(lines) != Some("site"))
            .then_some(Context::GuardedMemberKeyword { replace });
    }
    let Some(kind) = ItemKind::ALL
        .into_iter()
        .find(|kind| enclosing_item_keyword(lines) == Some(kind.keyword()))
    else {
        return Some(Context::UnscopedMemberKeyword { replace });
    };
    let members = match parent.filter(|(own, _)| *own > 0) {
        None => Members::Every,
        Some((_, line)) if !holds_lines(line, kind) => return None,
        Some((own, line))
            if matches!(role_of(line_keyword(line)), MemberRole::Level)
                && kind != ItemKind::Site
                && body_level(lines, own) == BodyLevel::Own =>
        {
            Members::Grouped
        }
        Some(_) => Members::Nothing,
    };
    Some(Context::MemberKeyword {
        replace,
        kind,
        level: body_level(lines, indent),
        members,
    })
}

/// Whether the parser reads a line indented under `line`, one of the body of an item of `kind`.
fn holds_lines(line: &str, kind: ItemKind) -> bool {
    kind != ItemKind::Theme
        && NonMemberKeyword::ALL
            .iter()
            .all(|statement| statement.keyword() != line_keyword(line))
}

/// Where a line indented `indent` after `lines` stands in its item's body.
fn body_level(lines: &[&str], indent: usize) -> BodyLevel {
    let mut level = BodyLevel::Own;
    let mut below = indent;
    while let Some((own, line)) = parent_line(lines, below).filter(|(own, _)| *own > 0) {
        if opens_a_guard(line) {
            return BodyLevel::UnderGuard;
        }
        level = BodyLevel::UnderMember;
        below = own;
    }
    level
}

/// The keys a theme selector row's keyword binds that the row does not, when `before` is the row
/// up to a key position right of its arrow (`spec/materials-themes` "Selector bindings").
fn unbound_keys(before: &str) -> Option<Vec<BindingKey>> {
    let row = before.trim_start();
    if row.len() == before.len() {
        return None;
    }
    let keyword = line_keyword(row);
    let role = role_of(keyword);
    if matches!(role, MemberRole::Other(_)) {
        return None;
    }
    let attrs = row[keyword.len()..].trim_start().strip_prefix('[')?;
    let (mut depth, mut in_string) = (1_usize, false);
    let close = attrs.char_indices().find_map(|(i, c)| {
        match c {
            '"' => in_string = !in_string,
            '[' if !in_string => depth += 1,
            ']' if !in_string => depth -= 1,
            _ => {}
        }
        (depth == 0).then_some(i)
    })?;
    let bindings = attrs[close + 1..].trim_start().strip_prefix("->")?;
    if !(bindings.is_empty() || bindings.ends_with(char::is_whitespace)) {
        return None;
    }
    let written: Vec<&str> = bindings
        .split_whitespace()
        .filter_map(|pair| pair.split_once('=').map(|(key, _)| key))
        .collect();
    Some(
        role.binding_keys()
            .iter()
            .copied()
            .filter(|key| !written.contains(&key.key()))
            .collect(),
    )
}

/// What an `edit` line takes at a word boundary, given `rest`, the line after its `edit`: the
/// target's member keyword first, then `set`.
fn edit_line_context(rest: &str, replace: Span) -> Option<Context> {
    if !rest.ends_with(char::is_whitespace) {
        return None;
    }
    match words_outside_brackets(rest)?.as_slice() {
        [] => Some(Context::EditTarget { replace }),
        [_target] => Some(Context::EditSet { replace }),
        _ => None,
    }
}

/// The whitespace-separated words of `text`, a bracket's spaces kept inside its word, or `None`
/// while a bracket is open.
fn words_outside_brackets(text: &str) -> Option<Vec<&str>> {
    let mut words = Vec::new();
    let mut depth = 0usize;
    let mut start = None;
    for (i, c) in text.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if c.is_whitespace() && depth == 0 {
            if let Some(from) = start.take() {
                words.push(&text[from..i]);
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }
    if depth > 0 {
        return None;
    }
    if let Some(from) = start {
        words.push(&text[from..]);
    }
    Some(words)
}

/// The keyword of the members an `edit` line selects, its address's last step's, when `line`
/// is an `edit` line that has written one.
fn edit_target_keyword(line: &str) -> Option<&str> {
    let rest = line.strip_prefix(EDIT)?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let target = *words_outside_brackets(rest)?.first()?;
    // A step ends in `]`, and a side's own dots never follow one.
    let step = target.rsplit_once("].").map_or(target, |(_, last)| last);
    let end = step
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(step.len());
    Some(&step[..end])
}

/// The word `line` opens with after its indent.
fn line_keyword(line: &str) -> &str {
    let trimmed = line.trim_start();
    let end = trimmed
        .find(|c: char| !is_token_char(c))
        .unwrap_or(trimmed.len());
    &trimmed[..end]
}

/// The lines of `text` outside every truth table's braces, and whether a table is still open
/// where `text` ends (`spec/syntax` "Literals and separators").
fn lines_outside_truth_tables(text: &str) -> (Vec<&str>, bool) {
    let mut outside = Vec::new();
    let mut open = false;
    for line in cairn_lang_core::lines::split(text) {
        let code = comment_start(line).map_or(line, |i| &line[..i]);
        // Core's lexer ends a table at a line no row or `}` can open.
        let continues =
            code.trim_start().starts_with(['0', '1', '-', ';', '}']) || code.trim().is_empty();
        if !(open && continues) {
            open = false;
            outside.push(line);
        }
        open = truth_table_open_after(code, open);
    }
    (outside, open)
}

/// Whether a truth table is open after `code`, a line without its comment, given whether one was
/// open before it.
fn truth_table_open_after(code: &str, mut open: bool) -> bool {
    let keyword = line_keyword(code);
    let opens = keyword == "assert" && line_keyword(&code.trim_start()[keyword.len()..]) == "truth";
    let mut in_string = false;
    for c in code.chars() {
        match c {
            '"' => in_string = !in_string,
            '{' if opens && !in_string => open = true,
            '}' if !in_string => open = false,
            _ => {}
        }
    }
    open
}

/// Whether a guard may open on a line indented `indent` after `lines`: in a `struct`, `def` or
/// `site` body, and not directly under another guard (`spec/versioning-editions` "An `@edition`
/// guard holds the escape hatch").
fn guard_may_open(lines: &[&str], indent: usize) -> bool {
    matches!(
        enclosing_item_keyword(lines),
        Some("struct" | "def" | "site")
    ) && !parent_line(lines, indent).is_some_and(|(_, line)| opens_a_guard(line))
}

/// Whether `line`, trimmed, is an `@edition` guard's own.
fn opens_a_guard(line: &str) -> bool {
    line.strip_prefix('@')
        .is_some_and(|rest| line_keyword(rest) == "edition")
}

/// The last non-blank, non-comment line of `lines` indented less than `indent`: its indent, and
/// the line trimmed.
fn parent_line<'a>(lines: &[&'a str], indent: usize) -> Option<(usize, &'a str)> {
    lines.iter().rev().find_map(|line| {
        let code = comment_start(line).map_or(*line, |i| &line[..i]);
        let trimmed = code.trim_start();
        let own = code.len() - trimmed.len();
        (!trimmed.is_empty() && own < indent).then_some((own, trimmed))
    })
}

/// First word of the last non-blank, non-comment indent-0 line in `lines`.
fn enclosing_item_keyword<'a>(lines: &[&'a str]) -> Option<&'a str> {
    lines
        .iter()
        .rev()
        .filter_map(|line| {
            let trimmed = line.trim_start();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                return None;
            }
            Some((line.len() - trimmed.len(), trimmed))
        })
        .find(|(line_indent, _)| *line_indent == 0)
        .map(|(_, trimmed)| line_keyword(trimmed))
}

/// Every `slot NAME -> TARGET` line, found without parsing: the cursor's own line rarely parses.
fn document_slot_names(source: &str) -> Vec<SlotDecl> {
    let mut decls = Vec::new();
    let mut current_theme: Option<String> = None;
    for raw_line in cairn_lang_core::lines::split(source) {
        let line = comment_start(raw_line).map_or(raw_line, |i| &raw_line[..i]);
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let indent = line.len() - trimmed.len();
        if indent == 0 {
            current_theme = trimmed.strip_prefix("theme").and_then(|rest| {
                let name = rest
                    .trim_start()
                    .chars()
                    .take_while(|c| is_token_char(*c))
                    .collect::<String>();
                (rest.starts_with(char::is_whitespace) && !name.is_empty()).then_some(name)
            });
            continue;
        }
        let Some(rest) = trimmed.strip_prefix("slot") else {
            continue;
        };
        if !rest.starts_with(char::is_whitespace) {
            continue;
        }
        let rest = rest.trim_start();
        let name: String = rest.chars().take_while(|c| is_token_char(*c)).collect();
        if name.is_empty() {
            continue;
        }
        let Some(target) = rest[name.len()..].trim_start().strip_prefix("->") else {
            continue;
        };
        let target = target.trim().to_owned();
        decls.push(SlotDecl {
            name,
            target,
            theme: current_theme.clone(),
        });
    }
    decls
}

/// Byte offset where the token ending `text` begins, or `text.len()`.
fn token_start_of(text: &str) -> usize {
    text.char_indices()
        .rev()
        .take_while(|(_, c)| is_token_char(*c))
        .last()
        .map_or(text.len(), |(i, _)| i)
}

/// One item replacing `replace` with `label`, at `order` in the answer; a client that sorts by
/// its own match score keeps that order only among items that score alike.
fn completion_item(
    index: &LineIndex,
    source: &str,
    replace: &Span,
    label: &str,
    kind: lsp_types::CompletionItemKind,
    detail: String,
    order: usize,
) -> lsp_types::CompletionItem {
    lsp_types::CompletionItem {
        label: label.to_owned(),
        kind: Some(kind),
        detail: Some(detail),
        // A client compares `sortText` as a string.
        sort_text: Some(format!("{order:06}")),
        text_edit: Some(lsp_types::CompletionTextEdit::Edit(lsp_types::TextEdit {
            range: index.range(source, replace),
            new_text: label.to_owned(),
        })),
        ..lsp_types::CompletionItem::default()
    }
}

/// Keyword candidates: `(label, detail)` pairs in their canonical order.
fn keyword_items<'a>(
    index: &LineIndex,
    source: &str,
    replace: &Span,
    candidates: impl Iterator<Item = (&'a str, &'a str)>,
) -> Vec<lsp_types::CompletionItem> {
    candidates
        .enumerate()
        .map(|(order, (label, detail))| {
            completion_item(
                index,
                source,
                replace,
                label,
                lsp_types::CompletionItemKind::KEYWORD,
                detail.to_owned(),
                order,
            )
        })
        .collect()
}

/// An item for each of `keys`, a selector row's binding keys, with the part each one binds.
fn binding_key_items(
    index: &LineIndex,
    source: &str,
    replace: &Span,
    keys: Vec<BindingKey>,
) -> Vec<lsp_types::CompletionItem> {
    keys.into_iter()
        .enumerate()
        .map(|(order, key)| {
            completion_item(
                index,
                source,
                replace,
                key.key(),
                lsp_types::CompletionItemKind::PROPERTY,
                format!("binds {}", key.part()),
                order,
            )
        })
        .collect()
}

/// The slot names every theme in the document declares, in declaration order.
fn slot_name_items(
    index: &LineIndex,
    source: &str,
    replace: &Span,
) -> Vec<lsp_types::CompletionItem> {
    let mut seen = HashSet::new();
    document_slot_names(source)
        .into_iter()
        .filter(|decl| seen.insert(decl.name.clone()))
        .enumerate()
        .map(|(order, decl)| {
            let detail = match &decl.theme {
                Some(theme) => format!("-> {} (theme {theme})", decl.target),
                None => format!("-> {}", decl.target),
            };
            completion_item(
                index,
                source,
                replace,
                &decl.name,
                lsp_types::CompletionItemKind::VARIABLE,
                detail,
                order,
            )
        })
        .collect()
}

/// A material token a completion may offer, with its detail.
struct MaterialCandidate {
    label: String,
    detail: String,
}

/// The built-in catalogs' abstract tokens, Java's first, each with what it resolves to in each
/// edition: the default id, then each `overrides` row's version and block.
fn abstract_tokens() -> &'static [MaterialCandidate] {
    static TOKENS: OnceLock<Vec<MaterialCandidate>> = OnceLock::new();
    TOKENS.get_or_init(|| {
        let catalogs =
            [Edition::Java, Edition::Bedrock].map(|edition| (edition, builtin_pack(edition)));
        let mut seen = HashSet::new();
        catalogs
            .iter()
            .flat_map(|(_, pack)| pack.materials().tokens())
            .filter(|token| seen.insert(*token))
            .map(|token| MaterialCandidate {
                label: token.to_owned(),
                detail: catalogs
                    .iter()
                    .filter_map(|(edition, pack)| resolution_in(*edition, pack.materials(), token))
                    .collect::<Vec<_>>()
                    .join("; "),
            })
            .collect()
    })
}

/// What `token` resolves to in `edition`'s `catalog`, as `java minecraft:stone_bricks`, followed
/// by `(version: id, ...)` for each `overrides` row, or `None` without the token.
fn resolution_in(edition: Edition, catalog: &MaterialsIndex, token: &str) -> Option<String> {
    let mut default = None;
    let mut overrides = Vec::new();
    for (_, version, id) in catalog.mappings().filter(|(mapped, ..)| *mapped == token) {
        match version {
            None => default = Some(id),
            Some(version) => overrides.push(format!("{version}: {id}")),
        }
    }
    let default = default?;
    let edition = edition.as_str();
    Some(if overrides.is_empty() {
        format!("{edition} {default}")
    } else {
        format!("{edition} {default} ({})", overrides.join(", "))
    })
}

/// Every canonical id a built-in pack's blocks table declares, Java's and Bedrock's, sorted, each
/// with the editions and versions that build it, under its own id or another.
fn canonical_ids() -> &'static [MaterialCandidate] {
    static IDS: OnceLock<Vec<MaterialCandidate>> = OnceLock::new();
    IDS.get_or_init(|| {
        let targets: Vec<(Edition, Vec<(&str, PackView<'_>)>)> = [Edition::Java, Edition::Bedrock]
            .into_iter()
            .map(|edition| {
                let pack = builtin_pack(edition);
                let views = pack
                    .blocks()
                    .versions()
                    .map(|version| (version, pack.view(Some(version))))
                    .collect();
                (edition, views)
            })
            .collect();
        let declared: BTreeSet<&str> = [Edition::Java, Edition::Bedrock]
            .into_iter()
            .flat_map(|edition| builtin_pack(edition).blocks().declared_ids())
            .collect();
        declared
            .into_iter()
            .map(|id| MaterialCandidate {
                // Built-in canonical tokens are written without `minecraft:`.
                label: id.strip_prefix("minecraft:").unwrap_or(id).to_owned(),
                detail: targets
                    .iter()
                    .filter_map(|(edition, views)| built_at(id, *edition, views))
                    .collect::<Vec<_>>()
                    .join("; "),
            })
            .collect()
    })
}

/// The versions of `views` that build the canonical block `id`, as `java 1.21.4, 26.3`, or `None`
/// when none does.
fn built_at(id: &str, edition: Edition, views: &[(&str, PackView<'_>)]) -> Option<String> {
    let token = BlockState::bare(id);
    let versions: Vec<&str> = views
        .iter()
        .filter(|(_, view)| view.written_id(&token).is_some())
        .map(|(version, _)| *version)
        .collect();
    (!versions.is_empty()).then(|| format!("{} {}", edition.as_str(), versions.join(", ")))
}

/// How `label` matches the token typed so far: `Some(0)` when it starts with it, `Some(1)` when
/// it does from just after some `_` or `.`, `Some(2)` when it holds its characters in order, and
/// `None` otherwise.
fn match_rank(label: &str, typed: &str) -> Option<u8> {
    if label.starts_with(typed) {
        return Some(0);
    }
    if label
        .match_indices(['_', '.'])
        .any(|(at, _)| label[at + 1..].starts_with(typed))
    {
        return Some(1);
    }
    // VS Code's fuzzy matcher accepts only these, so no label it would show is left out.
    let mut rest = label.chars();
    typed
        .chars()
        .all(|wanted| rest.any(|c| c == wanted))
        .then_some(2)
}

/// The candidates matching `typed`, every one of a tier before the next tier's and, within one,
/// in [`match_rank`]'s order, cut at [`MATERIAL_ITEM_LIMIT`]; and whether the cut dropped any.
fn rank_and_cut<'c>(
    tiers: &[&'c [MaterialCandidate]],
    typed: &str,
) -> (Vec<&'c MaterialCandidate>, bool) {
    let mut ranked: Vec<(usize, u8, &MaterialCandidate)> = tiers
        .iter()
        .enumerate()
        .flat_map(|(tier, candidates)| candidates.iter().map(move |candidate| (tier, candidate)))
        .filter_map(|(tier, candidate)| {
            match_rank(&candidate.label, typed).map(|rank| (tier, rank, candidate))
        })
        .collect();
    // Stable, so each group keeps the vocabulary's order.
    ranked.sort_by_key(|(tier, rank, _)| (*tier, *rank));
    let is_incomplete = ranked.len() > MATERIAL_ITEM_LIMIT;
    ranked.truncate(MATERIAL_ITEM_LIMIT);
    let kept = ranked
        .into_iter()
        .map(|(_, _, candidate)| candidate)
        .collect();
    (kept, is_incomplete)
}

/// The answer for what is typed between `replace`'s start and `cursor`: abstract tokens before
/// canonical ids and, within each, in [`match_rank`]'s order, cut at [`MATERIAL_ITEM_LIMIT`] and
/// marked incomplete when it is.
fn material_items(
    index: &LineIndex,
    source: &str,
    replace: &Span,
    cursor: usize,
) -> lsp_types::CompletionList {
    let typed = source[replace.start..cursor].to_ascii_lowercase();
    let (kept, is_incomplete) = rank_and_cut(&[abstract_tokens(), canonical_ids()], &typed);
    let items = kept
        .into_iter()
        .enumerate()
        .map(|(order, candidate)| {
            completion_item(
                index,
                source,
                replace,
                &candidate.label,
                lsp_types::CompletionItemKind::VALUE,
                candidate.detail.clone(),
                order,
            )
        })
        .collect();
    lsp_types::CompletionList {
        is_incomplete,
        items,
    }
}

#[cfg(test)]
mod tests;
