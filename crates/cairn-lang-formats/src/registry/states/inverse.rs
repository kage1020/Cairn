//! The canonical state a Bedrock `block_palette` entry reads as at one version: a state of a Java
//! block mapped onto its id whose form there is the entry, checked by resolving it.

use cairn_lang_core::block_array::BlockState;
use indexmap::IndexMap;

use super::{
    BedrockForm, Family, Rule, StateRefusal, Unresolved, VersionStates, WATER_LAYER_STATE,
};
use crate::registry::blocks::StateValue;

/// The most combinations of the values its states read that a family is searched over.
pub(crate) const MOST_COMBINATIONS: usize = 1 << 16;

/// The most properties a line leaves out whose every set is tried as the needed ones; past it, the
/// first `1 << MOST_SEARCHED` sets are, then all of them (`spec/ecosystem-interop` "What an import
/// writes").
const MOST_SEARCHED: usize = 12;

/// How a source spells a Bedrock block at one version, as [`VersionStates::canonical_spelling`]
/// finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanonicalSpelling {
    /// The state, with every property of its Java block.
    pub state: BlockState,
    /// The value the map takes for a property a line leaves out, which a needed one left out does
    /// not get.
    pub defaults: IndexMap<String, String>,
    /// The properties no Bedrock state reads, which the entry is written the same at any value.
    pub unread: Vec<String>,
    /// The properties a line writes even at their default, since a line that leaves one out is not
    /// built as this block, as bare `redstone_torch` is a standing torch: the fewest that build it,
    /// the first in the block's order among as few, or past the sets searched every one left out.
    pub needed: Vec<String>,
    /// Whether the state is written with the water layer.
    pub waterlogged: bool,
}

/// Why [`VersionStates::canonical_spelling`] finds no canonical state for a Bedrock entry.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoCanonicalSpelling {
    /// No state of a Java block mapped onto the id is written as the entry by a line spelled with
    /// an id the target declares, nor, with none mapped, is the id alone.
    NoState,
    /// The values a Java block mapped onto the id reads its Bedrock states from take more
    /// combinations than are searched, so whether one of its states is the entry is not known.
    Unsearched {
        /// The Java block.
        java: String,
    },
    /// The target declares none of the ids that would spell the entry: those of a Java block mapped
    /// onto the id with a state whose Bedrock states are the entry's, or, with none mapped, the id.
    Undeclared {
        /// One or two ids, a mapped Java block's before the entry's own.
        ids: Vec<String>,
    },
    /// A state of `java`, a Java block mapped onto the id, has the entry's Bedrock states, but the
    /// target does not declare `java`, and `line`, that state spelled with the entry's id, is not
    /// written as the entry.
    JavaUndeclared {
        /// The Java block.
        java: String,
        /// The state, with every property of `java`, spelled with the entry's id.
        line: Box<BlockState>,
        /// The entry `line` is written as instead, or why the map refuses it.
        written: Box<Result<BedrockForm, StateRefusal>>,
    },
    /// The map refuses the id alone, which no Java block is mapped onto.
    Refused(StateRefusal),
}

impl VersionStates<'_> {
    /// The canonical state that writes the Bedrock block `id` with `states` here, its
    /// `waterlogged` set by `water` where its block has one, spelled with an id `declares` takes:
    /// of the states the map writes so, the one with the fewest properties off their default.
    ///
    /// # Errors
    ///
    /// [`NoCanonicalSpelling`] when there is none, with why.
    pub fn canonical_spelling(
        &self,
        id: &str,
        states: &[(String, StateValue)],
        water: bool,
        declares: impl Fn(&str) -> bool,
    ) -> Result<CanonicalSpelling, NoCanonicalSpelling> {
        let Some(forms) = self.map.onto.get(id) else {
            return self.spelled_alone(id, states, declares);
        };
        let mut found: Vec<(usize, &str, &Family, IndexMap<String, String>)> = Vec::new();
        let mut unsearched = None;
        for (java, at) in forms {
            let family = self.family(*at);
            match closest(family, states, water) {
                Nearest::Found(off, full) => found.push((off, java.as_str(), family, full)),
                Nearest::Unsearched => {
                    unsearched.get_or_insert_with(|| java.clone());
                }
                Nearest::NoState => {}
            }
        }
        found.sort_by_key(|(off, ..)| *off);
        // Why the nearest state found is not written, which outweighs a family not searched.
        let mut declined = None;
        // With the water layer it is written with, when `line` is written as the entry.
        let written_as = |line: &BlockState| {
            let form = self.resolve_here(line).ok()?;
            (form.id == id && same(&form.states, states)).then_some(form.waterlogged)
        };
        let line = |spelled: &str, properties: IndexMap<String, String>| BlockState {
            id: spelled.to_owned(),
            properties,
        };
        for (_, java, family, full) in found {
            let spelling: Vec<&str> = [java, id]
                .into_iter()
                .take(if java == id { 1 } else { 2 })
                .collect();
            let ids: Vec<&str> = spelling
                .iter()
                .copied()
                .filter(|spelled| declares(spelled))
                .collect();
            if ids.is_empty() {
                declined.get_or_insert_with(|| NoCanonicalSpelling::Undeclared {
                    ids: spelling.iter().map(|&s| s.to_owned()).collect(),
                });
                continue;
            }
            let unread = unread(family);
            let left_out: Vec<&String> = full
                .iter()
                .filter(|(key, value)| {
                    unread.contains(*key) || family.defaults.get(*key) == Some(*value)
                })
                .map(|(key, _)| key)
                .collect();
            let n = left_out.len();
            let restorations = subsets(n)
                .take(1 << MOST_SEARCHED)
                .chain((n > MOST_SEARCHED).then(|| (0..n).collect()));
            for restored in restorations {
                let needed: Vec<String> = restored.iter().map(|&i| left_out[i].clone()).collect();
                let properties: IndexMap<String, String> = full
                    .iter()
                    .filter(|(key, _)| !left_out.contains(key) || needed.contains(*key))
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect();
                for spelled in &ids {
                    let Some(waterlogged) = written_as(&line(spelled, properties.clone())) else {
                        continue;
                    };
                    return Ok(CanonicalSpelling {
                        state: line(spelled, full),
                        defaults: family.defaults.clone(),
                        unread,
                        needed,
                        waterlogged,
                    });
                }
            }
            if java != id && !ids.contains(&java) {
                let respelled = line(id, full);
                let written = Box::new(self.resolve_here(&respelled).map_err(Unresolved::here));
                declined.get_or_insert(NoCanonicalSpelling::JavaUndeclared {
                    java: java.to_owned(),
                    line: Box::new(respelled),
                    written,
                });
            }
        }
        Err(declined.unwrap_or_else(|| match unsearched {
            Some(java) => NoCanonicalSpelling::Unsearched { java },
            None => NoCanonicalSpelling::NoState,
        }))
    }

    /// The canonical state of the Bedrock block `id` with `states`, which no Java block is mapped
    /// onto: `id` alone, where `declares` takes it and the map writes it as the entry.
    fn spelled_alone(
        &self,
        id: &str,
        states: &[(String, StateValue)],
        declares: impl Fn(&str) -> bool,
    ) -> Result<CanonicalSpelling, NoCanonicalSpelling> {
        if !declares(id) {
            return Err(NoCanonicalSpelling::Undeclared {
                ids: vec![id.to_owned()],
            });
        }
        let bare = BlockState::bare(id);
        let form = self
            .resolve_here(&bare)
            .map_err(|unresolved| NoCanonicalSpelling::Refused(unresolved.here()))?;
        if form.id != id || !same(&form.states, states) {
            return Err(NoCanonicalSpelling::NoState);
        }
        Ok(CanonicalSpelling {
            state: bare,
            defaults: IndexMap::new(),
            unread: Vec::new(),
            needed: Vec::new(),
            waterlogged: form.waterlogged,
        })
    }
}

/// What [`closest`] finds of a family.
enum Nearest {
    /// The whole state nearest its defaults, with how many properties are off them.
    Found(usize, IndexMap<String, String>),
    /// No whole state.
    NoState,
    /// Not searched, its values taking more than [`MOST_COMBINATIONS`] combinations.
    Unsearched,
}

/// Of `family`'s whole states whose Bedrock states are `states`, the one with the fewest
/// properties off their default, with that count.
fn closest(family: &Family, states: &[(String, StateValue)], water: bool) -> Nearest {
    let mut base = nearest_held(family);
    if let Some(held) = family.java.get(WATER_LAYER_STATE) {
        let wanted = if water { "true" } else { "false" };
        if held.iter().any(|value| value == wanted) {
            base.insert(WATER_LAYER_STATE.to_owned(), wanted.to_owned());
        }
    }
    if family.states.len() != states.len() {
        return Nearest::NoState;
    }
    let mut all = Vec::with_capacity(states.len());
    for (name, rule) in &family.states {
        let Some((_, wanted)) = states.iter().find(|(state, _)| state == name) else {
            return Nearest::NoState;
        };
        all.push(Check { rule, wanted });
    }
    nearest(family, base, &all)
}

/// The Java properties of `family` that `given` fixes: `given` itself, when the family takes it, or
/// those its lookups of the Bedrock states `given` names give it by; `None` when the family writes
/// no state with them.
pub(super) fn java_states_of(
    family: &Family,
    given: &IndexMap<String, String>,
) -> Option<IndexMap<String, String>> {
    if family.takes(given) {
        return Some(given.clone());
    }
    let wanted: Vec<Check<'_>> = given
        .iter()
        .map(|(state, text)| {
            let (_, rule) = family.states.iter().find(|(name, _)| name == state)?;
            let wanted = rule.values().find(|value| value.is_spelled(text))?;
            Some(Check { rule, wanted })
        })
        .collect::<Option<_>>()?;
    let Nearest::Found(_, full) = nearest(family, nearest_held(family), &wanted) else {
        return None;
    };
    let is_fixed = |key: &String| {
        let held = &family.java[key];
        full[key] != family.defaults[key]
            || held.iter().any(|value| {
                let mut other = full.clone();
                other.insert(key.clone(), value.clone());
                wanted
                    .iter()
                    .any(|check| check.rule.value(&other) != Some(check.wanted))
            })
    };
    Some(
        full.iter()
            .filter(|(key, _)| is_fixed(key))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
    )
}

/// The whole state of `family` nearest its block's defaults: a property held only off its default,
/// as an unlit torch's `lit`, takes the first value held.
fn nearest_held(family: &Family) -> IndexMap<String, String> {
    family
        .java
        .iter()
        .map(|(key, held)| {
            let default = &family.defaults[key];
            let value = if held.contains(default) {
                default
            } else {
                &held[0]
            };
            (key.clone(), value.clone())
        })
        .collect()
}

/// Of `family`'s whole states that `wanted` holds of, the one with the fewest properties off their
/// default, with that count; a property no check of `wanted` reads is as in `base`.
fn nearest(family: &Family, base: IndexMap<String, String>, wanted: &[Check<'_>]) -> Nearest {
    let read = keys_read(family, |key| {
        wanted.iter().any(|check| check.rule.reads(key))
    });
    let mut checks: Vec<Vec<Check<'_>>> = vec![Vec::new(); read.len()];
    for check in wanted {
        match read.iter().position(|key| check.rule.reads(key)) {
            Some(first) => checks[first].push(*check),
            None if check.rule.value(&base) == Some(check.wanted) => {}
            None => return Nearest::NoState,
        }
    }
    let combinations = read
        .iter()
        .try_fold(1_usize, |n, key| n.checked_mul(family.java[*key].len()));
    if combinations.is_none_or(|n| n > MOST_COMBINATIONS) {
        return Nearest::Unsearched;
    }
    let mut search = Search {
        family,
        read: &read,
        checks: &checks,
        full: base,
        best: None,
    };
    search.set(read.len(), 0);
    search
        .best
        .map_or(Nearest::NoState, |(off, full)| Nearest::Found(off, full))
}

/// A search for a family's whole state nearest its defaults whose Bedrock states are given; among
/// as near, the first in a count whose first read property moves fastest.
struct Search<'a> {
    family: &'a Family,
    read: &'a [&'a str],
    /// Per read property, the lookups it is the first read of, checked once it is set.
    checks: &'a [Vec<Check<'a>>],
    full: IndexMap<String, String>,
    best: Option<(usize, IndexMap<String, String>)>,
}

/// A lookup of a family's Bedrock state, with the value it must give.
#[derive(Clone, Copy)]
struct Check<'a> {
    rule: &'a Rule,
    wanted: &'a StateValue,
}

impl Search<'_> {
    /// Set each read property below `left`, `off` of those above it off their default, keeping a
    /// whole state with fewer off than the best so far.
    fn set(&mut self, left: usize, off: usize) {
        if self.best.as_ref().is_some_and(|(least, _)| off >= *least) {
            return;
        }
        let Some(at) = left.checked_sub(1) else {
            self.best = Some((off, self.full.clone()));
            return;
        };
        let key = self.read[at];
        for value in &self.family.java[key] {
            self.full.insert(key.to_owned(), value.clone());
            let holds = self.checks[at]
                .iter()
                .all(|check| check.rule.value(&self.full) == Some(check.wanted));
            if holds {
                let moved = usize::from(self.family.defaults.get(key) != Some(value));
                self.set(at, off + moved);
            }
        }
    }
}

/// The properties of `family` that `reads` holds of, in its block's order.
fn keys_read(family: &Family, reads: impl Fn(&str) -> bool) -> Vec<&str> {
    family
        .java
        .keys()
        .map(String::as_str)
        .filter(|key| reads(key))
        .collect()
}

/// The properties of `family` no state reads and that take their default in it, but the water
/// layer's: a line leaving one out is written as `family` still.
fn unread(family: &Family) -> Vec<String> {
    let read = keys_read(family, |key| {
        family.states.iter().any(|(_, rule)| rule.reads(key))
    });
    family
        .java
        .iter()
        .filter(|(key, held)| {
            *key != WATER_LAYER_STATE
                && !read.contains(&key.as_str())
                && held.contains(&family.defaults[*key])
        })
        .map(|(key, _)| key.clone())
        .collect()
}

/// Every set of the indices below `n`, fewest first, and in lexicographic order within a size.
fn subsets(n: usize) -> impl Iterator<Item = Vec<usize>> {
    (0..=n).flat_map(move |size| {
        let mut next = Some((0..size).collect::<Vec<usize>>());
        std::iter::from_fn(move || {
            let current = next.take()?;
            let mut following = current.clone();
            if let Some(i) = (0..size).rev().find(|&i| following[i] < n - size + i) {
                following[i] += 1;
                for j in i + 1..size {
                    following[j] = following[j - 1] + 1;
                }
                next = Some(following);
            }
            Some(current)
        })
    })
}

/// Whether `a` and `b` hold the same states, in any order.
fn same(a: &[(String, StateValue)], b: &[(String, StateValue)]) -> bool {
    a.len() == b.len() && a.iter().all(|pair| b.contains(pair))
}

#[cfg(test)]
mod tests;
