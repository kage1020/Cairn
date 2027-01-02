//! Named member of an Intent IR, the rich member of `spec/architecture`
//! "The Intent IR is rich and carries invariants".

use std::ops::Deref;

use indexmap::IndexMap;
use serde::Serialize;

use crate::ast::{Arg, Value, ValueKind};
use crate::edition::Edition;
use crate::error::Span;

use super::{AssertIr, LogicBinding, MemberAddress, MemberRole};

/// One named member produced by lowering a body statement.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct Member {
    /// Explicit `id=` value, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Explicit `class=` grouping, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<String>,
    /// Where it stands in its `struct` or `def` body; `None` on a `site` row, on an actuator patch
    /// and on a member nested under one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<MemberAddress>,
    /// What kind of member this is; unknown keywords are [`MemberRole::Other`].
    pub role: MemberRole,
    /// Explicit `mat_slot=` slot name, if any; [`Self::read_slot`] says whether it is read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mat_slot: Option<Label>,
    /// `[attr=value]` selector immediately after the keyword, verbatim.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<IndexMap<String, ValueWithSpan>>,
    /// Bare values on the line in source order, wherever they sit.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub positional: Vec<Value>,
    /// `-> VALUE` tail at the end of the line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binding: Option<Value>,
    /// `key=value` attributes the fields above did not consume and that name no blockstate.
    pub arguments: Arguments,
    /// The blockstate keys the line writes, those [`MemberRole::state_arguments`] names.
    pub intent_state: IntentState,
    /// Nested body indented under this member.
    #[serde(default, skip_serializing_if = "MemberBody::is_empty")]
    pub children: MemberBody,
    /// The edition of the `@edition` guard the member's line stands under, if any
    /// (`spec/versioning-editions` "An `@edition` guard holds the escape hatch").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition_guard: Option<Edition>,
    /// Byte range of the member's own line, children excluded.
    #[serde(skip)]
    pub span: Span,
}

impl Member {
    /// The slot name this member reads from a theme: its [`Self::mat_slot`], unless its role's
    /// [`MemberRole::unread_arguments`] lists `mat_slot`. Ask this, not the field.
    #[must_use]
    pub fn read_slot(&self) -> Option<&str> {
        self.mat_slot
            .as_ref()
            .filter(|_| self.role.unread_argument("mat_slot").is_none())
            .map(|slot| slot.name.as_str())
    }

    /// The def name this line's `use=` writes, or `None` when it writes none or no label.
    #[must_use]
    pub fn used_def(&self) -> Option<&str> {
        self.arguments
            .get("use")
            .and_then(|written| written.value.as_label_str())
    }

    /// The value the line writes for `key=`, blockstate or not; a hoisted key is not here.
    #[must_use]
    pub fn written(&self, key: &str) -> Option<&ValueWithSpan> {
        self.arguments
            .get(key)
            .or_else(|| self.intent_state.get(key))
    }

    /// Whether it is a `fill` that writes `fluid=`, which pours in the `fluids` phase instead of
    /// painting a material (`spec/compilation` "Phase evaluation").
    #[must_use]
    pub fn pours_fluid(&self) -> bool {
        matches!(self.role, MemberRole::Fill) && self.written("fluid").is_some()
    }

    /// Every `key=value` [`Self::written`] answers for, in source order.
    pub fn written_fields(&self) -> impl Iterator<Item = (&str, &ValueWithSpan)> {
        let mut fields: Vec<(&str, &ValueWithSpan)> = self
            .arguments
            .iter()
            .chain(self.intent_state.iter())
            .map(|(key, value)| (key.as_str(), value))
            .collect();
        fields.sort_by_key(|(_, value)| value.span.start);
        fields.into_iter()
    }

    /// Read `key=` as a non-negative `u32`, or `None`.
    #[must_use]
    pub fn nonneg_u32(&self, key: &str) -> Option<u32> {
        match &self.written(key)?.value.kind {
            ValueKind::Int(v) if *v >= 0 => u32::try_from(*v).ok(),
            _ => None,
        }
    }

    /// The base row a `level` gives its members: the `y` of its `at=x,y,z`, or its `y=` with no
    /// `at=` on the line; `None` when neither reads.
    #[must_use]
    pub fn level_row(&self) -> Option<u32> {
        match self.written("at").map(|at| &at.value.kind) {
            Some(ValueKind::Coord { y, .. }) => u32::try_from(*y).ok(),
            Some(_) => None,
            None => self.nonneg_u32("y"),
        }
    }

    /// The argument that places a `level`, as the line writes it: `at=3,4,0`, or with no `at=`
    /// `y=4`.
    #[must_use]
    pub fn level_placing(&self) -> String {
        let key = if self.written("at").is_some() {
            "at"
        } else {
            "y"
        };
        self.written(key).map_or_else(String::new, |written| {
            format!("{key}={}", written.value.spelling())
        })
    }

    /// Read `key=` as a bare identifier, or `None`.
    #[must_use]
    pub fn ident_value(&self, key: &str) -> Option<&str> {
        match &self.written(key)?.value.kind {
            ValueKind::Ident(name) => Some(name.as_str()),
            _ => None,
        }
    }
}

/// Which top-level body a member sits in, and so which roles the later passes have a reader for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyKind {
    /// A `struct` or `def` body — one building's geometry.
    Geometry,
    /// A `site` body — a flat list of `place` and `connect` rows.
    Site,
}

impl BodyKind {
    /// Surface keyword(s) naming this body, for prose.
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            Self::Geometry => "`struct` or `def`",
            Self::Site => "`site`",
        }
    }

    /// Keywords this body has a reader for, in [`super::known_keywords`] order.
    #[must_use]
    pub fn allowed_keywords(self) -> Vec<&'static str> {
        super::known_keywords()
            .iter()
            .copied()
            .filter(|kw| super::role_of(kw).is_read_in(self))
            .collect()
    }
}

impl MemberRole {
    /// Whether a member of this role is an opening, the only member a port names.
    #[must_use]
    pub(crate) const fn is_opening(&self) -> bool {
        match self {
            Self::Door | Self::Window => true,
            // No `_` arm, so a new `MemberRole` has to be classified here.
            Self::Floor
            | Self::Walls
            | Self::Fill
            | Self::Roof
            | Self::Stair
            | Self::Beam
            | Self::Column
            | Self::Arch
            | Self::Staircase
            | Self::Ladder
            | Self::Level
            | Self::PressurePlate
            | Self::Lever
            | Self::Button
            | Self::Daylight
            | Self::Observer
            | Self::Lamp
            | Self::Piston
            | Self::Dispenser
            | Self::Chest
            | Self::Trapdoor
            | Self::NoteBlock
            | Self::Sign
            | Self::Bed
            | Self::Painting
            | Self::ItemFrame
            | Self::ArmorStand
            | Self::Villager
            | Self::Trade
            | Self::TextDisplay
            | Self::BlockDisplay
            | Self::ItemDisplay
            | Self::Hologram
            | Self::Spawn
            | Self::Repeater
            | Self::Comparator
            | Self::RedstoneTorch
            | Self::RedstoneDust
            | Self::Circuit
            | Self::RawBlock
            | Self::RawFill
            | Self::RawRepeat
            | Self::Place
            | Self::Connect
            | Self::Other(_) => false,
        }
    }

    /// Whether a body of this kind has anything that reads this role; `false` for
    /// [`MemberRole::Other`], which `check::keyword_allowlist` reports instead.
    #[must_use]
    pub fn is_read_in(&self, body: BodyKind) -> bool {
        match (body, self) {
            (
                BodyKind::Geometry,
                Self::Floor
                | Self::Walls
                | Self::Fill
                | Self::Door
                | Self::Window
                | Self::Roof
                | Self::Stair
                | Self::Beam
                | Self::Column
                | Self::Arch
                | Self::Staircase
                | Self::Ladder
                | Self::Level
                | Self::PressurePlate
                | Self::Lever
                | Self::Button
                | Self::Daylight
                | Self::Observer
                | Self::Lamp
                | Self::Piston
                | Self::Dispenser
                | Self::Chest
                | Self::Trapdoor
                | Self::NoteBlock
                | Self::Sign
                | Self::Bed
                | Self::Painting
                | Self::ItemFrame
                | Self::ArmorStand
                | Self::Villager
                | Self::Trade
                | Self::TextDisplay
                | Self::BlockDisplay
                | Self::ItemDisplay
                | Self::Hologram
                | Self::Spawn
                | Self::Repeater
                | Self::Comparator
                | Self::RedstoneTorch
                | Self::RedstoneDust
                | Self::Circuit
                | Self::RawBlock
                | Self::RawFill
                | Self::RawRepeat
                | Self::Place,
            )
            | (BodyKind::Site, Self::Place | Self::Connect) => true,
            (BodyKind::Geometry, Self::Connect)
            | (
                BodyKind::Site,
                Self::Floor
                | Self::Walls
                | Self::Fill
                | Self::Door
                | Self::Window
                | Self::Roof
                | Self::Stair
                | Self::Beam
                | Self::Column
                | Self::Arch
                | Self::Staircase
                | Self::Ladder
                | Self::Level
                | Self::PressurePlate
                | Self::Lever
                | Self::Button
                | Self::Daylight
                | Self::Observer
                | Self::Lamp
                | Self::Piston
                | Self::Dispenser
                | Self::Chest
                | Self::Trapdoor
                | Self::NoteBlock
                | Self::Sign
                | Self::Bed
                | Self::Painting
                | Self::ItemFrame
                | Self::ArmorStand
                | Self::Villager
                | Self::Trade
                | Self::TextDisplay
                | Self::BlockDisplay
                | Self::ItemDisplay
                | Self::Hologram
                | Self::Spawn
                | Self::Repeater
                | Self::Comparator
                | Self::RedstoneTorch
                | Self::RedstoneDust
                | Self::Circuit
                | Self::RawBlock
                | Self::RawFill
                | Self::RawRepeat,
            )
            | (_, Self::Other(_)) => false,
        }
    }

    /// Surface keyword this role was classified from, the inverse of [`super::role_of`].
    #[must_use]
    pub fn keyword(&self) -> &str {
        match self {
            Self::Floor => "floor",
            Self::Walls => "walls",
            Self::Fill => "fill",
            Self::Door => "door",
            Self::Window => "window",
            Self::Roof => "roof",
            Self::Stair => "stair",
            Self::Beam => "beam",
            Self::Column => "column",
            Self::Arch => "arch",
            Self::Staircase => "staircase",
            Self::Ladder => "ladder",
            Self::Level => "level",
            Self::PressurePlate => "pressure_plate",
            Self::Lever => "lever",
            Self::Button => "button",
            Self::Daylight => "daylight",
            Self::Observer => "observer",
            Self::Lamp => "lamp",
            Self::Piston => "piston",
            Self::Dispenser => "dispenser",
            Self::Chest => "chest",
            Self::Trapdoor => "trapdoor",
            Self::NoteBlock => "note_block",
            Self::Sign => "sign",
            Self::Bed => "bed",
            Self::Painting => "painting",
            Self::ItemFrame => "item_frame",
            Self::ArmorStand => "armor_stand",
            Self::Villager => "villager",
            Self::Trade => "trade",
            Self::TextDisplay => "text_display",
            Self::BlockDisplay => "block_display",
            Self::ItemDisplay => "item_display",
            Self::Hologram => "hologram",
            Self::Spawn => "spawn",
            Self::Repeater => "repeater",
            Self::Comparator => "comparator",
            Self::RedstoneTorch => "redstone_torch",
            Self::RedstoneDust => "redstone_dust",
            Self::Circuit => "circuit",
            Self::RawBlock => "raw_block",
            Self::RawFill => "raw_fill",
            Self::RawRepeat => "raw_repeat",
            Self::Place => "place",
            Self::Connect => "connect",
            Self::Other(keyword) => keyword,
        }
    }
}

/// Which end of a `connect FROM.PORT to TO.PORT` row a positional value occupies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConnectEnd {
    /// The `FROM.PORT` slot, before the `to` keyword.
    From,
    /// The `TO.PORT` slot, after the `to` keyword.
    To,
}

impl ConnectEnd {
    /// Bare name of the end, for prose that supplies its own framing (`the {} endpoint`).
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::From => "from",
            Self::To => "to",
        }
    }
}

/// Sub-body indented under a [`Member`], keeping members, `logic` and `assert` lines apart.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct MemberBody {
    /// Nested members in declaration order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<Member>,
    /// `logic` bindings declared inside the sub-body.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub logic: Vec<LogicBinding>,
    /// `assert` properties declared inside the sub-body.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asserts: Vec<AssertIr>,
}

impl MemberBody {
    /// `true` when it holds no members, logic bindings or asserts.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.members.is_empty() && self.logic.is_empty() && self.asserts.is_empty()
    }
}

/// The blockstate `key=value` attributes a [`Member`]'s line writes, in source order.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct IntentState {
    /// Attributes in source order.
    fields: IndexMap<String, ValueWithSpan>,
}

impl IntentState {
    /// Construct an empty intent state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record `key=value`, a key of its member's [`MemberRole::state_arguments`].
    pub(super) fn insert(&mut self, key: String, value: ValueWithSpan) {
        self.fields.insert(key, value);
    }
}

impl Deref for IntentState {
    type Target = IndexMap<String, ValueWithSpan>;

    fn deref(&self) -> &Self::Target {
        &self.fields
    }
}

/// The `key=value` attributes a [`Member`]'s line writes that name no blockstate, in source order.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Arguments {
    /// Attributes in source order.
    fields: IndexMap<String, ValueWithSpan>,
}

impl Arguments {
    /// Construct an empty argument list.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record `key=value`, a key no [`MemberRole::state_arguments`] of its member names.
    pub(crate) fn insert(&mut self, key: String, value: ValueWithSpan) {
        self.fields.insert(key, value);
    }

    /// Drop `key`, keeping the others in source order.
    pub(super) fn remove(&mut self, key: &str) {
        self.fields.shift_remove(key);
    }
}

impl Deref for Arguments {
    type Target = IndexMap<String, ValueWithSpan>;

    fn deref(&self) -> &Self::Target {
        &self.fields
    }
}

/// A [`Value`] with its source byte range; unlike [`Value`]'s, this equality includes the span.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct ValueWithSpan {
    /// Underlying value.
    pub value: Value,
    /// Byte range of the value in the original source.
    #[serde(skip)]
    pub span: Span,
}

impl ValueWithSpan {
    /// Wrap `value` with its own span.
    #[must_use]
    pub fn from_value(value: Value) -> Self {
        let span = value.span().clone();
        Self { value, span }
    }
}

/// `args` keyed by name; a repeated key keeps its last value.
pub(crate) fn args_to_map(args: &[Arg]) -> IndexMap<String, ValueWithSpan> {
    let mut map = IndexMap::with_capacity(args.len());
    for arg in args {
        map.insert(
            arg.key.clone(),
            ValueWithSpan::from_value(arg.value.clone()),
        );
    }
    map
}

/// An identifier or string hoisted out of a member's arguments, with where it was written.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Label {
    /// The text of the label, without quotes for a string.
    pub name: String,
    /// Byte range of the value in the original source.
    #[serde(skip)]
    pub span: Span,
}

/// A key whose label value a member keeps in a field of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LabelKey {
    /// `id=`.
    Id,
    /// `class=`.
    Class,
    /// `mat_slot=`.
    MatSlot,
}

impl LabelKey {
    /// The label key spelled `key`.
    pub(crate) fn of(key: &str) -> Option<Self> {
        match key {
            "id" => Some(Self::Id),
            "class" => Some(Self::Class),
            "mat_slot" => Some(Self::MatSlot),
            _ => None,
        }
    }

    /// The label `member` holds under this key.
    pub(crate) fn read(self, member: &Member) -> Option<&str> {
        match self {
            Self::Id => member.id.as_deref(),
            Self::Class => member.class.as_deref(),
            Self::MatSlot => member.mat_slot.as_ref().map(|slot| slot.name.as_str()),
        }
    }

    /// Put `label` in `member`'s field for this key.
    pub(crate) fn write(self, member: &mut Member, label: Label) {
        match self {
            Self::Id => member.id = Some(label.name),
            Self::Class => member.class = Some(label.name),
            Self::MatSlot => member.mat_slot = Some(label),
        }
    }

    /// Empty `member`'s field for this key.
    pub(crate) fn clear(self, member: &mut Member) {
        match self {
            Self::Id => member.id = None,
            Self::Class => member.class = None,
            Self::MatSlot => member.mat_slot = None,
        }
    }
}

/// Where one `key=value` of a member goes, whether its line or an edit writes it
/// (`spec/blockstate` "`intent_state` and `resolved_state`").
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Destination {
    /// The field of a [`LabelKey`], holding the value as a label.
    Label(LabelKey, Label),
    /// The member's [`IntentState`].
    State,
    /// The member's [`Arguments`].
    Argument,
}

/// Where `key=value` goes on a member of `role`.
pub(crate) fn destination(role: &MemberRole, key: &str, value: &ValueWithSpan) -> Destination {
    if let Some(label_key) = LabelKey::of(key)
        && let Some(name) = value.value.as_label_str()
    {
        return Destination::Label(
            label_key,
            Label {
                name: name.to_owned(),
                span: value.span.clone(),
            },
        );
    }
    if role.state_arguments().contains(&key) {
        Destination::State
    } else {
        Destination::Argument
    }
}
