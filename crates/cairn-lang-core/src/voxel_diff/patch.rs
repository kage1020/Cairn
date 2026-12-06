//! The `edit` lines that bring a build nearer the structure, each found by building the source with
//! it and comparing again (`spec/ecosystem-interop` "The suggested patch").

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use crate::ast::ValueKind;
use crate::intent::{Member, MemberRole};
use crate::transliterate::spelled;

use super::bodies::{Detail, Owned};
use super::regions::{Fix, Region, edit_target, nearest_building};
use super::{Comparison, Counts, DiffInput, Metrics, RegionKind, compare_keeping};

/// The most lines a patch holds.
const MAX_EDITS: usize = 3;

/// The most candidate sources one patch search builds.
const BUILD_BUDGET: usize = 48;

/// The `edit` lines found to bring the build nearer the structure, and what it reaches with them.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Patch {
    /// The lines, in the order they are appended to the source.
    pub edits: Vec<String>,
    /// The metrics the source reaches with every line appended.
    #[serde(flatten)]
    pub metrics: Metrics,
    /// The cells those metrics are ratios of.
    pub counts: Counts,
}

/// One candidate line, with what it changes.
struct Candidate {
    line: String,
    fix: Fix,
}

/// The patch for `regions` of `comparison` that `spec/ecosystem-interop` "The suggested patch"
/// finds, each kept line written into its region.
#[must_use]
pub(super) fn suggest_patch(
    input: &DiffInput<'_>,
    comparison: &Comparison,
    regions: &mut [Region],
) -> Option<Patch> {
    let members: HashMap<usize, &Member> = input
        .module
        .addressed_members()
        .into_iter()
        .map(|found| (found.member.span.start, found.member))
        .collect();
    let mut kept: Vec<String> = Vec::new();
    let mut reached = comparison.counts;
    let (mut named, mut nearest): (HashSet<usize>, HashSet<usize>) = Default::default();
    let mut builds = 0;
    for region in regions.iter_mut() {
        if kept.len() == MAX_EDITS || builds == BUILD_BUDGET || reached.differing() == 0 {
            break;
        }
        let laid = &comparison.bodies[region.pair].built.members;
        let suspect = |m: usize| {
            let owned = &laid[m];
            Some((*members.get(&owned.span.start)?, owned))
        };
        let culprit = region.culprit.and_then(suspect);
        let builder = nearest_untried(region, laid, |owned| {
            members.contains_key(&owned.span.start)
                && !nearest.contains(&owned.span.start)
                && culprit.is_none_or(|(_, by)| by.span != owned.span)
        })
        .and_then(suspect);
        let named_culprit = culprit.filter(|(_, owned)| named.insert(owned.span.start));
        if let Some((_, owned)) = builder {
            nearest.insert(owned.span.start);
        } else if named_culprit.is_none() {
            continue;
        }
        let slots = slots_building(comparison, region.pair, &members, &region.mat);
        let tried: Vec<Candidate> = named_culprit
            .map(|(member, owned)| (member, owned, region.kind))
            .into_iter()
            .chain(builder.map(|(member, owned)| (member, owned, RegionKind::Missing)))
            .flat_map(|(member, owned, kind)| {
                candidates(member, owned, region, kind, input.source, &slots)
            })
            .collect();
        let mut best: Option<(Candidate, Counts)> = None;
        for candidate in tried {
            if builds == BUILD_BUDGET {
                break;
            }
            builds += 1;
            let text = appended(input.source, kept.iter().chain([&candidate.line]));
            let Some(built) = (input.build)(&text) else {
                continue;
            };
            let counts = compare_keeping(input.structure, &built, Detail::Counts).counts;
            let bar = best.as_ref().map_or(reached, |(_, counts)| *counts);
            if counts.differing() < bar.differing() {
                best = Some((candidate, counts));
            }
        }
        if let Some((candidate, counts)) = best {
            region.patch = Some(candidate.line.clone());
            region.fix = Some(candidate.fix);
            kept.push(candidate.line);
            reached = counts;
        }
    }
    (!kept.is_empty()).then(|| Patch {
        edits: kept,
        metrics: reached.metrics(),
        counts: reached,
    })
}

/// The index in `laid` of the member nearest a missing or replaced `region` of those that build its
/// block, when `untried` holds for it.
fn nearest_untried(
    region: &Region,
    laid: &[Owned],
    untried: impl Fn(&Owned) -> bool,
) -> Option<usize> {
    let builds = |owned: &Owned| owned.blocks.iter().any(|(id, _)| *id == region.mat);
    // Finding the nearest walks every cell of each member that builds the block, so it is skipped
    // where no member it could find would be tried.
    if !matches!(region.kind, RegionKind::Missing | RegionKind::Replaced)
        || !laid.iter().any(|owned| builds(owned) && untried(owned))
    {
        return None;
    }
    let (_, m) = nearest_building(laid, &region.mat, region.from, region.to)?;
    untried(&laid[m]).then_some(m)
}

/// `source` with each of `lines` appended on a line of its own.
fn appended<'a>(source: &str, lines: impl Iterator<Item = &'a String>) -> String {
    let mut out = source.to_owned();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    for line in lines {
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// The slots the members of pair `b` read whose blocks include `mat`, in member order.
fn slots_building(
    comparison: &Comparison,
    b: usize,
    members: &HashMap<usize, &Member>,
    mat: &str,
) -> Vec<String> {
    let mut out = Vec::new();
    for owned in &comparison.bodies[b].built.members {
        if !owned.blocks.iter().any(|(id, _)| id == mat) {
            continue;
        }
        let slot = members
            .get(&owned.span.start)
            .and_then(|member| member.read_slot());
        if let Some(slot) = slot
            && !out.iter().any(|kept| kept == slot)
        {
            out.push(slot.to_owned());
        }
    }
    out
}

/// The candidate lines for `member`, which `owned` lays, for `region` read as a region of `kind`,
/// in order: its block or states set to the structure's, its `mat_slot=` swapped for each of
/// `slots`, each whole number its line writes one and two either way, a `repeat=` its line leaves
/// out, then a `from=`/`to=` box grown to cover a missing region or cut back from an extra one.
fn candidates(
    member: &Member,
    owned: &Owned,
    region: &Region,
    kind: RegionKind,
    source: &str,
    slots: &[String],
) -> Vec<Candidate> {
    let address = member.address.as_ref().map(ToString::to_string);
    let Some(target) = edit_target(
        member.role.keyword(),
        member.id.as_deref(),
        address.as_deref(),
    ) else {
        return Vec::new();
    };
    let written = |key: &str| match key {
        "mat_slot" => member.read_slot().map(str::to_owned),
        _ => member
            .written(key)
            .and_then(|value| source.get(value.span.clone()))
            .map(str::to_owned),
    };
    let mut out = Vec::new();
    let mut push = |changes: Vec<(String, String)>| {
        let sets: Vec<String> = changes.iter().map(|(k, v)| format!("{k}={v}")).collect();
        out.push(Candidate {
            line: format!("edit {target} set {}", sets.join(" ")),
            fix: Fix {
                target: target.clone(),
                changes: changes
                    .into_iter()
                    .map(|(key, to)| {
                        let was = written(&key);
                        (key, was, to)
                    })
                    .collect(),
            },
        });
    };
    let raw = matches!(member.role, MemberRole::RawBlock | MemberRole::RawFill);
    let spells = region.sample.as_ref().map(spelled);
    match kind {
        RegionKind::State | RegionKind::Replaced if raw => {
            if let Some(mat) = spells {
                push(vec![("mat".to_owned(), mat)]);
            }
        }
        RegionKind::State => {
            let keys = member.role.state_arguments();
            let changes: Vec<(String, String)> = region
                .states
                .iter()
                .filter(|state| keys.contains(&state.key.as_str()))
                .filter_map(|state| Some((state.key.clone(), state.structure.clone()?)))
                .collect();
            if !changes.is_empty() {
                push(changes);
            }
        }
        RegionKind::Replaced => {
            for slot in slots {
                if member.read_slot().is_some_and(|own| own != slot) {
                    push(vec![("mat_slot".to_owned(), slot.clone())]);
                }
            }
        }
        RegionKind::Missing | RegionKind::Extra => {}
    }
    for (key, value) in member.arguments.iter().chain(member.intent_state.iter()) {
        let ValueKind::Int(n) = value.value.kind else {
            continue;
        };
        for delta in [1, -1, 2, -2] {
            if let Some(to) = n.checked_add(delta).filter(|to| *to >= 0) {
                push(vec![(key.clone(), to.to_string())]);
            }
        }
    }
    let takes_repeat = member
        .role
        .own_keys()
        .is_some_and(|keys| keys.contains(&"repeat"));
    if takes_repeat && member.written("repeat").is_none() {
        for to in [2, 3] {
            push(vec![("repeat".to_owned(), to.to_string())]);
        }
    }
    if let Some(changes) = moved_box(member, owned, region, kind) {
        push(changes);
    }
    out
}

/// The `from=`/`to=` of `member`'s box grown to cover `region` when `kind` is missing, or cut
/// back from it at one end when `kind` is extra, as its line measures them; `None` when neither
/// applies.
fn moved_box(
    member: &Member,
    owned: &Owned,
    region: &Region,
    kind: RegionKind,
) -> Option<Vec<(String, String)>> {
    let corner = |key: &str| match member.written(key)?.value.kind {
        ValueKind::Coord { x, y, z } => {
            let [x, y, z] = [x, y, z].map(|v| u32::try_from(v).ok());
            Some([x?, y?, z?])
        }
        _ => None,
    };
    let (a, b) = (corner("from")?, corner("to")?);
    let low: [u32; 3] = std::array::from_fn(|i| a[i].min(b[i]));
    let high: [u32; 3] = std::array::from_fn(|i| a[i].max(b[i]));
    // The region's cells are the body's, where `low` stands at the declared box's low corner.
    let (fx, fy, fz) = owned.declared_low;
    let frame = [fx, fy, fz];
    let measured = |cell: [u32; 3]| {
        let at: [Option<u32>; 3] = std::array::from_fn(|i| {
            u32::try_from(i64::from(cell[i]) - i64::from(frame[i]) + i64::from(low[i])).ok()
        });
        Some([at[0]?, at[1]?, at[2]?])
    };
    let (from, to) = (measured(region.from)?, measured(region.to)?);
    let (new_low, new_high) = match kind {
        RegionKind::Missing => (
            std::array::from_fn(|i| low[i].min(from[i])),
            std::array::from_fn(|i| high[i].max(to[i])),
        ),
        RegionKind::Extra => cut_back(low, high, from, to)?,
        RegionKind::Replaced | RegionKind::State => return None,
    };
    if (new_low, new_high) == (low, high) {
        return None;
    }
    let text = |c: [u32; 3]| format!("{},{},{}", c[0], c[1], c[2]);
    Some(vec![
        ("from".to_owned(), text(new_low)),
        ("to".to_owned(), text(new_high)),
    ])
}

/// The box `low..high` without the slab `from..to`, when the slab spans it across two axes and
/// lies at one end of the third.
fn cut_back(
    low: [u32; 3],
    high: [u32; 3],
    from: [u32; 3],
    to: [u32; 3],
) -> Option<([u32; 3], [u32; 3])> {
    for axis in 0..3 {
        let spans = (0..3)
            .filter(|&other| other != axis)
            .all(|other| from[other] <= low[other] && to[other] >= high[other]);
        if !spans {
            continue;
        }
        let (mut new_low, mut new_high) = (low, high);
        if from[axis] <= low[axis] && to[axis] < high[axis] {
            new_low[axis] = to[axis] + 1;
        } else if to[axis] >= high[axis] && from[axis] > low[axis] {
            new_high[axis] = from[axis] - 1;
        } else {
            continue;
        }
        return Some((new_low, new_high));
    }
    None
}

#[cfg(test)]
mod tests;
