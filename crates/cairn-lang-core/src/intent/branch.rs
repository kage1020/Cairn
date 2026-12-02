//! The members each edition's build reads, by the `@edition` guards they stand under
//! (`spec/versioning-editions` "An `@edition` guard holds the escape hatch").

use std::borrow::Cow;
use std::collections::HashSet;

use crate::ast::ValueKind;
use crate::edition::Edition;
use crate::error::Span;

use super::{IntentModule, Member, MemberRole};

impl IntentModule {
    /// The module as `edition`'s build reads it, with each guarded member kept only under its
    /// guard's edition, so `None` keeps none of them, and each `trade` of a villager it drops and
    /// each `raw_repeat` whose raw members it all drops dropped with them.
    #[must_use]
    pub fn branch_for(&self, edition: Option<Edition>) -> Cow<'_, Self> {
        if !self.has_edition_guards() {
            return Cow::Borrowed(self);
        }
        let mut branch = self.clone();
        for s in &mut branch.structs {
            keep_branch(&mut s.members, edition);
        }
        for d in &mut branch.defs {
            keep_branch(&mut d.members, edition);
        }
        for s in &mut branch.sites {
            keep_branch(&mut s.placements, edition);
        }
        Cow::Owned(branch)
    }

    /// Whether any member, at any depth, stands under an `@edition` guard.
    #[must_use]
    pub fn has_edition_guards(&self) -> bool {
        self.any_member(&|member| member.edition_guard.is_some())
    }

    /// Whether any member of a struct, def or site, at any depth, is one `holds` holds of.
    #[must_use]
    pub fn any_member(&self, holds: &dyn Fn(&Member) -> bool) -> bool {
        self.member_lists()
            .any(|members| any_member_of(members, holds))
    }

    /// The lines of the members `edition`'s build reads and the other edition's build drops: each
    /// under `edition`'s guards, with what [`Self::branch_for`] drops along with it.
    #[must_use]
    pub fn lines_read_only_by(&self, edition: Edition) -> Vec<&Span> {
        if !self.has_edition_guards() {
            return Vec::new();
        }
        let read = self.lines_read_by(Some(edition));
        let read_by_other = self.lines_read_by(Some(edition.other()));
        self.lines_where(|line| read.contains(line) && !read_by_other.contains(line))
    }

    /// The lines of the members some edition's build reads and a build that pins no edition drops.
    #[must_use]
    pub fn lines_left_out_unpinned(&self) -> Vec<&Span> {
        if !self.has_edition_guards() {
            return Vec::new();
        }
        let unpinned = self.lines_read_by(None);
        let read: Vec<HashSet<Span>> = Edition::weighed(None)
            .into_iter()
            .map(|edition| self.lines_read_by(Some(edition)))
            .collect();
        self.lines_where(|line| {
            !unpinned.contains(line) && read.iter().any(|lines| lines.contains(line))
        })
    }

    /// Every member under an `@edition` guard, at any depth, with its guard, in source order.
    #[must_use]
    pub fn guarded_members(&self) -> Vec<(Edition, &Member)> {
        let mut guarded = Vec::new();
        for members in self.member_lists() {
            collect_guarded(members, &mut guarded);
        }
        guarded.sort_by_key(|(_, member)| member.span.start);
        guarded
    }

    /// The top-level member list of every struct, def and site.
    fn member_lists(&self) -> impl Iterator<Item = &Vec<Member>> {
        self.structs
            .iter()
            .map(|s| &s.members)
            .chain(self.defs.iter().map(|d| &d.members))
            .chain(self.sites.iter().map(|s| &s.placements))
    }

    /// The line of every member, at any depth, of `edition`'s branch.
    fn lines_read_by(&self, edition: Option<Edition>) -> HashSet<Span> {
        let branch = self.branch_for(edition);
        let mut lines = HashSet::new();
        for members in branch.member_lists() {
            for_each_member(members, &mut |member| {
                lines.insert(member.span.clone());
            });
        }
        lines
    }

    /// The line of every member, at any depth, that `keep` holds of.
    fn lines_where(&self, keep: impl Fn(&Span) -> bool) -> Vec<&Span> {
        let mut lines = Vec::new();
        for members in self.member_lists() {
            for_each_member(members, &mut |member| {
                if keep(&member.span) {
                    lines.push(&member.span);
                }
            });
        }
        lines
    }
}

fn for_each_member<'a>(members: &'a [Member], visit: &mut dyn FnMut(&'a Member)) {
    for member in members {
        visit(member);
        for_each_member(&member.children.members, visit);
    }
}

fn any_member_of(members: &[Member], holds: &dyn Fn(&Member) -> bool) -> bool {
    members
        .iter()
        .any(|member| holds(member) || any_member_of(&member.children.members, holds))
}

fn keep_branch(members: &mut Vec<Member>, edition: Option<Edition>) {
    let mut dropped = Vec::new();
    drop_other_branches(members, edition, &mut dropped);
    let mut kept = Vec::new();
    collect_villager_ids(members, &mut kept);
    let traded_by_dropped: HashSet<String> = dropped
        .into_iter()
        .filter(|id| !kept.contains(id))
        .collect();
    if !traded_by_dropped.is_empty() {
        drop_trades_of(members, &traded_by_dropped);
    }
}

/// Drop each member of `members` under another edition's guard, at any depth, and each
/// `raw_repeat` left with no raw member to write, adding the `id=` of each villager among them to
/// `dropped`.
fn drop_other_branches(
    members: &mut Vec<Member>,
    edition: Option<Edition>,
    dropped: &mut Vec<String>,
) {
    members.retain_mut(|member| {
        let mut keep = member
            .edition_guard
            .is_none_or(|guard| Some(guard) == edition);
        if keep {
            let repeats = repeats_raw(member);
            drop_other_branches(&mut member.children.members, edition, dropped);
            keep = !repeats || repeats_raw(member);
        }
        if !keep {
            collect_villager_ids(std::slice::from_ref(member), dropped);
        }
        keep
    });
}

/// Whether `member` is a `raw_repeat` with a raw member under it.
fn repeats_raw(member: &Member) -> bool {
    matches!(member.role, MemberRole::RawRepeat)
        && member
            .children
            .members
            .iter()
            .any(|child| child.role.is_repeatable())
}

fn collect_villager_ids(members: &[Member], into: &mut Vec<String>) {
    for member in members {
        if matches!(member.role, MemberRole::Villager)
            && let Some(id) = &member.id
        {
            into.push(id.clone());
        }
        collect_villager_ids(&member.children.members, into);
    }
}

fn drop_trades_of(members: &mut Vec<Member>, villagers: &HashSet<String>) {
    members.retain(|member| {
        !(matches!(member.role, MemberRole::Trade)
            && matches!(
                member.written("villager").map(|raw| &raw.value.kind),
                Some(ValueKind::Ident(name)) if villagers.contains(name)
            ))
    });
    for member in members {
        drop_trades_of(&mut member.children.members, villagers);
    }
}

fn collect_guarded<'a>(members: &'a [Member], into: &mut Vec<(Edition, &'a Member)>) {
    for member in members {
        if let Some(guard) = member.edition_guard {
            into.push((guard, member));
        }
        collect_guarded(&member.children.members, into);
    }
}
