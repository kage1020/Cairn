//! `W_DEFERRED_MEMBER` for a member whose slot only a sibling variant of its theme binds, which a
//! lowering with no `--edition` pin leaves unjudged (`spec/lint` "Materials and targets").

use crate::diagnostic::Diagnostic;
use crate::intent::Member;
use crate::resolve::ScopeResolution;

use crate::block_array::args::diag_deferred_member_noted;

use super::token_diag::MemberFallback;

/// The theme `member` is resolved against, when only a sibling variant of it binds the slot the
/// member reads; `None` when the slot is bound, or another finding says why it is not: the slot's
/// own, or the scope's `W_NO_THEME_BOUND`.
fn softened_theme<'s>(member: &Member, scope: Option<&'s ScopeResolution>) -> Option<&'s str> {
    let scope = scope?;
    let binding = scope.members.get(&member.span.start)?;
    let theme = scope.bound_theme.as_deref()?;
    (member.read_slot().is_some() && binding.slot_value.is_none() && !binding.refused)
        .then_some(theme)
}

/// The finding on `member` that `reason` opens, with the note naming where to bind the slot.
fn diag_softened(member: &Member, theme: &str, reason: &str) -> Diagnostic {
    diag_deferred_member_noted(
        member,
        reason,
        &format!(
            "only a sibling variant of theme `{theme}` binds this slot, and with no `--edition` \
             pin it is not judged; bind it in `{theme}` too, or pin the edition of the variant \
             that binds it",
        ),
    )
}

/// The finding on `member`, named `subject`, built from `fallback` because its slot is softened.
pub(super) fn softened_fallback(
    member: &Member,
    scope: Option<&ScopeResolution>,
    subject: &str,
    fallback: &str,
) -> Option<Diagnostic> {
    let theme = softened_theme(member, scope)?;
    // Names the theme, so two placements under two themes write two findings.
    Some(diag_softened(
        member,
        theme,
        &format!(
            "{subject}'s `mat_slot=` did not resolve to a block id under theme `{theme}`; it \
             falls back to `{fallback}`",
        ),
    ))
}

/// The finding on `member`, which builds nothing because its slot is softened; `None` for a member
/// built from its default block, whose [`softened_fallback`] names that block.
pub(super) fn softened_unbuilt(
    member: &Member,
    scope: Option<&ScopeResolution>,
) -> Option<Diagnostic> {
    let theme = softened_theme(member, scope)?;
    let fallback = MemberFallback::for_role(&member.role);
    if fallback == MemberFallback::DefaultBlock {
        return None;
    }
    let slot = member.read_slot()?;
    Some(diag_softened(
        member,
        theme,
        &format!(
            "`mat_slot={slot}` did not resolve to a block id under theme `{theme}`; {}",
            fallback.consequence(),
        ),
    ))
}

/// The finding on a `hologram`, which is built as nothing because its slot is softened.
pub(super) fn softened_hologram(
    member: &Member,
    scope: Option<&ScopeResolution>,
) -> Option<Diagnostic> {
    let theme = softened_theme(member, scope)?;
    let slot = member.read_slot()?;
    Some(diag_softened(
        member,
        theme,
        &format!(
            "`mat_slot={slot}` did not resolve to a member form under theme `{theme}`; no \
             hologram is built",
        ),
    ))
}
