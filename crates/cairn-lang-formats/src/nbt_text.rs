//! An `nbt={...}` compound a line writes, as the tags a writer saves it as (`spec/entities` "Two
//! tiers"): typed as SNBT reads it, and put over what the writer builds, key by key.

use std::fmt::Write as _;

use cairn_lang_core::block_array::{
    BlockEntityData, Entity, EntityData, Item, Kept, OverlongString, Trade,
};
use cairn_lang_core::lex::{NbtCompound, NbtValue, parse_compound};
use cairn_lang_nbt::tag::{Compound, List, Tag};
use cairn_lang_nbt::{NbtIoError, check_bedrock_string, check_java_string};

/// The tags of `text`, a compound as a line's `nbt=` writes it; `None` for text the lexer refuses.
pub(crate) fn compound_of(text: &str) -> Option<Compound> {
    parse_compound(text).map(|compound| tags_of(&compound))
}

fn tags_of(compound: &NbtCompound) -> Compound {
    let mut tags = Compound::new();
    for (key, value) in &compound.entries {
        tags.insert(key.clone(), tag_of(value));
    }
    tags
}

fn tag_of(value: &NbtValue) -> Tag {
    match value {
        NbtValue::Byte(value) => Tag::Byte(*value),
        NbtValue::Short(value) => Tag::Short(*value),
        NbtValue::Int(value) => Tag::Int(*value),
        NbtValue::Long(value) => Tag::Long(*value),
        NbtValue::Float(value) => Tag::Float(*value),
        NbtValue::Double(value) => Tag::Double(*value),
        NbtValue::String(value) => Tag::String(value.clone()),
        NbtValue::List(items) => {
            let items: Vec<Tag> = items.iter().map(tag_of).collect();
            // The lexer holds a list to one type, so its first item names it.
            let element_type_id = items.first().map_or(0, Tag::type_id);
            Tag::List(List::of_tags(element_type_id, items))
        }
        NbtValue::Compound(compound) => Tag::Compound(tags_of(compound)),
        NbtValue::ByteArray(values) => Tag::ByteArray(values.clone()),
        NbtValue::IntArray(values) => Tag::IntArray(values.clone()),
        NbtValue::LongArray(values) => Tag::LongArray(values.clone()),
    }
}

/// `base` with each entry of `written` put over it, in place of an entry of its key.
pub(crate) fn put_over(base: &mut Compound, written: Compound) {
    for (key, value) in written.entries {
        base.insert(key, value);
    }
}

/// The first `DataVersion` that saves text, a sign's messages among it, as text components,
/// 1.21.5's.
pub(crate) const TEXT_COMPONENTS_FROM: i32 = 4325;

/// `text` as `data_version` saves a text component: a plain string, a JSON one before 1.21.5.
pub(crate) fn text_component(text: &str, data_version: i32) -> String {
    if data_version >= TEXT_COMPONENTS_FROM {
        text.to_owned()
    } else {
        json_string(text)
    }
}

/// `text` as a JSON string.
fn json_string(text: &str) -> String {
    let mut json = String::with_capacity(text.len() + 2);
    json.push('"');
    for c in text.chars() {
        match c {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            c if u32::from(c) < 0x20 => {
                write!(json, "\\u{:04x}", u32::from(c)).expect("a `String` takes any write");
            }
            c => json.push(c),
        }
    }
    json.push('"');
    json
}

/// How an edition's writer checks a string it is about to write.
pub(crate) type StringCheck = fn(&str) -> Result<(), NbtIoError>;

/// The first string of `compound`, a key or a value at any depth, that `check` refuses, with its
/// refusal.
pub(crate) fn first_unencodable(
    compound: &Compound,
    check: StringCheck,
) -> Option<(String, NbtIoError)> {
    compound.entries.iter().find_map(|(key, value)| {
        check(key)
            .err()
            .map(|refusal| (key.clone(), refusal))
            .or_else(|| unencodable_in(value, check))
    })
}

fn unencodable_in(tag: &Tag, check: StringCheck) -> Option<(String, NbtIoError)> {
    match tag {
        Tag::String(text) => check(text).err().map(|refusal| (text.clone(), refusal)),
        Tag::List(list) => list
            .items
            .iter()
            .find_map(|item| unencodable_in(item, check)),
        Tag::Compound(compound) => first_unencodable(compound, check),
        _ => None,
    }
}

/// The target a string is measured for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Saving {
    /// Java, stamped with this `DataVersion`.
    Java(i32),
    /// Bedrock.
    Bedrock,
}

/// The first string of `kept` that a line of a source spells and `saving`'s encoder refuses as too
/// long.
pub(crate) fn overlong_string(kept: Kept<'_>, saving: Saving) -> Option<OverlongString> {
    match kept {
        Kept::BlockEntity(BlockEntityData::Sign { front, back }) => {
            [front, back].into_iter().find_map(|face| match saving {
                Saving::Java(_) => face.lines().iter().find_map(|line| saving.text(line)),
                Saving::Bedrock => saving.text(&face.lines().join("\n")),
            })
        }
        Kept::BlockEntity(BlockEntityData::Nbt { compound }) => saving.compound(compound),
        Kept::BlockEntity(BlockEntityData::Fields { .. } | BlockEntityData::Bed { .. }) => None,
        Kept::Entity(entity) => saving.entity(entity),
        Kept::Trade(trade) => saving.trade(trade),
    }
}

impl Saving {
    fn check(self) -> StringCheck {
        match self {
            Self::Java(_) => check_java_string,
            Self::Bedrock => check_bedrock_string,
        }
    }

    /// `text` when it is too long, saved as it is.
    fn string(self, text: &str) -> Option<OverlongString> {
        overlong(text, &self.check()(text).err()?, false)
    }

    /// `text` when it is too long, saved as a text component.
    fn text(self, text: &str) -> Option<OverlongString> {
        match self {
            Self::Java(version) if version < TEXT_COMPONENTS_FROM => {
                let saved = text_component(text, version);
                overlong(text, &self.check()(&saved).err()?, true)
            }
            Self::Java(_) | Self::Bedrock => self.string(text),
        }
    }

    /// The first string too long in `text`, a compound as an `nbt=` writes it.
    fn compound(self, text: &str) -> Option<OverlongString> {
        let (string, refusal) = first_unencodable(&compound_of(text)?, self.check())?;
        overlong(&string, &refusal, false)
    }

    fn entity(self, entity: &Entity) -> Option<OverlongString> {
        // Bedrock also saves the id with a sign before it, in the entity's `definitions`.
        let id = match self {
            Self::Java(_) => self.string(&entity.id),
            Self::Bedrock => self.check()(&format!("+{}", entity.id))
                .err()
                .and_then(|refusal| overlong(&entity.id, &refusal, false)),
        };
        id.or_else(|| match &entity.data {
            EntityData::TextDisplay { lines, .. } => self.text(&lines.join("\n")),
            EntityData::ItemFrame { item, .. } => item.as_ref().and_then(|item| self.item(item)),
            EntityData::ItemDisplay { item, .. } => self.item(item),
            EntityData::Painting { .. }
            | EntityData::ArmorStand { .. }
            | EntityData::Villager { .. }
            | EntityData::BlockDisplay { .. }
            | EntityData::Spawn { .. } => None,
        })
        .or_else(|| self.compound(entity.nbt.as_deref()?))
    }

    fn trade(self, trade: &Trade) -> Option<OverlongString> {
        [&trade.buy, &trade.sell]
            .into_iter()
            .find_map(|item| self.item(item))
    }

    fn item(self, item: &Item) -> Option<OverlongString> {
        let enchantment = item.enchantment.as_ref().map(|enchantment| &enchantment.id);
        [Some(&item.id), enchantment]
            .into_iter()
            .flatten()
            .find_map(|id| self.string(id))
    }
}

/// `refusal` of `text` as lowering reports a string too long; `None` for any other refusal.
fn overlong(text: &str, refusal: &NbtIoError, as_json: bool) -> Option<OverlongString> {
    let NbtIoError::StringTooLong { len, encoding } = refusal else {
        return None;
    };
    Some(OverlongString {
        text: text.to_owned(),
        bytes: *len,
        encoding,
        as_json,
    })
}
