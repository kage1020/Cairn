//! Surface command keywords, the [`MemberRole`] each classifies to, and each role's arguments.

use serde::Serialize;

/// All keywords known to the role table; the order breaks ties between equally near suggestions.
pub const KNOWN_KEYWORDS: &[&str] = &[
    "floor",
    "walls",
    "fill",
    "door",
    "window",
    "roof",
    "stair",
    "beam",
    "column",
    "arch",
    "staircase",
    "ladder",
    "level",
    "pressure_plate",
    "lever",
    "button",
    "daylight",
    "observer",
    "lamp",
    "piston",
    "dispenser",
    "chest",
    "trapdoor",
    "note_block",
    "sign",
    "bed",
    "painting",
    "item_frame",
    "armor_stand",
    "villager",
    "trade",
    "text_display",
    "block_display",
    "item_display",
    "hologram",
    "spawn",
    "repeater",
    "comparator",
    "redstone_torch",
    "redstone_dust",
    "circuit",
    "raw_block",
    "raw_fill",
    "raw_repeat",
    "place",
    "connect",
];

/// Argument keys every member accepts, whatever its role.
pub const UNIVERSAL_ARGUMENTS: &[&str] = &["id", "class", "mat_slot"];

/// Keywords that may carry a `-> value` sensor tail (`spec/redstone` "Signal binding").
pub const SENSOR_HOSTS: &[&str] = &["lever", "button", "daylight", "observer", "pressure_plate"];

/// A component a signal drives, read from one key of its line (`spec/redstone` "Signal binding").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Actuator {
    /// `door`, read from `opened_by=`.
    Door,
    /// `piston`, read from `powered_by=`.
    Piston,
    /// `lamp`, read from `lit_by=`.
    Lamp,
    /// `dispenser`, read from `fired_by=`.
    Dispenser,
}

impl Actuator {
    /// Every actuator, in the order `spec/redstone` "Signal binding" lists their keys.
    pub const ALL: &'static [Self] = &[Self::Door, Self::Piston, Self::Lamp, Self::Dispenser];

    /// The keyword its line starts with.
    #[must_use]
    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Door => "door",
            Self::Piston => "piston",
            Self::Lamp => "lamp",
            Self::Dispenser => "dispenser",
        }
    }

    /// The key its line reads the signal from.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Door => "opened_by",
            Self::Piston => "powered_by",
            Self::Lamp => "lit_by",
            Self::Dispenser => "fired_by",
        }
    }

    /// What the signal does to it, as a finding says it: `("opens", "open")` completes both "the
    /// signal that opens the door" and "for it to open".
    #[must_use]
    pub const fn verbs(self) -> (&'static str, &'static str) {
        match self {
            Self::Door => ("opens", "open"),
            Self::Piston => ("powers", "power"),
            Self::Lamp => ("lights", "light"),
            Self::Dispenser => ("fires", "fire"),
        }
    }

    /// The actuator whose line reads `key`, or `None` for a key no actuator reads.
    #[must_use]
    pub fn reading(key: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|actuator| actuator.key() == key)
    }
}

/// A key a `theme` selector row binds, each naming the part of the selected members it lays
/// (`spec/materials-themes` "Selector bindings").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BindingKey {
    /// `trim=` on `walls`: a post at each corner of the footprint.
    Trim,
    /// `frame=` on `door` and `window`: a ring of the wall round each opening cut.
    Frame,
}

impl BindingKey {
    /// Every binding key, in the order `spec/materials-themes` "Selector bindings" lists them.
    pub const ALL: &'static [Self] = &[Self::Trim, Self::Frame];

    /// The key as written before its `=`.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Trim => "trim",
            Self::Frame => "frame",
        }
    }

    /// The part it lays, as a finding names it: "the corner posts".
    #[must_use]
    pub const fn part(self) -> &'static str {
        match self {
            Self::Trim => "the corner posts",
            Self::Frame => "the frame",
        }
    }

    /// The binding key written `key`, or `None` for a key no keyword binds.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|binding| binding.key() == key)
    }

    /// The keywords that bind it, in the known-keyword table's order.
    #[must_use]
    pub fn keywords(self) -> Vec<&'static str> {
        KNOWN_KEYWORDS
            .iter()
            .copied()
            .filter(|keyword| role_of(keyword).binding_keys().contains(&self))
            .collect()
    }
}

/// Coarse classification of a member, derived from its source keyword.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", content = "value")]
pub enum MemberRole {
    /// `floor` command.
    Floor,
    /// `walls` command.
    Walls,
    /// `fill` command.
    Fill,
    /// `door` command.
    Door,
    /// `window` command.
    Window,
    /// `roof` command.
    Roof,
    /// `stair` command.
    Stair,
    /// `beam` command, a run of pillar blocks laid along a wall top or over an opening.
    Beam,
    /// `column` command, a run of blocks standing upright on a cell, or a series of them.
    Column,
    /// `arch` command, an opening cut through a box and sprung from upside-down stairs.
    Arch,
    /// `staircase` command, one stair a row along a wall up to the `level` it climbs to.
    Staircase,
    /// `ladder` command, one column of ladder on a wall up to the `level` it climbs to.
    Ladder,
    /// `level` grouping block.
    Level,
    /// `pressure_plate` sensor.
    PressurePlate,
    /// `lever` sensor.
    Lever,
    /// `button` sensor.
    Button,
    /// `daylight` sensor, a daylight detector.
    Daylight,
    /// `observer` sensor.
    Observer,
    /// `lamp` actuator, a redstone lamp.
    Lamp,
    /// `piston` actuator.
    Piston,
    /// `dispenser` actuator.
    Dispenser,
    /// `chest` fixture.
    Chest,
    /// `trapdoor` fixture.
    Trapdoor,
    /// `note_block` fixture, placed at a coordinate triple.
    NoteBlock,
    /// `sign` fixture, a standing or a wall sign holding text.
    Sign,
    /// `bed` fixture, a bed's head and foot.
    Bed,
    /// `painting` entity, hung on a wall's face.
    Painting,
    /// `item_frame` entity, hung on a face, holding an item or none.
    ItemFrame,
    /// `armor_stand` entity.
    ArmorStand,
    /// `villager` entity, offering the trades its `trade` lines name.
    Villager,
    /// `trade` line, one offer of the `villager` its `villager=` names.
    Trade,
    /// `text_display` entity, Java's.
    TextDisplay,
    /// `block_display` entity, Java's, showing the block its `mat_slot=` binds.
    BlockDisplay,
    /// `item_display` entity, Java's.
    ItemDisplay,
    /// `hologram` member, floating text built as the member form its `mat_slot=` binds.
    Hologram,
    /// `spawn` escape hatch: any entity, by its id.
    Spawn,
    /// `repeater` Tier 0 part.
    Repeater,
    /// `comparator` Tier 0 part.
    Comparator,
    /// `redstone_torch` Tier 0 part, a standing or a wall torch.
    RedstoneTorch,
    /// `redstone_dust` Tier 0 part.
    RedstoneDust,
    /// `circuit` redstone region marker.
    Circuit,
    /// `raw_block` escape hatch: one block id in one cell.
    RawBlock,
    /// `raw_fill` escape hatch: one block id in every cell of a box.
    RawFill,
    /// `raw_repeat` escape hatch: the raw members indented under it, written again at each step.
    RawRepeat,
    /// `place` site placement.
    Place,
    /// `connect` site topology edge.
    Connect,
    /// Any keyword the role table does not know.
    Other(String),
}

/// An argument whose value picks a lowering rule, and which conditional keys each rule reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectorAxis {
    /// The argument that selects the lowering rule.
    pub selector: &'static str,
    /// One arm per selector value that names a lowering rule; leave out a value naming none, whose
    /// line already gets a refusal (`E_INVALID_MEMBER`, or `E_INVALID_PLACE_ORIGIN` on a `place`).
    pub arms: &'static [SelectorArm],
}

impl SelectorAxis {
    /// The arm a selector written as `value` (`None`: not written) names, if any.
    #[must_use]
    pub fn arm(&self, value: Option<&str>) -> Option<&'static SelectorArm> {
        self.arms.iter().find(|arm| arm.value.matches(value))
    }

    /// Whether some arm reads `key`, so some other arm may not.
    #[must_use]
    pub fn is_conditional(&self, key: &str) -> bool {
        self.arms.iter().any(|arm| arm.reads.contains(&key))
    }

    /// The ways of writing the selector whose rule reads `key`, in table order.
    #[must_use]
    pub fn read_when(&self, key: &str) -> Vec<SelectorValue> {
        self.arms
            .iter()
            .filter(|arm| arm.reads.contains(&key))
            .map(|arm| arm.value)
            .collect()
    }
}

/// One selector value of a [`SelectorAxis`], and the conditional arguments its rule reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectorArm {
    /// How the selector is written to reach this rule.
    pub value: SelectorValue,
    /// Keys this rule reads after the dispatch; ones every rule reads before it are left out.
    pub reads: &'static [&'static str],
}

/// How a [`SelectorArm`]'s selector is written on the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectorValue {
    /// The selector carries this identifier — `kind=shed`.
    Ident(&'static str),
    /// The selector is not written, and that selects a rule of its own (`place` with no `at=`).
    Absent,
}

impl SelectorValue {
    /// Whether a member that writes `written` (`None`: nothing) reaches this arm.
    #[must_use]
    pub fn matches(self, written: Option<&str>) -> bool {
        match (self, written) {
            (Self::Ident(value), Some(name)) => value == name,
            (Self::Absent, None) => true,
            _ => false,
        }
    }

    /// The identifier this arm answers to, or `None` for [`Self::Absent`].
    #[must_use]
    pub fn ident(self) -> Option<&'static str> {
        match self {
            Self::Ident(value) => Some(value),
            Self::Absent => None,
        }
    }
}

/// Why a key a role accepts is read by nothing on that role, which words the finding's note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// The spec defines the key on this role and no lowering rule reads it yet.
    Unreached,
    /// A [`UNIVERSAL_ARGUMENTS`] key that nothing the role puts down would read.
    Inapplicable,
}

/// One entry of [`MemberRole::unread_arguments`]: a key, and why nothing on the role reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnreadArgument {
    /// The key, as written before its `=`.
    pub key: &'static str,
    /// Which of the two kinds of unread key it is.
    pub why: Unread,
}

impl MemberRole {
    /// The actuator a member of this role is, or `None` for a role no signal drives.
    ///
    /// Every role is spelled out, so a new one fails the compile here.
    #[must_use]
    pub const fn actuator(&self) -> Option<Actuator> {
        match self {
            Self::Door => Some(Actuator::Door),
            Self::Piston => Some(Actuator::Piston),
            Self::Lamp => Some(Actuator::Lamp),
            Self::Dispenser => Some(Actuator::Dispenser),
            Self::Floor
            | Self::Walls
            | Self::Fill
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
            | Self::Other(_) => None,
        }
    }

    /// Whether this is a role of the escape-hatch layer, a raw member, a `raw_repeat`, a `spawn` or
    /// a Tier 0 part, which an `@edition` guard holds whatever its line writes.
    #[must_use]
    pub fn is_escape_hatch(&self) -> bool {
        matches!(
            self,
            Self::RawBlock | Self::RawFill | Self::RawRepeat | Self::Spawn
        ) || self.is_tier0_part()
    }

    /// Whether this role reads an `nbt={...}` compound, which puts the line that writes one in
    /// the escape-hatch layer (`spec/entities` "Two tiers").
    #[must_use]
    pub fn reads_nbt(&self) -> bool {
        matches!(
            self,
            Self::Painting
                | Self::ItemFrame
                | Self::ArmorStand
                | Self::Villager
                | Self::TextDisplay
                | Self::BlockDisplay
                | Self::ItemDisplay
                | Self::Spawn
                | Self::RawBlock
        )
    }

    /// Whether this role places an entity, not a block (`spec/entities` "Two tiers").
    #[must_use]
    pub fn places_an_entity(&self) -> bool {
        matches!(
            self,
            Self::Painting
                | Self::ItemFrame
                | Self::ArmorStand
                | Self::Villager
                | Self::TextDisplay
                | Self::BlockDisplay
                | Self::ItemDisplay
                | Self::Spawn
        )
    }

    /// Whether a `raw_repeat` writes a line of this role again at each step: a `raw_block` or a
    /// `raw_fill`.
    #[must_use]
    pub fn is_repeatable(&self) -> bool {
        matches!(self, Self::RawBlock | Self::RawFill)
    }

    /// Whether this is a Tier 0 part, a redstone part placed by hand (`spec/redstone` "Tier 0
    /// parts").
    #[must_use]
    pub fn is_tier0_part(&self) -> bool {
        matches!(
            self,
            Self::Repeater | Self::Comparator | Self::RedstoneTorch | Self::RedstoneDust
        )
    }

    /// The `key=` keys this role's own vocabulary holds, in spec order, its blockstate keys and
    /// spec'd keys nothing reads yet included; `None` for an unknown keyword.
    #[must_use]
    pub fn own_keys(&self) -> Option<&'static [&'static str]> {
        Some(match self {
            Self::Floor => &[],
            Self::Walls => &["height", "to_roof"],
            Self::Fill => &["from", "to", "fluid", "kind"],
            Self::Door => &[
                "side",
                "at",
                "offset",
                "opened_by",
                "facing",
                "hinge",
                "open",
            ],
            Self::Window => &[
                "side", "y", "offset", "size", "sym", "repeat", "step", "shape", "anchor",
            ],
            Self::Roof => &["kind", "overhang", "slope_to", "footprint", "bounds"],
            Self::Stair => &[
                "kind",
                "side",
                "half",
                "facing",
                "shape",
                "y",
                "waterlogged",
            ],
            Self::Beam => &["kind", "at", "axis"],
            Self::Column => &["at", "height", "repeat", "step"],
            Self::Arch => &["from", "to", "axis", "repeat", "step"],
            Self::Staircase => &["at", "offset", "facing", "to_level"],
            Self::Ladder => &["at", "offset", "to_level"],
            Self::Level => &["at", "size", "y"],
            Self::PressurePlate | Self::Lever | Self::Button | Self::Daylight => {
                &["at", "offset", "y"]
            }
            Self::Observer | Self::RedstoneTorch | Self::Bed => &["at", "offset", "y", "facing"],
            Self::Lamp => &["at", "offset", "y", "lit_by"],
            Self::Piston => &["at", "offset", "y", "powered_by", "facing", "sticky"],
            Self::Dispenser => &["at", "offset", "y", "fired_by", "facing"],
            Self::Chest => &["at", "offset", "y", "facing", "size", "waterlogged"],
            Self::Trapdoor => &["at", "offset", "y", "facing", "half", "open", "waterlogged"],
            Self::NoteBlock => &["at", "note", "instrument"],
            Self::Sign => &["at", "offset", "y", "facing", "text", "back", "glowing"],
            Self::Painting => &["at", "offset", "y", "facing", "variant", "nbt"],
            Self::ItemFrame => &["at", "offset", "y", "facing", "item", "glowing", "nbt"],
            Self::ArmorStand => &["at", "offset", "y", "facing", "nbt"],
            Self::Villager => &["at", "offset", "y", "facing", "profession", "level", "nbt"],
            Self::Trade => &[
                "villager",
                "buy",
                "count",
                "sell",
                "sell_count",
                "enchant",
                "enchant_level",
            ],
            Self::TextDisplay => &[
                "at",
                "offset",
                "y",
                "facing",
                "text",
                "billboard",
                "scale",
                "nbt",
            ],
            Self::BlockDisplay => &["at", "offset", "y", "facing", "scale", "nbt"],
            Self::ItemDisplay => &["at", "offset", "y", "facing", "item", "scale", "nbt"],
            Self::Hologram => &["at", "offset", "y", "facing", "text"],
            Self::Spawn => &["type", "at", "offset", "y", "facing", "nbt"],
            Self::Repeater => &["at", "offset", "y", "facing", "delay"],
            Self::Comparator => &["at", "offset", "y", "facing", "mode"],
            Self::RedstoneDust => &["at", "offset", "y", "connect"],
            Self::Circuit => &["region", "void"],
            Self::RawBlock => &["mat", "at", "nbt", "origin"],
            Self::RawFill => &["mat", "from", "to", "origin"],
            Self::RawRepeat => &["count", "step"],
            // `spec/components-editing-sites` "Origin selectors", "Cross-scope references" and
            // "A `def` placed in a body" fix this set.
            Self::Place => &[
                "use", "theme", "at", "east_of", "north_of", "gap", "offset", "y", "facing",
            ],
            Self::Connect => &["path"],
            Self::Other(_) => return None,
        })
    }

    /// The keys a `theme` selector row on this role's keyword binds (`spec/materials-themes`
    /// "Selector bindings").
    ///
    /// Every role is spelled out, so a new one fails the compile here.
    #[must_use]
    pub const fn binding_keys(&self) -> &'static [BindingKey] {
        match self {
            Self::Walls => &[BindingKey::Trim],
            Self::Door | Self::Window => &[BindingKey::Frame],
            Self::Floor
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
            | Self::Other(_) => &[],
        }
    }

    /// The binding key `key` names on this role, or `None` when a row on its keyword binds none.
    #[must_use]
    pub fn binding_key(&self, key: &str) -> Option<BindingKey> {
        self.binding_keys()
            .iter()
            .copied()
            .find(|binding| binding.key() == key)
    }

    /// The keys of [`Self::own_keys`] that name a blockstate of the block this role places
    /// (`spec/blockstate` "Derive by default, promote on override").
    #[must_use]
    pub fn state_arguments(&self) -> &'static [&'static str] {
        match self {
            Self::Stair => &["half", "facing", "shape", "waterlogged"],
            Self::Door => &["facing", "hinge", "open"],
            Self::Chest => &["facing", "size", "waterlogged"],
            Self::Beam => &["axis"],
            Self::Trapdoor => &["facing", "half", "open", "waterlogged"],
            Self::NoteBlock => &["note", "instrument"],
            Self::Observer
            | Self::Piston
            | Self::Dispenser
            | Self::RedstoneTorch
            | Self::Sign
            | Self::Bed
            | Self::Staircase => &["facing"],
            Self::Repeater => &["facing", "delay"],
            Self::Comparator => &["facing", "mode"],
            Self::RedstoneDust => &["connect"],
            Self::Floor
            | Self::Walls
            | Self::Fill
            | Self::Window
            | Self::Roof
            | Self::Column
            | Self::Arch
            | Self::Ladder
            | Self::Level
            | Self::PressurePlate
            | Self::Lever
            | Self::Button
            | Self::Daylight
            | Self::Lamp
            | Self::Circuit
            | Self::RawBlock
            | Self::RawFill
            | Self::RawRepeat
            | Self::Place
            | Self::Connect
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
            | Self::Other(_) => &[],
        }
    }

    /// Keys in [`Self::accepted_arguments`] that no pass reads on this role, with the reason; a
    /// `mat_slot` entry also stops [`super::Member::read_slot`] reading the slot.
    #[must_use]
    pub fn unread_arguments(&self) -> &'static [UnreadArgument] {
        match self {
            Self::Ladder
            | Self::Lever
            | Self::Daylight
            | Self::Observer
            | Self::Lamp
            | Self::Piston
            | Self::Dispenser
            | Self::NoteBlock
            | Self::Repeater
            | Self::Comparator
            | Self::RedstoneTorch
            | Self::RedstoneDust
            | Self::Level
            | Self::Circuit
            | Self::RawBlock
            | Self::RawFill
            | Self::RawRepeat
            | Self::Place
            | Self::Connect
            | Self::Painting
            | Self::ItemFrame
            | Self::ArmorStand
            | Self::Villager
            | Self::Trade
            | Self::TextDisplay
            | Self::ItemDisplay
            | Self::Spawn => &[UnreadArgument {
                key: "mat_slot",
                why: Unread::Inapplicable,
            }],
            Self::Floor
            | Self::Walls
            | Self::Fill
            | Self::Window
            | Self::Roof
            | Self::Door
            | Self::Stair
            | Self::Beam
            | Self::Column
            | Self::Arch
            | Self::Staircase
            | Self::PressurePlate
            | Self::Button
            | Self::Chest
            | Self::Trapdoor
            | Self::Sign
            | Self::Bed
            | Self::BlockDisplay
            | Self::Hologram
            | Self::Other(_) => &[],
        }
    }

    /// Why nothing on this role reads `key`, or `None` if something does or it is not accepted.
    #[must_use]
    pub fn unread_argument(&self, key: &str) -> Option<Unread> {
        self.unread_arguments()
            .iter()
            .find(|entry| entry.key == key)
            .map(|entry| entry.why)
    }

    /// Axes on which one rule reads an argument of this role and another rule does not.
    #[must_use]
    pub fn conditional_arguments(&self) -> &'static [SelectorAxis] {
        match self {
            Self::Roof => &[SelectorAxis {
                selector: "kind",
                arms: &[
                    SelectorArm {
                        value: SelectorValue::Ident("gable"),
                        reads: &[],
                    },
                    SelectorArm {
                        value: SelectorValue::Ident("shed"),
                        reads: &["slope_to"],
                    },
                    SelectorArm {
                        value: SelectorValue::Ident("hip"),
                        reads: &[],
                    },
                    SelectorArm {
                        value: SelectorValue::Ident("flat"),
                        reads: &[],
                    },
                ],
            }],
            // Lists every key `fill_stair` reads, so a second stair kind cannot drop one silently.
            Self::Stair => &[SelectorAxis {
                selector: "kind",
                arms: &[SelectorArm {
                    value: SelectorValue::Ident("stairs"),
                    reads: &["side", "half", "facing", "shape", "y", "waterlogged"],
                }],
            }],
            Self::Fill => &[SelectorAxis {
                selector: "fluid",
                arms: &[
                    SelectorArm {
                        value: SelectorValue::Ident("water"),
                        reads: &["kind"],
                    },
                    SelectorArm {
                        value: SelectorValue::Absent,
                        reads: &[],
                    },
                ],
            }],
            // `east_of=` / `north_of=` beside `at=` are already `E_INVALID_PLACE_ORIGIN`.
            Self::Place => &[SelectorAxis {
                selector: "at",
                arms: &[
                    SelectorArm {
                        value: SelectorValue::Ident("origin"),
                        reads: &[],
                    },
                    SelectorArm {
                        value: SelectorValue::Absent,
                        reads: &["gap"],
                    },
                ],
            }],
            Self::Floor
            | Self::Walls
            | Self::Door
            | Self::Window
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
            | Self::Repeater
            | Self::Comparator
            | Self::RedstoneTorch
            | Self::RedstoneDust
            | Self::Circuit
            | Self::RawBlock
            | Self::RawFill
            | Self::RawRepeat
            | Self::Connect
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
            | Self::Other(_) => &[],
        }
    }

    /// Every key a member of this role may carry, universal keys last so a typo's tie-break
    /// favours the role's own (`sid` on a `door` is `side`, not `id`).
    #[must_use]
    pub fn accepted_arguments(&self) -> Option<Vec<&'static str>> {
        let mut all = self.own_keys()?.to_vec();
        all.extend_from_slice(UNIVERSAL_ARGUMENTS);
        Some(all)
    }
}

/// The known-keyword table.
#[must_use]
pub fn known_keywords() -> &'static [&'static str] {
    KNOWN_KEYWORDS
}

/// The role a command keyword classifies to; an unknown one is [`MemberRole::Other`].
#[must_use]
pub fn role_of(keyword: &str) -> MemberRole {
    match keyword {
        "floor" => MemberRole::Floor,
        "walls" => MemberRole::Walls,
        "fill" => MemberRole::Fill,
        "door" => MemberRole::Door,
        "window" => MemberRole::Window,
        "roof" => MemberRole::Roof,
        "stair" => MemberRole::Stair,
        "beam" => MemberRole::Beam,
        "column" => MemberRole::Column,
        "arch" => MemberRole::Arch,
        "staircase" => MemberRole::Staircase,
        "ladder" => MemberRole::Ladder,
        "level" => MemberRole::Level,
        "pressure_plate" => MemberRole::PressurePlate,
        "lever" => MemberRole::Lever,
        "button" => MemberRole::Button,
        "daylight" => MemberRole::Daylight,
        "observer" => MemberRole::Observer,
        "lamp" => MemberRole::Lamp,
        "piston" => MemberRole::Piston,
        "dispenser" => MemberRole::Dispenser,
        "chest" => MemberRole::Chest,
        "trapdoor" => MemberRole::Trapdoor,
        "note_block" => MemberRole::NoteBlock,
        "sign" => MemberRole::Sign,
        "bed" => MemberRole::Bed,
        "painting" => MemberRole::Painting,
        "item_frame" => MemberRole::ItemFrame,
        "armor_stand" => MemberRole::ArmorStand,
        "villager" => MemberRole::Villager,
        "trade" => MemberRole::Trade,
        "text_display" => MemberRole::TextDisplay,
        "block_display" => MemberRole::BlockDisplay,
        "item_display" => MemberRole::ItemDisplay,
        "hologram" => MemberRole::Hologram,
        "spawn" => MemberRole::Spawn,
        "repeater" => MemberRole::Repeater,
        "comparator" => MemberRole::Comparator,
        "redstone_torch" => MemberRole::RedstoneTorch,
        "redstone_dust" => MemberRole::RedstoneDust,
        "circuit" => MemberRole::Circuit,
        "raw_block" => MemberRole::RawBlock,
        "raw_fill" => MemberRole::RawFill,
        "raw_repeat" => MemberRole::RawRepeat,
        "place" => MemberRole::Place,
        "connect" => MemberRole::Connect,
        other => MemberRole::Other(other.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::{KNOWN_KEYWORDS, MemberRole, role_of};

    #[test]
    fn known_keywords_round_trip_to_concrete_roles() {
        for kw in KNOWN_KEYWORDS {
            let role = role_of(kw);
            assert!(
                !matches!(role, MemberRole::Other(_)),
                "`{kw}` should classify to a concrete MemberRole, got {role:?}",
            );
        }
    }

    #[test]
    fn unknown_keyword_falls_through_to_other() {
        assert_eq!(role_of("mystery"), MemberRole::Other("mystery".to_owned()));
    }

    #[test]
    fn every_known_keyword_survives_the_round_trip_through_its_role() {
        for kw in KNOWN_KEYWORDS {
            assert_eq!(
                role_of(kw).keyword(),
                *kw,
                "`{kw}` should come back out of its role unchanged",
            );
        }
        assert_eq!(role_of("mystery").keyword(), "mystery");
    }
}
