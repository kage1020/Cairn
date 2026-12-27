//! What the entity members share: the cell a line places one in, the way it faces, where in the
//! cell it stands or hangs, and the values its keys read (`spec/entities` "Two tiers").

use std::borrow::Cow;

use crate::ast::ValueKind;
use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticData, DiagnosticNote};
use crate::edition::Edition;
use crate::intent::Member;
use crate::suggest::{did_you_mean, nearest_match};

use crate::block_array::args::{UnreadArgument, diag_invalid_member, read_or_ignore};
use crate::block_array::geometry::Declared;
use crate::block_array::joins::{Compass, Face};
use crate::block_array::material::{AbsentEntity, InadmissibleId, TargetRegistry};
use crate::block_array::{Entity, EntityData, Item, StackCount};

use super::canvas::MemberCanvas;
use super::cell_box::Named;
use super::fixture::{Fixture, Refusal, fixture_spot};
use super::members::StructCtx;
use super::stand::{Stand, compass_facing, stand_of, triple_spot};

/// How far a hanging entity's point sits from its cell's middle toward the face it hangs on, in
/// blocks: the game's own inset, 15/32.
const HANGING_INSET: f64 = 0.468_75;

/// How an entity keeps its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hold {
    /// On the face of the block behind it, `faces` naming the ways it may face at a triple.
    Hangs { faces: &'static [Face] },
    /// On its cell's floor.
    Stands,
}

/// Where a line places an entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Placed {
    /// The cell it stands or hangs in.
    pub(super) cell: (u32, u32, u32),
    /// The way it faces.
    pub(super) facing: Face,
    /// The face it is set against, as `spec/entities` "Anchor conventions" names one.
    pub(super) host_face: Option<Face>,
}

impl Placed {
    /// The compass way it faces, as every entity but an item frame does.
    ///
    /// # Panics
    ///
    /// When it faces up or down, as only an item frame hangs.
    pub(super) fn compass(self) -> Compass {
        Compass::of(self.facing).expect("only an item frame faces up or down")
    }
}

/// What a standing entity placed at `placed` faces once its `facing=` is ignored.
pub(super) fn facing_left(placed: &Placed) -> &'static str {
    match placed.host_face {
        Some(_) => "it faces away from the wall it stands by",
        None => "it faces south",
    }
}

/// The six faces an item frame hangs on.
pub(super) const EVERY_FACE: [Face; 6] = [
    Face::North,
    Face::South,
    Face::East,
    Face::West,
    Face::Up,
    Face::Down,
];

/// The cell and facing `member`'s line places it at, or the refusal of a line that places none;
/// a `facing=` of another kind than a word joins `unread`.
pub(super) fn place(
    fixture: Fixture,
    hold: Hold,
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    unread: &mut Vec<UnreadArgument>,
) -> Result<Placed, Refusal> {
    spot(fixture, hold, member, y_offset, ctx, unread)?.placed(ctx)
}

/// Where a line places an entity in the struct as written, before the struct as built is asked
/// whether it holds the cell.
#[derive(Debug)]
pub(super) struct Spot {
    /// The cell, with the deferral it takes while the struct as built does not hold it.
    pub(super) cell: Named,
    /// The way it faces.
    pub(super) facing: Face,
    /// The face it is set against, as `spec/entities` "Anchor conventions" names one.
    pub(super) host_face: Option<Face>,
}

impl Spot {
    /// Where it is placed in the block array, or the deferral of a cell the struct as built does
    /// not hold.
    pub(super) fn placed(self, ctx: &StructCtx<'_>) -> Result<Placed, Refusal> {
        Ok(Placed {
            cell: self.cell.built(ctx)?,
            facing: self.facing,
            host_face: self.host_face,
        })
    }
}

/// [`place`] in the struct as written, or the refusal of a line that places the entity nowhere
/// there; a `facing=` of another kind than a word joins `unread`.
pub(super) fn spot(
    fixture: Fixture,
    hold: Hold,
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    unread: &mut Vec<UnreadArgument>,
) -> Result<Spot, Refusal> {
    let form = fixture;
    let fixture = form.on_the_line_of(member);
    let stand = stand_of(fixture, fixture.noun, member)?;
    let written = read_or_ignore(
        member,
        "facing",
        |kind| match kind {
            ValueKind::Ident(word) => Some(word.as_str()),
            _ => None,
        },
        "a face such as `north`, at a coordinate triple (by a wall the entity takes none)",
    )
    .unwrap_or_else(|argument| {
        unread.push(argument);
        None
    });
    if stand == Stand::ByWall {
        if let Some(word) = written {
            return Err(Box::new(diag_invalid_member(
                member,
                format!(
                    "{} `facing={word}` by a wall: it {} the wall and faces away from it, so \
                     `facing=` has nothing to choose",
                    fixture.keyword,
                    match hold {
                        Hold::Hangs { .. } => "hangs on",
                        Hold::Stands => "stands by",
                    },
                ),
                [
                    "drop `facing=`, or place it at a coordinate triple, which takes one"
                        .to_owned(),
                ]
                .into_iter()
                .chain(form.built_as(member))
                .collect(),
            )));
        }
        let (anchor, cell) = fixture_spot(fixture, member, y_offset, ctx)?;
        let away = anchor.host_face();
        return Ok(Spot {
            cell,
            facing: away,
            host_face: Some(away),
        });
    }
    let cell = triple_spot(fixture, fixture.noun, member, y_offset, ctx)?;
    let facing = match (written, hold) {
        (Some(word), Hold::Stands) => compass_facing(fixture, member, word)?,
        (Some(word), Hold::Hangs { faces }) => {
            let Some(face) = Face::from_name(word).filter(|face| faces.contains(face)) else {
                let names: Vec<&str> = faces.iter().map(|face| face.as_str()).collect();
                let mut notes = vec![format!("`facing=` takes {}", names.join(", "))];
                notes.extend(
                    nearest_match(word, names.iter().copied())
                        .map(|near| did_you_mean(&format!("facing={near}"))),
                );
                return Err(Box::new(diag_invalid_member(
                    member,
                    format!("unknown {} `facing={word}`", fixture.keyword),
                    notes,
                )));
            };
            face
        }
        (None, Hold::Stands) => Face::South,
        (None, Hold::Hangs { faces }) => {
            return Err(Box::new(diag_invalid_member(
                member,
                format!(
                    "{} at a coordinate triple has no `facing=`, so nothing says which block it \
                     hangs on",
                    fixture.keyword
                ),
                vec![format!(
                    "write `facing=` with the way it faces, one of {}: it hangs on the block \
                     behind it",
                    faces
                        .iter()
                        .map(|face| face.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )],
            )));
        }
    };
    Ok(Spot {
        cell,
        facing,
        host_face: match hold {
            Hold::Hangs { .. } => Some(facing),
            Hold::Stands => None,
        },
    })
}

/// The middle of `cell`'s floor, where a standing entity stands.
pub(super) fn standing_point((x, y, z): (u32, u32, u32)) -> (f64, f64, f64) {
    (f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5)
}

/// The point of `cell` a hanging entity facing `facing` hangs by: its middle, moved toward the
/// face behind it.
pub(super) fn hanging_point((x, y, z): (u32, u32, u32), facing: Face) -> (f64, f64, f64) {
    let (dx, dy, dz) = facing.step();
    (
        f64::from(x) + 0.5 - f64::from(dx) * HANGING_INSET,
        f64::from(y) + 0.5 - f64::from(dy) * HANGING_INSET,
        f64::from(z) + 0.5 - f64::from(dz) * HANGING_INSET,
    )
}

/// Declare and place a one-cell entity of `id` holding `data` where `placed` says, at `pos`.
pub(super) fn place_one(
    member: &Member,
    canvas: &mut MemberCanvas<'_>,
    placed: Placed,
    id: &str,
    pos: (f64, f64, f64),
    data: EntityData,
    unread: &mut Vec<UnreadArgument>,
) {
    canvas.declare(Declared::cell(placed.cell, placed.host_face));
    canvas.place_entity(
        member.span.start,
        Entity {
            id: id.to_owned(),
            pos,
            block_pos: placed.cell,
            data,
            nbt: nbt_of(member, unread),
        },
    );
}

/// The compound the line's `nbt=` writes, as written; a value of another kind joins `unread`.
pub(super) fn nbt_of(member: &Member, unread: &mut Vec<UnreadArgument>) -> Option<String> {
    read_or_ignore(
        member,
        "nbt",
        |kind| match kind {
            ValueKind::Nbt(text) => Some(text.clone()),
            _ => None,
        },
        "an `nbt={...}` compound",
    )
    .unwrap_or_else(|argument| {
        unread.push(argument);
        None
    })
}

/// Why a value names no entity, item or enchantment the target can have (`spec/entities`
/// "Two tiers").
pub(super) enum NotAnId {
    /// It is written as no id.
    Unreadable,
    /// It is one of the `minecraft` namespace with an upper-case letter; the value in lower case.
    UpperCase(String),
    /// The target's edition writes no id so.
    Inadmissible(InadmissibleId),
}

impl NotAnId {
    /// What the value must be, completing "`key=` must be …": `an_id`, save where another edition
    /// takes the value.
    pub(super) fn expected(&self, an_id: &'static str) -> Cow<'static, str> {
        match self {
            Self::Unreadable | Self::UpperCase(_) => an_id.into(),
            Self::Inadmissible(refused) => format!("an id `{}` can have", refused.registry).into(),
        }
    }

    /// How to keep the id `key=` of `member` means; empty for a value that is no id.
    pub(super) fn notes(self, member: &Member, key: &str) -> Vec<String> {
        match self {
            Self::Unreadable => Vec::new(),
            Self::UpperCase(lowered) => vec![did_you_mean(&format!("{key}={lowered}"))],
            Self::Inadmissible(refused) => vec![
                refused.reason,
                format!(
                    "{}, so that only {}'s build reads it",
                    held_under(member, refused.admitted_by),
                    refused.admitted_by.title(),
                ),
            ],
        }
    }
}

/// The advice that puts `member`'s line under the guard of `edition` alone.
pub(super) fn held_under(member: &Member, edition: Edition) -> String {
    let guard = format!("`@edition {}`", edition.as_str());
    match member.edition_guard {
        Some(other) => format!(
            "move the line from under `@edition {}` to under {guard}",
            other.as_str()
        ),
        None => format!("hold the line under {guard}"),
    }
}

/// An entity, item or enchantment id as a key writes it, namespaced: `diamond` or
/// `minecraft:diamond`.
pub(super) fn id_value(
    kind: &ValueKind,
    registry: Option<&dyn TargetRegistry>,
) -> Result<String, NotAnId> {
    let (written, id) = match kind {
        ValueKind::Ident(name) => (name, format!("minecraft:{name}")),
        ValueKind::BlockId(id) if !id.contains('[') => (id, id.clone()),
        _ => return Err(NotAnId::Unreadable),
    };
    let is_the_games_own = id
        .split_once(':')
        .is_some_and(|(namespace, _)| namespace.eq_ignore_ascii_case("minecraft"));
    if is_the_games_own && id.contains(|c: char| c.is_ascii_uppercase()) {
        return Err(NotAnId::UpperCase(written.to_ascii_lowercase()));
    }
    match registry.and_then(|registry| registry.inadmissible_id(&id)) {
        Some(refused) => Err(NotAnId::Inadmissible(refused)),
        None => Ok(id),
    }
}

/// What [`id_value`] reads, completing "`key=` must be …".
pub(super) const AN_ID: &str = "an id in lower case, such as `diamond` or `minecraft:diamond`";

/// The id `key=` names; another value joins `unread`.
pub(super) fn id_of(
    member: &Member,
    key: &'static str,
    registry: Option<&dyn TargetRegistry>,
    unread: &mut Vec<UnreadArgument>,
) -> Option<String> {
    let raw = member.written(key)?;
    match id_value(&raw.value.kind, registry) {
        Ok(id) => Some(id),
        Err(refused) => {
            let mut argument = UnreadArgument::of(member, key, raw, refused.expected(AN_ID));
            argument.notes = refused.notes(member, key);
            unread.push(argument);
            None
        }
    }
}

/// The item `key=` names, one of it with no enchantment; another value joins `unread`.
pub(super) fn item_of(
    member: &Member,
    key: &'static str,
    registry: Option<&dyn TargetRegistry>,
    unread: &mut Vec<UnreadArgument>,
) -> Option<Item> {
    id_of(member, key, registry, unread).map(|id| Item {
        id,
        count: StackCount::ONE,
        enchantment: None,
    })
}

/// The scale `scale=` writes, as a float above 0, or 1 when the line writes none; another value
/// joins `unread`.
pub(super) fn scale_of(member: &Member, unread: &mut Vec<UnreadArgument>) -> f32 {
    read_or_ignore(
        member,
        "scale",
        |kind| {
            let scale = match kind {
                ValueKind::Decimal(text) => text.parse::<f32>().ok()?,
                ValueKind::Int(whole) => whole.to_string().parse::<f32>().ok()?,
                _ => return None,
            };
            (scale > 0.0 && scale.is_finite()).then_some(scale)
        },
        "a number above 0 that a float holds, such as `1.5`",
    )
    .unwrap_or_else(|argument| {
        unread.push(argument);
        None
    })
    .unwrap_or(1.0)
}

/// Each unread argument as its `W_IGNORED_ARGUMENT`, worded by `consequence`.
pub(super) fn report_unread(
    unread: Vec<UnreadArgument>,
    diagnostics: &mut Vec<Diagnostic>,
    consequence: impl Fn(&str) -> &'static str,
) {
    for argument in unread {
        let said = consequence(argument.key);
        diagnostics.push(argument.report(said));
    }
}

/// The `E_PARITY_UNSUPPORTED` on `member`, whose entity the target's edition lacks; `instead`
/// says what to write.
pub(super) fn diag_absent_entity(
    member: &Member,
    id: &str,
    absent: &AbsentEntity,
    instead: String,
) -> Diagnostic {
    let has = absent.declared_by;
    Diagnostic {
        code: DiagnosticCode::ParityUnsupported,
        span: member.span.clone(),
        primary: format!(
            "`{id}` is an entity only {} has, so `{}` cannot build it",
            has.title(),
            absent.registry,
        ),
        notes: vec![
            DiagnosticNote {
                span: None,
                message: absent.reason.clone(),
            },
            DiagnosticNote {
                span: None,
                message: instead,
            },
        ],
        data: Some(DiagnosticData::ParityUnsupported {
            id: id.to_owned(),
            registry: absent.registry.clone(),
            declared_by: has.as_str().to_owned(),
            reason: absent.reason.clone(),
        }),
    }
}
