//! Abstract syntax tree for the Cairn surface language, keeping each construct as written.
//!
//! Every span field is `#[serde(skip)]`, and a new one must be too.

use std::num::NonZeroU32;

use serde::Serialize;

use crate::address::{AddressSegment, MemberAddress};
use crate::edition::Edition;
use crate::error::Span;
use crate::ids::shown_text;
use crate::logic_library::{LogicPrimitive, StageCount};

/// A language version string captured verbatim from `@cairn`, its shape unchecked.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
#[non_exhaustive]
pub struct RawVersion(pub String);

impl RawVersion {
    /// Wrap a raw source string as a [`RawVersion`].
    pub fn new(version: impl Into<String>) -> Self {
        Self(version.into())
    }

    /// Borrow the underlying raw string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A Minecraft requirement expression captured verbatim from `@requires`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
#[non_exhaustive]
pub struct RawRequirement(pub String);

impl RawRequirement {
    /// Wrap a raw source string as a [`RawRequirement`].
    pub fn new(requirement: impl Into<String>) -> Self {
        Self(requirement.into())
    }

    /// Borrow the underlying raw string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One `requires version>=X` line inside a `def` or `theme` body, kept verbatim like
/// [`Header::Requires`] so `E_INVALID_REQUIRES` can say which part is wrong.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct MemberRequires {
    /// Requirement expression captured verbatim, without the `requires` keyword; never empty.
    pub requirement: RawRequirement,
    /// Byte range of the whole `requires ...` line.
    #[serde(skip)]
    pub span: Span,
}

impl MemberRequires {
    /// Wrap a raw requirement expression and the line it was written on.
    #[must_use]
    pub fn new(requirement: RawRequirement, span: Span) -> Self {
        Self { requirement, span }
    }
}

/// A whole `.crn` source file: leading directives, then top-level items and `edit` lines.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Module {
    /// Leading `@cairn` / `@requires` / `@intended_targets` directives.
    pub headers: Vec<Header>,
    /// Top-level items in source order.
    pub items: Vec<Item>,
    /// Top-level `edit` lines in source order, wherever they stand among the items.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<Edit>,
}

/// A top-level `edit TARGET set key=value …` line (`spec/components-editing-sites` "Editing
/// model").
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Edit {
    /// The members it selects.
    pub target: EditTarget,
    /// The `key=value` pairs after `set`, in source order; never empty.
    pub set: Vec<Arg>,
    /// Byte range of the whole line.
    #[serde(skip)]
    pub span: Span,
}

/// What an [`Edit`] selects: by a selector, or by an address.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind")]
#[non_exhaustive]
pub enum EditTarget {
    /// `KEYWORD[attr=value]…`, the members of the keyword whose lines every attribute matches.
    Selector {
        /// The member keyword.
        keyword: String,
        /// Every bracket's attributes, the brackets' in turn.
        attrs: Vec<Arg>,
        /// Byte range of the keyword alone.
        #[serde(skip)]
        keyword_span: Span,
        /// Byte range of the whole selector.
        #[serde(skip)]
        span: Span,
    },
    /// `ROLE@SIDE[N]`, steps joined by `.`, the member the address names in each body.
    Address {
        /// The address as written.
        address: MemberAddress,
        /// Byte range of each step's keyword, outermost first.
        #[serde(skip)]
        keyword_spans: Vec<Span>,
        /// Byte range of the whole address.
        #[serde(skip)]
        span: Span,
    },
}

impl EditTarget {
    /// The keyword of the members it selects: the selector's, or the address's last step's.
    #[must_use]
    pub fn keyword(&self) -> &str {
        match self {
            Self::Selector { keyword, .. } => keyword,
            Self::Address { address, .. } => {
                address.segments().last().map_or("", AddressSegment::role)
            }
        }
    }

    /// Each keyword the target names, with its byte range: the selector's, or each address
    /// step's, outermost first.
    #[must_use]
    pub fn keywords(&self) -> Vec<(&str, &Span)> {
        match self {
            Self::Selector {
                keyword,
                keyword_span,
                ..
            } => vec![(keyword.as_str(), keyword_span)],
            Self::Address {
                address,
                keyword_spans,
                ..
            } => address
                .segments()
                .iter()
                .map(AddressSegment::role)
                .zip(keyword_spans)
                .collect(),
        }
    }

    /// Byte range of the whole target.
    #[must_use]
    pub fn span(&self) -> &Span {
        match self {
            Self::Selector { span, .. } | Self::Address { span, .. } => span,
        }
    }
}

/// A leading directive line introduced by `@`, its value captured verbatim.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind")]
#[non_exhaustive]
pub enum Header {
    /// `@cairn 2026.7` — Cairn language version this file was written against.
    Cairn {
        /// `CalVer` string captured verbatim from the source.
        version: RawVersion,
        /// Byte range of the whole directive in the original source.
        #[serde(skip)]
        span: Span,
    },
    /// `@requires version>=1.20` — Minecraft version capability floor.
    Requires {
        /// Requirement expression captured verbatim from the source.
        requirement: RawRequirement,
        /// Byte range of the whole directive in the original source.
        #[serde(skip)]
        span: Span,
    },
    /// `@intended_targets ["1.20.4","1.21.4"]` — author hints about Minecraft target version.
    IntendedTargets {
        /// One element per target string in the original list literal.
        targets: Vec<String>,
        /// Byte range of the whole directive in the original source.
        #[serde(skip)]
        span: Span,
    },
}

impl Header {
    /// Byte range covered by this header in the original source.
    #[must_use]
    pub fn span(&self) -> &Span {
        match self {
            Self::Cairn { span, .. }
            | Self::Requires { span, .. }
            | Self::IntendedTargets { span, .. } => span,
        }
    }
}

/// A top-level construct in a `.crn` file.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind")]
#[non_exhaustive]
pub enum Item {
    /// `theme NAME[:]` block — slot/selector bindings.
    #[non_exhaustive]
    Theme {
        /// Theme name following the `theme` keyword.
        name: String,
        /// Byte range of the name token alone.
        #[serde(skip)]
        name_span: Span,
        /// Bare values after the name, in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        positional: Vec<Value>,
        /// `requires version>=X` lines the body declares, in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        requires: Vec<MemberRequires>,
        /// Body rules in source order.
        body: Vec<ThemeRule>,
        /// Byte range of the whole block, indented body included.
        #[serde(skip)]
        span: Span,
    },
    /// `def NAME[ ARGS][:]` block — reusable component.
    #[non_exhaustive]
    Def {
        /// Definition name following the `def` keyword.
        name: String,
        /// Byte range of the name token alone.
        #[serde(skip)]
        name_span: Span,
        /// Inline `key=value` arguments on the definition header.
        args: Vec<Arg>,
        /// Bare values on the definition header, in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        positional: Vec<Value>,
        /// `requires version>=X` lines the body declares, in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        requires: Vec<MemberRequires>,
        /// Indented body statements in source order.
        body: Vec<Statement>,
        /// Byte range of the whole block, indented body included.
        #[serde(skip)]
        span: Span,
    },
    /// `site NAME[:]` block — multi-building placement.
    #[non_exhaustive]
    Site {
        /// Site name following the `site` keyword.
        name: String,
        /// Byte range of the name token alone.
        #[serde(skip)]
        name_span: Span,
        /// Bare values after the name, in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        positional: Vec<Value>,
        /// Indented body statements in source order.
        body: Vec<Statement>,
        /// Byte range of the whole block, indented body included.
        #[serde(skip)]
        span: Span,
    },
    /// `struct NAME[ ARGS]` block — single building / structural composition.
    #[non_exhaustive]
    Struct {
        /// Struct name following the `struct` keyword.
        name: String,
        /// Byte range of the name token alone.
        #[serde(skip)]
        name_span: Span,
        /// Inline `key=value` arguments on the struct header.
        args: Vec<Arg>,
        /// Bare values on the struct header, in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        positional: Vec<Value>,
        /// Indented body statements in source order.
        body: Vec<Statement>,
        /// Byte range of the whole block, indented body included.
        #[serde(skip)]
        span: Span,
    },
}

/// Which top-level construct an [`Item`] is, and so the namespace its name is declared in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemKind {
    /// `theme NAME` block.
    Theme,
    /// `def NAME` block.
    Def,
    /// `site NAME` block.
    Site,
    /// `struct NAME` block.
    Struct,
}

impl ItemKind {
    /// Every kind, in the order `keyword` lists them.
    pub const ALL: [Self; 4] = [Self::Theme, Self::Def, Self::Site, Self::Struct];

    /// Keyword introducing this kind, also the scope-key prefix of every kind but `theme`.
    #[must_use]
    pub fn keyword(self) -> &'static str {
        match self {
            Self::Theme => "theme",
            Self::Def => "def",
            Self::Site => "site",
            Self::Struct => "struct",
        }
    }
}

/// Where a line of an item's body stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyLevel {
    /// At the body's own level.
    Own,
    /// Under one of the body's members.
    UnderMember,
    /// Under an `@edition` guard, directly or under a line it holds.
    UnderGuard,
}

impl BodyLevel {
    /// Every level, outermost first.
    pub const ALL: [Self; 3] = [Self::Own, Self::UnderMember, Self::UnderGuard];
}

/// A word other than a member keyword that opens a body line: `logic`, `assert`, or a part's
/// `requires`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NonMemberKeyword {
    /// `logic sig.NAME = …`, which drives a signal (`spec/redstone` "The logic layer is a
    /// dependency DAG").
    Logic,
    /// `assert …`, a property the circuit is checked against (`spec/redstone` "Verification").
    Assert,
    /// `requires version>=X`, a floor on the part that declares it (`spec/versioning-editions`
    /// "A part may declare its own floor").
    Requires,
}

impl NonMemberKeyword {
    /// Every such keyword, in the order `keyword` lists them.
    pub const ALL: [Self; 3] = [Self::Logic, Self::Assert, Self::Requires];

    /// The word the line opens with.
    #[must_use]
    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Logic => "logic",
            Self::Assert => "assert",
            Self::Requires => "requires",
        }
    }

    /// Whether the parser and the checks take the line in a body of `kind` at `level`.
    #[must_use]
    pub const fn stands_in(self, kind: ItemKind, level: BodyLevel) -> bool {
        match (self, level) {
            (Self::Logic | Self::Assert, BodyLevel::Own | BodyLevel::UnderMember) => {
                !matches!(kind, ItemKind::Theme)
            }
            (Self::Requires, BodyLevel::Own) => matches!(kind, ItemKind::Def | ItemKind::Theme),
            // `spec/versioning-editions` "An `@edition` guard holds the escape hatch".
            (Self::Requires, BodyLevel::UnderMember) | (_, BodyLevel::UnderGuard) => false,
        }
    }
}

/// The word after `assert` that names the kind of property it checks (`spec/redstone`
/// "Verification").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssertKind {
    /// `assert truth(…) { … }`, a truth table.
    Truth,
    /// `assert always(… -> eventually … within N)`, a bounded response.
    Always,
    /// `assert latency(… -> …) <= N`, a bound on the ticks a change takes.
    Latency,
}

impl AssertKind {
    /// Every kind, in the order `keyword` lists them.
    pub const ALL: [Self; 3] = [Self::Truth, Self::Always, Self::Latency];

    /// The word after `assert`.
    #[must_use]
    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Truth => "truth",
            Self::Always => "always",
            Self::Latency => "latency",
        }
    }
}

impl Item {
    /// Byte range covered by this item in the original source.
    #[must_use]
    pub fn span(&self) -> &Span {
        match self {
            Self::Theme { span, .. }
            | Self::Def { span, .. }
            | Self::Site { span, .. }
            | Self::Struct { span, .. } => span,
        }
    }

    /// Which top-level construct this is.
    #[must_use]
    pub fn kind(&self) -> ItemKind {
        match self {
            Self::Theme { .. } => ItemKind::Theme,
            Self::Def { .. } => ItemKind::Def,
            Self::Site { .. } => ItemKind::Site,
            Self::Struct { .. } => ItemKind::Struct,
        }
    }

    /// Name this item declares.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::Theme { name, .. }
            | Self::Def { name, .. }
            | Self::Site { name, .. }
            | Self::Struct { name, .. } => name,
        }
    }

    /// Byte range of the name token alone.
    #[must_use]
    pub fn name_span(&self) -> &Span {
        match self {
            Self::Theme { name_span, .. }
            | Self::Def { name_span, .. }
            | Self::Site { name_span, .. }
            | Self::Struct { name_span, .. } => name_span,
        }
    }

    /// The `requires version>=X` lines this item declares; always empty for `site` and `struct`.
    #[must_use]
    pub fn requires(&self) -> &[MemberRequires] {
        match self {
            Self::Theme { requires, .. } | Self::Def { requires, .. } => requires,
            Self::Site { .. } | Self::Struct { .. } => &[],
        }
    }
}

/// A line inside a `theme` block: either a slot binding or a selector binding.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind")]
#[non_exhaustive]
pub enum ThemeRule {
    /// `slot NAME -> VALUE` mapping.
    #[non_exhaustive]
    Slot {
        /// Slot name on the LHS.
        slot: String,
        /// Token or value bound to the slot.
        value: Value,
        /// `key=value` arguments of a member form (`-> text_display scale=2.0`), in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        arguments: Vec<Arg>,
        /// Bare values after the bound one, in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        positional: Vec<Value>,
        /// Byte range of the entire `slot NAME -> VALUE` line.
        #[serde(skip)]
        span: Span,
    },
    /// `KEYWORD[ATTRS] -> KEY=VALUE [KEY=VALUE...]` selector binding.
    #[non_exhaustive]
    Selector {
        /// Member keyword on the LHS (`window`, `door`, ...).
        keyword: String,
        /// Selector attributes inside the brackets.
        attrs: Vec<Arg>,
        /// `key=value` bindings on the RHS of the arrow.
        bindings: Vec<Arg>,
        /// Bare values among the bindings, in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        positional: Vec<Value>,
        /// Byte range of the entire selector rule line.
        #[serde(skip)]
        span: Span,
    },
}

impl ThemeRule {
    /// Byte range covered by this rule in the original source.
    #[must_use]
    pub fn span(&self) -> &Span {
        match self {
            Self::Slot { span, .. } | Self::Selector { span, .. } => span,
        }
    }
}

/// One line of a struct / site / def body.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind")]
#[non_exhaustive]
pub enum Statement {
    /// Standard command line with optional selector, positional values,
    /// `key=value` arguments, an optional `-> binding`, and indented children.
    Generic {
        /// Leading command keyword (`floor`, `walls`, `door`, ...).
        keyword: String,
        /// The attributes of the brackets after the keyword, which read as one selector.
        #[serde(skip_serializing_if = "Option::is_none")]
        selector: Option<Vec<Arg>>,
        /// Bare values on the line in source order, wherever they sit (`size=2 x2`).
        #[serde(skip_serializing_if = "Vec::is_empty")]
        positional: Vec<Value>,
        /// `key=value` arguments in source order.
        args: Vec<Arg>,
        /// Optional `-> VALUE` binding at the end of the line, e.g. `-> sig.step`.
        #[serde(skip_serializing_if = "Option::is_none")]
        binding: Option<Value>,
        /// Child statements indented under this one.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        children: Vec<Statement>,
        /// Byte range of the keyword line itself, without its children.
        #[serde(skip)]
        span: Span,
    },
    /// `logic LHS = EXPR` line — binds a boolean signal.
    Logic {
        /// LHS reference being defined.
        lhs: DottedRef,
        /// RHS boolean expression.
        rhs: Expr,
        /// Byte range of the whole `logic ...` line.
        #[serde(skip)]
        span: Span,
    },
    /// `logic LHS EXPR` line, its `=` dropped — binds nothing (`spec/syntax` "Lexical").
    UnboundLogic {
        /// LHS reference, which the line leaves unbound.
        lhs: DottedRef,
        /// Boolean expression read after the name.
        rhs: Expr,
        /// Byte range of the whole `logic ...` line.
        #[serde(skip)]
        span: Span,
    },
    /// `assert truth(INPUTS -> OUTPUT) { ROWS }` — a truth table over input signals.
    #[non_exhaustive]
    AssertTruth {
        /// Input signal references inside `truth(...)`.
        inputs: Vec<DottedRef>,
        /// Output signal reference after `->`.
        output: DottedRef,
        /// One `bits -> result` per row.
        rows: Vec<TruthRow>,
        /// Bare values after the closing `}`, in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        positional: Vec<Value>,
        /// Byte range of the whole `assert truth(...) { ... }` form.
        #[serde(skip)]
        span: Span,
    },
    /// `assert always(ANTECEDENT -> eventually CONSEQUENT within N)` — bounded liveness.
    #[non_exhaustive]
    AssertAlways {
        /// Antecedent reference on the LHS of `->`.
        antecedent: DottedRef,
        /// Consequent reference after `eventually`.
        consequent: DottedRef,
        /// `within N` bound in ticks.
        within: u32,
        /// Bare values after the closing `)`, in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        positional: Vec<Value>,
        /// Byte range of the whole `assert always(...)` form.
        #[serde(skip)]
        span: Span,
    },
    /// `assert latency(FROM -> TO) <= N` — an upper bound on the ticks from one signal to another.
    #[non_exhaustive]
    AssertLatency {
        /// Signal reference the path starts at, before `->`.
        from: DottedRef,
        /// Signal reference the path ends at, after `->`.
        to: DottedRef,
        /// `<= N` bound in ticks.
        bound: u32,
        /// Bare values after the bound, in source order.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        positional: Vec<Value>,
        /// Byte range of the whole `assert latency(...) <= N` form.
        #[serde(skip)]
        span: Span,
    },
    /// `@edition java` or `@edition bedrock`, holding the lines indented under it
    /// (`spec/versioning-editions` "An `@edition` guard holds the escape hatch").
    EditionGuard {
        /// The edition whose build keeps the guarded lines.
        edition: Edition,
        /// Statements indented under the guard.
        children: Vec<Statement>,
        /// Byte range of the `@edition` line itself, without its children.
        #[serde(skip)]
        span: Span,
    },
}

impl Statement {
    /// Byte range of this statement; for `Generic` and `EditionGuard`, the first line alone.
    #[must_use]
    pub fn span(&self) -> &Span {
        match self {
            Self::Generic { span, .. }
            | Self::Logic { span, .. }
            | Self::UnboundLogic { span, .. }
            | Self::AssertTruth { span, .. }
            | Self::AssertAlways { span, .. }
            | Self::AssertLatency { span, .. }
            | Self::EditionGuard { span, .. } => span,
        }
    }
}

/// A `key=value` pair as it appears in an argument list.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Arg {
    /// Argument name on the LHS of `=`.
    pub key: String,
    /// Value on the RHS of `=`.
    pub value: Value,
    /// Byte range of the whole `key=value` pair.
    #[serde(skip)]
    pub span: Span,
}

/// Discriminant of a [`Value`], in its surface form.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", content = "value")]
#[non_exhaustive]
pub enum ValueKind {
    /// Bare identifier (`outer`, `center`, `gable`, ...).
    Ident(String),
    /// Boolean literal.
    Bool(bool),
    /// Integer literal (`4`, `0`, ...).
    Int(i64),
    /// Decimal literal as written (`1.5`): the key that reads one picks a float or a double.
    Decimal(String),
    /// Size literal `WxH` (`9x7`), in blocks.
    Size {
        /// Width in blocks.
        w: NonZeroU32,
        /// Height in blocks.
        h: NonZeroU32,
    },
    /// Coordinate triple `x,y,z` (`4,3,2`): a cell of the scope, from its footprint's low corner.
    Coord {
        /// Along the `size=` footprint's `W`.
        x: u64,
        /// Up from the base plane, or from the level's under `level y=N`.
        y: u64,
        /// Along the `size=` footprint's `H`.
        z: u64,
    },
    /// Canonical or abstract token without its `@`: `@oak_planks` is `Token("oak_planks")`.
    Token(String),
    /// Block id as Minecraft spells it, with its state literal if any: `minecraft:light[level=15]`.
    BlockId(String),
    /// SNBT compound as written, braces included, which a `{` after any key's `=` opens.
    Nbt(String),
    /// Dotted reference (`home1.entry`, `sig.step`, `inside.front`).
    DotRef(DottedRef),
    /// Double-quoted string literal.
    Str(String),
    /// List literal of values.
    List(Vec<Value>),
}

/// A value after `key=`, inside a list, or as a positional argument, with its byte range.
#[derive(Debug, Clone, Serialize)]
#[serde(transparent)]
pub struct Value {
    /// What kind of value this is.
    pub kind: ValueKind,
    /// Byte range covered by this value in the original source. Not part of equality.
    #[serde(skip)]
    pub span: Span,
}

/// Equality ignores `span` at every depth; a derived `Hash` would not, so there is none.
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
    }
}

impl Value {
    /// Build a [`Value`] from a kind and span.
    #[must_use]
    pub fn new(kind: ValueKind, span: Span) -> Self {
        Self { kind, span }
    }

    /// Byte range covered by this value in the original source.
    #[must_use]
    pub fn span(&self) -> &Span {
        &self.span
    }

    /// The inner string when this value is a label: an identifier or a string literal.
    #[must_use]
    pub fn as_label_str(&self) -> Option<&str> {
        match &self.kind {
            ValueKind::Ident(s) | ValueKind::Str(s) => Some(s),
            _ => None,
        }
    }

    /// Source text that parses back to this value (strings have no escapes), or `None` for a list.
    fn surface_form(&self) -> Option<String> {
        match &self.kind {
            ValueKind::List(_) => None,
            ValueKind::Decimal(text) => Some(text.clone()),
            _ => Some(self.spelling()),
        }
    }

    /// Whether `self` and `other` are one value: a number by the number it writes, so `2`,
    /// `2.0` and `2.00` are one, and a list item by item.
    pub(crate) fn same_value(&self, other: &Self) -> bool {
        match (&self.kind, &other.kind) {
            (ValueKind::List(left), ValueKind::List(right)) => {
                left.len() == right.len()
                    && left
                        .iter()
                        .zip(right)
                        .all(|(left, right)| left.same_value(right))
            }
            (
                ValueKind::Int(_) | ValueKind::Decimal(_),
                ValueKind::Int(_) | ValueKind::Decimal(_),
            ) => self.spelling() == other.spelling(),
            (left, right) => left == right,
        }
    }

    /// The one spelling of this value that `spec/syntax` "IDs, classes, addresses" compares by:
    /// source text that means it, a list's items joined by `, ` between `[` and `]`.
    pub(crate) fn spelling(&self) -> String {
        match &self.kind {
            ValueKind::Ident(s) | ValueKind::BlockId(s) => s.clone(),
            ValueKind::Str(s) => format!("\"{s}\""),
            ValueKind::Bool(b) => b.to_string(),
            ValueKind::Int(i) => i.to_string(),
            ValueKind::Decimal(text) => decimal_spelling(text),
            ValueKind::Nbt(text) => text.clone(),
            ValueKind::Size { w, h } => format!("{w}x{h}"),
            ValueKind::Coord { x, y, z } => format!("{x},{y},{z}"),
            ValueKind::Token(t) => format!("@{t}"),
            ValueKind::DotRef(d) => d.to_string(),
            ValueKind::List(items) => {
                let items: Vec<String> = items.iter().map(Self::spelling).collect();
                format!("[{}]", items.join(", "))
            }
        }
    }

    /// Kind and surface form as a noun phrase, `` identifier `a` `` or `a list`, each character of
    /// it that would not read as itself escaped.
    #[must_use]
    pub fn describe(&self) -> String {
        match self.surface_form() {
            Some(text) => format!("{} `{}`", self.kind_name(), shown_text(&text)),
            None => format!("a {}", self.kind_name()),
        }
    }

    /// One-word name of the kind, for diagnostic messages.
    #[must_use]
    pub fn kind_name(&self) -> &'static str {
        match &self.kind {
            ValueKind::Ident(..) => "identifier",
            ValueKind::Bool(..) => "boolean",
            ValueKind::Int(..) => "integer",
            ValueKind::Decimal(..) => "decimal",
            ValueKind::Size { .. } => "size",
            ValueKind::Coord { .. } => "coordinate",
            ValueKind::Token(..) => "token",
            ValueKind::BlockId(..) => "block id",
            ValueKind::Nbt(..) => "NBT compound",
            ValueKind::DotRef(..) => "reference",
            ValueKind::Str(..) => "string",
            ValueKind::List(..) => "list",
        }
    }
}

/// A decimal as `spec/syntax` "IDs, classes, addresses" spells it: no zero leads its whole part or
/// ends its fraction, and no `.` stands with nothing after it, so `02.50` is `2.5` and `2.0` is `2`.
fn decimal_spelling(text: &str) -> String {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let whole = whole.trim_start_matches('0');
    let whole = if whole.is_empty() { "0" } else { whole };
    match fraction.trim_end_matches('0') {
        "" => whole.to_owned(),
        fraction => format!("{whole}.{fraction}"),
    }
}

/// One row of an `assert truth(...)` table.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct TruthRow {
    /// Input pattern, one `0`, `1` or `-` (don't-care) per input signal, leading zeros kept.
    pub inputs: String,
    /// Output bit, or `None` for `-`: the row counts as covered but asserts nothing.
    pub output: Option<bool>,
    /// Byte range of `PATTERN -> BIT`, without the separator after it.
    #[serde(skip)]
    pub span: Span,
}

/// A boolean expression used inside `logic` lines.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", content = "value")]
#[non_exhaustive]
pub enum Expr {
    /// Signal reference.
    Ref(DottedRef),
    /// A prefix primitive of the built-in logic library and its operand: `not a`.
    Prefix {
        /// The primitive applied.
        primitive: LogicPrimitive,
        /// Its operand.
        operand: Box<Expr>,
    },
    /// An infix primitive of the built-in logic library between its operands: `a and b`.
    Infix {
        /// The primitive applied.
        primitive: LogicPrimitive,
        /// The operand before it.
        lhs: Box<Expr>,
        /// The operand after it.
        rhs: Box<Expr>,
    },
    /// A called primitive of the built-in logic library and its named operands:
    /// `mux(sel=s, a=x, b=y)`.
    Call {
        /// The primitive applied.
        primitive: LogicPrimitive,
        /// Every operand the primitive names, in the order its notation lists them.
        operands: Vec<NamedOperand>,
    },
    /// An applied primitive of the built-in logic library, its operand and, for one that counts
    /// stages, its stage count: `edge_rising(x)`, `pulse(x, 4)`.
    Apply {
        /// The primitive applied.
        primitive: LogicPrimitive,
        /// Its operand.
        operand: Box<Expr>,
        /// The stage count after the operand, `None` for a primitive that counts none.
        #[serde(skip_serializing_if = "Option::is_none")]
        stages: Option<StageCount>,
    },
}

/// One named operand of an [`Expr::Call`].
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NamedOperand {
    /// The operand's name, as the primitive's notation spells it.
    pub name: &'static str,
    /// The expression it takes.
    pub value: Expr,
}

/// Head segment marking a [`DottedRef`] as a redstone signal name.
pub const SIGNAL_HEAD: &str = "sig";

/// A non-empty dotted name path such as `home1.entry`, `sig.step`, or a bare `outer`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct DottedRef {
    segments: Vec<String>,
}

impl DottedRef {
    /// Build a [`DottedRef`] from a `head` segment and a possibly empty `tail`.
    #[must_use]
    pub fn new(head: String, tail: Vec<String>) -> Self {
        let mut segments = Vec::with_capacity(tail.len() + 1);
        segments.push(head);
        segments.extend(tail);
        Self { segments }
    }

    /// Build a [`DottedRef`] from a segment vector, or `None` when it is empty.
    #[must_use]
    pub fn try_from_segments(segments: Vec<String>) -> Option<Self> {
        if segments.is_empty() {
            None
        } else {
            Some(Self { segments })
        }
    }

    /// Borrow the full segment list in source order.
    #[must_use]
    pub fn segments(&self) -> &[String] {
        &self.segments
    }

    /// First segment — always present.
    #[must_use]
    pub fn head(&self) -> &str {
        &self.segments[0]
    }

    /// All segments after the head; may be empty for a single-segment path.
    #[must_use]
    pub fn tail(&self) -> &[String] {
        &self.segments[1..]
    }

    /// Number of segments, never zero.
    ///
    /// # Panics
    /// Never: every constructor keeps the path non-empty.
    #[must_use]
    pub fn len(&self) -> std::num::NonZeroUsize {
        std::num::NonZeroUsize::new(self.segments.len()).expect("DottedRef is non-empty")
    }

    /// Iterate over the segments in source order.
    pub fn iter(&self) -> std::slice::Iter<'_, String> {
        self.segments.iter()
    }
}

impl std::fmt::Display for DottedRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        for segment in &self.segments {
            if !first {
                f.write_str(".")?;
            }
            f.write_str(segment)?;
            first = false;
        }
        Ok(())
    }
}

impl<'a> IntoIterator for &'a DottedRef {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.segments.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A value of `kind` spanning one byte at `offset`.
    fn at(offset: usize, kind: ValueKind) -> Value {
        Value::new(kind, offset..offset + 1)
    }

    #[test]
    fn a_value_is_equal_to_the_same_value_written_somewhere_else() {
        let ident = |s: &str| ValueKind::Ident(s.to_owned());
        let flat =
            |offset| ValueKind::List(vec![at(offset, ident("a")), at(offset + 2, ident("b"))]);
        let nested = |offset| ValueKind::List(vec![at(offset, flat(offset + 1))]);

        assert_eq!(at(0, ident("a")), at(90, ident("a")), "scalar");
        assert_eq!(at(0, flat(0)), at(90, flat(90)), "list");
        assert_eq!(at(0, nested(0)), at(90, nested(90)), "list of lists");

        assert_ne!(at(0, ident("a")), at(0, ident("b")), "different idents");
        assert_ne!(
            at(0, ValueKind::List(vec![at(0, ident("a"))])),
            at(0, ValueKind::List(vec![at(0, ident("b"))])),
            "different list contents",
        );
        assert_ne!(
            at(0, nested(0)),
            at(
                0,
                ValueKind::List(vec![at(
                    1,
                    ValueKind::List(vec![at(1, ident("a")), at(3, ident("z"))])
                )])
            ),
            "different contents one level down",
        );
    }
}
