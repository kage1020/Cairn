//! Standing an `armor_stand`, a `villager` or a `spawn` entity on its cell's floor, and offering
//! a `trade` from a villager (`spec/entities` "Standing entities").

use crate::ast::ValueKind;
use crate::diagnostic::{Diagnostic, DiagnosticCode, DiagnosticNote};
use crate::ids::shown_text;
use crate::intent::Member;
use crate::suggest::{did_you_mean, nearest_match};

use crate::block_array::args::{UnreadArgument, diag_invalid_member, read_or_ignore};
use crate::block_array::material::{AbsentEntity, TargetRegistry};
use crate::block_array::{
    Compass, Enchantment, EntityData, Item, Profession, StackCount, Trade, VillagerLevel,
};

use super::canvas::MemberCanvas;
use super::display::DISPLAY_INSTEAD;
use super::entity::{
    AN_ID, Hold, diag_absent_entity, facing_left, id_value, place, place_one, report_unread,
    standing_point,
};
use super::fixture::{Fixture, Refusal};
use super::members::StructCtx;

/// How an armor stand's findings name it.
const ARMOR_STAND: Fixture = Fixture {
    keyword: "armor_stand",
    noun: "armor stand",
};

/// How a villager's findings name it.
const VILLAGER: Fixture = Fixture {
    keyword: "villager",
    noun: "villager",
};

/// How a spawned entity's findings name it.
const SPAWN: Fixture = Fixture {
    keyword: "spawn",
    noun: "entity",
};

/// What becomes of an unread argument of an entity that is not built.
const NOT_BUILT: &str = "this entity is not built either way — see the finding on the same line";

/// Stand an `armor_stand` on its cell's floor.
pub(super) fn fill_armor_stand(
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    stand(
        ARMOR_STAND,
        member,
        y_offset,
        ctx,
        canvas,
        diagnostics,
        |_| {
            Ok(("minecraft:armor_stand".to_owned(), |facing| {
                EntityData::ArmorStand { facing }
            }))
        },
    );
}

/// Stand a `villager` of its `profession=` and `level=` on its cell's floor.
pub(super) fn fill_villager(
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    stand(
        VILLAGER,
        member,
        y_offset,
        ctx,
        canvas,
        diagnostics,
        |member| {
            let profession = word_of(member, "profession", Profession::ALL, Profession::as_str)?
                .unwrap_or(Profession::None);
            let level = word_of(member, "level", VillagerLevel::ALL, VillagerLevel::as_str)?
                .unwrap_or(VillagerLevel::Novice);
            Ok(("minecraft:villager".to_owned(), move |facing| {
                EntityData::Villager {
                    facing,
                    profession,
                    level,
                    trades: Vec::new(),
                }
            }))
        },
    );
}

/// Stand the entity a `spawn` names by its `type=` on its cell's floor.
pub(super) fn fill_spawn(
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    stand(
        SPAWN,
        member,
        y_offset,
        ctx,
        canvas,
        diagnostics,
        |member| {
            let written = member.written("type");
            let Some(id) = written.and_then(|raw| id_value(&raw.value.kind, ctx.registry)) else {
                return Err(Box::new(diag_invalid_member(
                    member,
                    match written {
                        None => {
                            "spawn has no `type=`, so nothing says which entity it places".into()
                        }
                        Some(raw) => format!(
                            "spawn `type=` must be an entity id in lower case, not {}",
                            raw.value.describe()
                        ),
                    },
                    vec!["write `type=` with the entity's id, such as `type=cat`".into()],
                )));
            };
            match ctx
                .registry
                .and_then(|registry| registry.absent_entity(&id))
            {
                Some(absent) => Err(Box::new(diag_absent_spawn(member, &id, &absent))),
                None => Ok((id, |facing| EntityData::Spawn { facing })),
            }
        },
    );
}

/// The `E_PARITY_UNSUPPORTED` on a `spawn` whose `type=` names `id`, an entity the target's
/// edition lacks.
fn diag_absent_spawn(member: &Member, id: &str, absent: &AbsentEntity) -> Diagnostic {
    let has = absent.declared_by;
    let guard = format!("`@edition {}`", has.as_str());
    let hold = match member.edition_guard {
        Some(lacks) => format!(
            "move the line from under `@edition {}` to under {guard}",
            lacks.as_str()
        ),
        None => format!("hold the line under {guard}"),
    };
    let mut finding = diag_absent_entity(member, id, absent, DISPLAY_INSTEAD.to_owned());
    finding.notes.push(DiagnosticNote {
        span: None,
        message: format!(
            "or, since a `spawn` is the escape hatch, {hold}, so that only {}'s build places it",
            has.title(),
        ),
    });
    finding
}

/// Place a standing entity, `kind` reading its id and what it holds off its line.
fn stand<D: FnOnce(Compass) -> EntityData>(
    fixture: Fixture,
    member: &Member,
    y_offset: u32,
    ctx: &StructCtx<'_>,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    kind: impl FnOnce(&Member) -> Result<(String, D), Refusal>,
) {
    let mut unread = Vec::new();
    let built = kind(member).and_then(|(id, data)| {
        let placed = place(fixture, Hold::Stands, member, y_offset, ctx, &mut unread)?;
        Ok((id, data, placed))
    });
    let built = match built {
        Ok((id, data, placed)) => {
            let pos = standing_point(placed.cell);
            place_one(
                member,
                canvas,
                placed,
                &id,
                pos,
                data(placed.compass()),
                &mut unread,
            );
            Some(placed)
        }
        Err(refusal) => {
            diagnostics.push(*refusal);
            None
        }
    };
    report_unread(unread, diagnostics, |key| match (built, key) {
        (None, _) => NOT_BUILT,
        (Some(placed), "facing") => facing_left(&placed),
        (Some(_), _) => "it is placed without it",
    });
}

/// The one of `all` that `key=` names by its `name`, `None` when the line writes none, or the
/// refusal of any other value.
fn word_of<T: Copy>(
    member: &Member,
    key: &str,
    all: &[T],
    name: fn(T) -> &'static str,
) -> Result<Option<T>, Refusal> {
    let Some(raw) = member.written(key) else {
        return Ok(None);
    };
    let written = match &raw.value.kind {
        ValueKind::Ident(word) => Some(word.as_str()),
        _ => None,
    };
    if let Some(found) = all
        .iter()
        .copied()
        .find(|known| Some(name(*known)) == written)
    {
        return Ok(Some(found));
    }
    let words: Vec<&str> = all.iter().map(|known| name(*known)).collect();
    let mut notes = vec![format!("`{key}=` takes {}", words.join(", "))];
    if let Some(word) = written {
        notes.extend(
            nearest_match(word, words.iter().copied())
                .map(|near| did_you_mean(&format!("{key}={near}"))),
        );
    }
    let keyword = member.role.keyword();
    let primary = match written {
        Some(word) => format!("unknown {keyword} `{key}={word}`"),
        None => format!(
            "{keyword} `{key}=` must be a word, not {}",
            raw.value.describe()
        ),
    };
    Err(Box::new(diag_invalid_member(member, primary, notes)))
}

/// Offer a `trade` from the villager its `villager=` names.
pub(super) fn fill_trade(
    member: &Member,
    ctx: &StructCtx<'_>,
    canvas: &mut MemberCanvas<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut unread = Vec::new();
    match read_trade(member, ctx, &mut unread, diagnostics) {
        Ok((villager, trade)) => canvas.offer_trade(villager, trade),
        Err(refusal) => diagnostics.push(*refusal),
    }
    report_unread(unread, diagnostics, |key| match key {
        "count" => "the trade buys one",
        "sell_count" => "the trade sells one",
        "enchant" => "the item it sells carries no enchantment",
        _ => "the enchantment is level 1",
    });
}

/// The line its `villager=` names and the trade, or the refusal of a trade no villager offers.
fn read_trade(
    member: &Member,
    ctx: &StructCtx<'_>,
    unread: &mut Vec<UnreadArgument>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<(usize, Trade), Refusal> {
    let villager = match member.written("villager").map(|raw| &raw.value.kind) {
        Some(ValueKind::Ident(name)) => name.as_str(),
        written => {
            return Err(Box::new(diag_invalid_member(
                member,
                match written {
                    None => "trade has no `villager=`, so no villager offers it".into(),
                    Some(_) => "trade `villager=` must be the `id=` of a villager".into(),
                },
                vec!["write `villager=` with the `id=` of a `villager` of this body".into()],
            )));
        }
    };
    let ids: Vec<&str> = ctx
        .villagers
        .iter()
        .filter_map(|villager| villager.id.as_deref())
        .collect();
    let Some(offered_by) = ctx
        .villagers
        .iter()
        .find(|known| known.id.as_deref() == Some(villager))
    else {
        let mut notes: Vec<String> = nearest_match(villager, ids.iter().copied())
            .map(|near| did_you_mean(&format!("villager={}", shown_text(near))))
            .into_iter()
            .collect();
        notes.push(if ctx.villagers.is_empty() {
            format!("this body places no villager: write a `villager id={villager}` line in it")
        } else if ids.is_empty() {
            format!(
                "no villager of this body has an `id=`: give the one that trades `id={villager}`"
            )
        } else {
            let shown: Vec<String> = ids.iter().map(|id| shown_text(id)).collect();
            format!("this body's villagers are {}", shown.join(", "))
        });
        return Err(Box::new(diag_invalid_member(
            member,
            format!("trade `villager={villager}`: no villager of this body has `id={villager}`"),
            notes,
        )));
    };
    let buy = traded(member, "buy", ctx.registry)?;
    let sell = traded(member, "sell", ctx.registry)?;
    let buy_count = count_of(member, "count", unread);
    let sell_count = count_of(member, "sell_count", unread);
    Ok((
        offered_by.span.start,
        Trade {
            buy: Item {
                id: buy,
                count: buy_count,
                enchantment: None,
            },
            sell: Item {
                id: sell,
                count: sell_count,
                enchantment: enchantment_of(member, ctx.registry, unread, diagnostics),
            },
        },
    ))
}

/// The item a trade's `key=` names, or the refusal of a line that names none.
fn traded(
    member: &Member,
    key: &'static str,
    registry: Option<&dyn TargetRegistry>,
) -> Result<String, Refusal> {
    match member.written(key) {
        Some(raw) => id_value(&raw.value.kind, registry).ok_or_else(|| {
            Box::new(diag_invalid_member(
                member,
                format!(
                    "trade `{key}=` must be {AN_ID}, not {}",
                    raw.value.describe()
                ),
                vec![format!("write `{key}=` with the item's id")],
            ))
        }),
        None => Err(Box::new(diag_invalid_member(
            member,
            format!("trade has no `{key}=`, so nothing says what it {key}s"),
            vec![format!(
                "write `{key}=` with the item's id, such as `{key}=emerald`"
            )],
        ))),
    }
}

/// How many items a trade's `key=` counts, 1 when it writes none; another value joins `unread`.
fn count_of(member: &Member, key: &'static str, unread: &mut Vec<UnreadArgument>) -> StackCount {
    read_or_ignore(
        member,
        key,
        |kind| match kind {
            ValueKind::Int(count) => StackCount::new(*count),
            _ => None,
        },
        "a whole number from 1 to 64",
    )
    .unwrap_or_else(|argument| {
        unread.push(argument);
        None
    })
    .unwrap_or(StackCount::ONE)
}

/// The enchantment a trade's `enchant=` and `enchant_level=` put on the item it sells.
fn enchantment_of(
    member: &Member,
    registry: Option<&dyn TargetRegistry>,
    unread: &mut Vec<UnreadArgument>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<Enchantment> {
    let enchant = read_or_ignore(member, "enchant", |kind| id_value(kind, registry), AN_ID)
        .unwrap_or_else(|argument| {
            unread.push(argument);
            None
        });
    let level = read_or_ignore(
        member,
        "enchant_level",
        |kind| match kind {
            ValueKind::Int(level) => u8::try_from(*level).ok().filter(|level| *level >= 1),
            _ => None,
        },
        "a whole number from 1 to 255",
    )
    .unwrap_or_else(|argument| {
        unread.push(argument);
        None
    });
    if enchant.is_none()
        && level.is_some()
        && let Some(raw) = member.written("enchant_level")
    {
        diagnostics.push(Diagnostic {
            code: DiagnosticCode::IgnoredArgument,
            span: raw.span.clone(),
            primary: "trade `enchant_level=` is the level of an enchantment, and the line writes \
                      no `enchant=`"
                .into(),
            notes: vec![DiagnosticNote {
                span: None,
                message: "write `enchant=` with the enchantment's id, or drop `enchant_level=`; \
                          the item it sells carries no enchantment"
                    .into(),
            }],
            data: None,
        });
    }
    enchant.map(|id| Enchantment {
        id,
        level: level.unwrap_or(1),
    })
}
