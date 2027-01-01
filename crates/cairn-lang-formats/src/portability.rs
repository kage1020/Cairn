//! Per-edition palette-entry portability for `cairn info`, counted over the lowered IR a build
//! writes, one palette entry at a time. An id no version of the edition declares
//! is unsupported, unless a canonical token names it that some version writes under another
//! spelling (`spec/materials-themes` "Mappings across version and edition"), and is answered by
//! the pack's `absent` reason when it is the other edition's block. On Bedrock the rest go through
//! the `.mcstructure` writer's state translation at every version that writes them, a raw block
//! only under its own id, and are asked of the edition: a state some version maps is not
//! unsupported, and a loss at some version is a degradation. A loss that turns on the blocks
//! beside a cell, as a Bedrock chest half's pairing does, is the build's alone to report.

use std::borrow::Cow;

use cairn_lang_core::block_array::{BlockArrayIr, BlockState};
use cairn_lang_core::resolve::{DegradedEntry, DroppedIntent, UnsupportedEntry, UnsupportedReason};
use cairn_lang_core::suggest::nearest_namespaced_id;

use thiserror::Error;

use crate::bedrock_state::{BedrockStateError, translate_states};
use crate::registry::{
    AbsentIndex, AliasIndex, BlocksIndex, Respelled, StateMapIndex, respelled_at, retired_spellings,
};

/// One edition's portability counts and the entries behind them. The fields are private so each
/// count always matches its list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PortabilityReport {
    counts: PortabilityCounts,
    degraded: Vec<DegradedEntry>,
    unsupported: Vec<UnsupportedEntry>,
}

/// Both of a [`PortabilityReport`]'s lists, moved out together.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PortabilityEntries {
    /// The entries [`PortabilityCounts::degraded`] counts, in palette order.
    pub degraded: Vec<DegradedEntry>,
    /// The entries [`PortabilityCounts::unsupported`] counts, in palette order.
    pub unsupported: Vec<UnsupportedEntry>,
}

/// Palette-entry counts per portability category.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PortabilityCounts {
    /// Entries that translate losslessly.
    pub portable: u32,
    /// Entries some version's state translation drops a state of; a chest half standing single on
    /// Bedrock, which turns on its neighbours, is the build's `W_INTENT_DEGRADED` alone.
    pub degraded: u32,
    /// Entries the edition cannot represent: an undeclared block, or states with no mapping.
    pub unsupported: u32,
}

/// A palette carrying blockstates the registry pack should have refused, with every such entry.
#[derive(Debug, Error)]
#[error(
    "the palette carries blockstates the registry pack was expected to refuse ({} of them)",
    .leaks.len()
)]
pub struct InvalidPalette {
    leaks: Vec<BedrockStateError>,
}

impl InvalidPalette {
    /// The refusals, in palette order.
    #[must_use]
    pub fn leaks(&self) -> &[BedrockStateError] {
        &self.leaks
    }
}

impl PortabilityReport {
    /// How many entries fall in each category.
    #[must_use]
    pub fn counts(&self) -> PortabilityCounts {
        self.counts
    }

    /// The entries [`PortabilityCounts::unsupported`] counts, in palette order.
    #[must_use]
    pub fn unsupported(&self) -> &[UnsupportedEntry] {
        &self.unsupported
    }

    /// The entries [`PortabilityCounts::degraded`] counts, in palette order.
    #[must_use]
    pub fn degraded(&self) -> &[DegradedEntry] {
        &self.degraded
    }

    /// Both lists, moved out; read [`Self::counts`] first.
    #[must_use]
    pub fn into_entries(self) -> PortabilityEntries {
        PortabilityEntries {
            degraded: self.degraded,
            unsupported: self.unsupported,
        }
    }

    fn count_portable(&mut self) {
        self.counts.portable = self.counts.portable.saturating_add(1);
    }

    fn push_degraded(&mut self, entry: DegradedEntry) {
        self.counts.degraded = self.counts.degraded.saturating_add(1);
        self.degraded.push(entry);
    }

    fn push_unsupported(&mut self, entry: UnsupportedEntry) {
        self.counts.unsupported = self.counts.unsupported.saturating_add(1);
        self.unsupported.push(entry);
    }
}

impl PortabilityCounts {
    /// Every palette entry counted, all but `minecraft:air` and structure voids.
    #[must_use]
    pub fn total(self) -> u32 {
        self.portable
            .saturating_add(self.degraded)
            .saturating_add(self.unsupported)
    }
}

/// Java's report: as the base edition, every entry its tables declare is portable; an entry they
/// refute is answered with the Java blocks `bedrock_states`, the Bedrock state maps, write as it.
#[must_use]
pub fn portability_for_java(
    ir: &BlockArrayIr,
    blocks: &BlocksIndex,
    aliases: &AliasIndex,
    absent: &AbsentIndex,
    bedrock_states: Option<&StateMapIndex>,
) -> PortabilityReport {
    let mut report = PortabilityReport::default();
    for entry in counted_states(ir) {
        if absent_from_edition(blocks, entry) {
            let mapped: Vec<BlockState> = bedrock_states
                .map_or_else(Vec::new, |maps| {
                    maps.written_as(&entry.id, &entry.properties)
                })
                .into_iter()
                .filter(|block| declares_with_states(blocks, block))
                .collect();
            report.push_unsupported(absent_entry(blocks, aliases, absent, entry, &mapped, &[]));
            continue;
        }
        report.count_portable();
    }
    report
}

/// Bedrock's report, each entry classified by [`translate_states`] at every version that writes
/// it, under its own id or, for a canonical token, the one the version writes it as; without
/// `states`, no entry has a form.
///
/// # Errors
///
/// [`InvalidPalette`] naming every entry whose blockstate a validated pack could not produce.
pub fn portability_for_bedrock(
    ir: &BlockArrayIr,
    blocks: &BlocksIndex,
    aliases: &AliasIndex,
    absent: &AbsentIndex,
    states: Option<&StateMapIndex>,
) -> Result<PortabilityReport, InvalidPalette> {
    let mut report = PortabilityReport::default();
    let mut leaks = Vec::new();
    for PaletteEntry {
        state: entry,
        derived,
        raw,
    } in palette_entries(ir)
    {
        let respelled = |version: &str| {
            (!raw)
                .then(|| respelled_at(blocks, aliases, states, version, &entry.id))
                .flatten()
        };
        if absent_from_edition(blocks, entry)
            && !blocks
                .versions()
                .any(|version| respelled(version).is_some())
        {
            let mapped: Vec<BlockState> = states
                .into_iter()
                .filter_map(|maps| {
                    maps.versions()
                        .rev()
                        .find_map(|version| maps.at(version)?.spelled_for(entry))
                })
                .collect();
            let shared = written_with_others(states, blocks, &entry.id);
            report.push_unsupported(absent_entry(
                blocks, aliases, absent, entry, &mapped, &shared,
            ));
            continue;
        }
        let mut written = false;
        let mut dropped: Vec<DroppedIntent> = Vec::new();
        let mut unmapped: Option<String> = None;
        let mut leaked: Option<BedrockStateError> = None;
        for version in blocks.versions() {
            let (Some(ids), Some(map)) = (
                blocks.ids_for(version),
                states.and_then(|states| states.at(version)),
            ) else {
                continue;
            };
            let spelled = match respelled(version) {
                Some(Respelled::Renamed(spelling) | Respelled::Displaced(spelling)) => {
                    Cow::Owned(BlockState {
                        id: spelling.to_owned(),
                        properties: entry.properties.clone(),
                    })
                }
                Some(Respelled::Apart) => Cow::Borrowed(entry),
                None if ids.binary_search(&entry.id).is_ok() => Cow::Borrowed(entry),
                None => continue,
            };
            // No wildcard arm: a new refusal must be classified here.
            match translate_states(&map, &spelled, derived) {
                Ok(translated) => {
                    written = true;
                    for intent in translated.degraded {
                        merge_dropped(&mut dropped, intent);
                    }
                }
                Err(BedrockStateError::Unmapped { reason, .. }) => unmapped = Some(reason),
                Err(
                    err @ (BedrockStateError::UnknownProperty { .. }
                    | BedrockStateError::UnknownValue { .. }),
                ) => leaked = Some(err),
            }
        }
        match (written, leaked, unmapped) {
            // At any version: a validated pack that writes the entry elsewhere still let it leak.
            (_, Some(leak), _) => leaks.push(leak),
            (true, None, _) if dropped.is_empty() => report.count_portable(),
            (true, None, _) => report.push_degraded(DegradedEntry {
                id: entry.id.clone(),
                states: entry.properties_text(),
                dropped,
            }),
            (false, None, detail) => report.push_unsupported(UnsupportedEntry {
                id: entry.id.clone(),
                states: entry.properties_text(),
                reason: UnsupportedReason::StatesUnmapped {
                    detail: detail.unwrap_or_else(|| {
                        "no version that writes the block carries a state map".to_owned()
                    }),
                },
            }),
        }
    }
    if leaks.is_empty() {
        Ok(report)
    } else {
        Err(InvalidPalette { leaks })
    }
}

/// The blocks the newest version whose state map writes `id` only together with other blocks
/// writes it as, each one some version of the edition declares; empty when no version's map does.
fn written_with_others<'s>(
    states: Option<&'s StateMapIndex>,
    blocks: &BlocksIndex,
    id: &str,
) -> Vec<&'s str> {
    states
        .and_then(|maps| {
            maps.versions().rev().find_map(|version| {
                let written = maps.at(version)?.written_with_others(id);
                (!written.is_empty()).then_some(written)
            })
        })
        .unwrap_or_default()
        .into_iter()
        .filter(|block| blocks.declared_by_some_version(block) == Some(true))
        .collect()
}

/// Adds `intent`, lost at one version, to the list: its version joins the same loss at earlier
/// versions, whose reason the one Java block's `sensitivity` row already gave.
fn merge_dropped(dropped: &mut Vec<DroppedIntent>, intent: DroppedIntent) {
    match dropped
        .iter_mut()
        .find(|seen| seen.key == intent.key && seen.value == intent.value)
    {
        Some(seen) => seen.mc_versions.extend(intent.mc_versions),
        None => dropped.push(intent),
    }
}

/// The entry for a block the tables refute: the pack's reason when the block is the other
/// edition's, or else the edition-wide aliases or the successors of a retired id, the `mapped`
/// blocks of the state map and those it writes the block as together with others, `shared`, and
/// with no word from any table, the nearest id, as `E_UNKNOWN_ID` would offer them.
fn absent_entry(
    blocks: &BlocksIndex,
    aliases: &AliasIndex,
    absent: &AbsentIndex,
    state: &BlockState,
    mapped: &[BlockState],
    shared: &[&str],
) -> UnsupportedEntry {
    let retired = retired_spellings(&state.id);
    let reason = match absent.reason_for(&state.id) {
        Some(detail) => UnsupportedReason::NoCounterpart {
            detail: detail.to_owned(),
        },
        None => UnsupportedReason::AbsentFromEdition {
            suggestion: (mapped.is_empty() && shared.is_empty() && retired.is_none())
                .then(|| nearest_namespaced_id(&state.id, blocks.declared_ids()))
                .flatten(),
            aliases: retired
                .as_deref()
                .unwrap_or_else(|| aliases.spellings_of(&state.id))
                .iter()
                .filter(|spelling| {
                    blocks.declared_by_some_version(spelling) == Some(true)
                        && !shared.contains(&spelling.as_str())
                })
                .cloned()
                .collect(),
            mapped: mapped.iter().map(BlockState::literal).collect(),
            shared: shared.iter().map(|&block| block.to_owned()).collect(),
        },
    };
    UnsupportedEntry {
        id: state.id.clone(),
        states: state.properties_text(),
        reason,
    }
}

/// One palette entry of a structure, neither `minecraft:air` nor a structure void, as portability
/// weighs it.
struct PaletteEntry<'a> {
    state: &'a BlockState,
    /// The keys the structure's array says the lowering derived for it.
    derived: &'a [String],
    /// Whether a raw member wrote it, naming the id it writes rather than a canonical token's.
    raw: bool,
}

/// Every palette entry but `minecraft:air` and structure voids across the IR's structures,
/// walkways included.
fn counted_states(ir: &BlockArrayIr) -> impl Iterator<Item = &BlockState> {
    palette_entries(ir).map(|entry| entry.state)
}

/// Each palette entry but `minecraft:air` and structure voids across the IR's structures, walkways
/// included.
fn palette_entries(ir: &BlockArrayIr) -> impl Iterator<Item = PaletteEntry<'_>> {
    ir.structures
        .iter()
        .flat_map(|(scope, ba)| {
            let raw: Vec<&BlockState> = ir
                .members
                .get(scope)
                .into_iter()
                .flatten()
                .filter(|member| member.is_raw())
                .flat_map(|member| member.resolved_state.iter().map(|block| &block.state))
                .collect();
            ba.palette
                .entries
                .iter()
                .enumerate()
                .map(move |(slot, state)| PaletteEntry {
                    state,
                    derived: ba.derived.get(slot).map_or(&[][..], Vec::as_slice),
                    raw: raw.contains(&state),
                })
        })
        .filter(|entry| !is_palette_air(entry.state) && !entry.state.is_structure_void())
}

/// Whether the tables prove no version has this block; a pack without tables proves nothing.
fn absent_from_edition(blocks: &BlocksIndex, state: &BlockState) -> bool {
    blocks.declared_by_some_version(&state.id) == Some(false)
}

/// Whether some version declares `block`'s id and, where it records the id's states, takes its.
fn declares_with_states(blocks: &BlocksIndex, block: &BlockState) -> bool {
    blocks.versions().any(|version| {
        blocks
            .ids_for(version)
            .is_some_and(|ids| ids.binary_search(&block.id).is_ok())
            && blocks.states_of(version, &block.id).is_none_or(|states| {
                block.properties.iter().all(|(key, value)| {
                    states
                        .domain(key)
                        .is_some_and(|held| held.iter().any(|one| one.to_string() == *value))
                })
            })
    })
}

/// Whether `state` is the air every palette starts with; cave and void air are there only where
/// the source names them, and an edition may lack them.
fn is_palette_air(state: &BlockState) -> bool {
    state.id == BlockState::AIR_ID
}
