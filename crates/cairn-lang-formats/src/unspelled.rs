//! What an import warns of a Bedrock block no canonical state writes, which `cairn diff-blocks`
//! also gives a built block of the same form.

use cairn_lang_core::block_array::{BlockState, TargetRegistry};

use crate::registry::states::MOST_COMBINATIONS;
use crate::registry::{BedrockForm, NoCanonicalSpelling, StateRefusal, StateValue};

/// The connection states the rules derive for `id` written alone at `target`.
pub(crate) fn derived_connections(
    target: &dyn TargetRegistry,
    id: &str,
) -> &'static [&'static str] {
    target
        .joins(&BlockState::bare(id))
        .and_then(|joins| joins.kind)
        .map_or(&[], |kind| kind.connection_keys())
}

/// `items` in groups `alike` holds within, in the order each group's first is met.
pub(crate) fn grouped<T>(items: &[T], alike: impl Fn(&T, &T) -> bool) -> Vec<Vec<&T>> {
    let mut groups: Vec<Vec<&T>> = Vec::new();
    for item in items {
        match groups.iter_mut().find(|group| alike(group[0], item)) {
            Some(group) => group.push(item),
            None => groups.push(vec![item]),
        }
    }
    groups
}

/// Whether `a` and `b` give one reason, whatever state of its block each was found for.
pub(crate) fn same_reason(a: &NoCanonicalSpelling, b: &NoCanonicalSpelling) -> bool {
    match (a, b) {
        (
            NoCanonicalSpelling::JavaUndeclared { java: a, .. },
            NoCanonicalSpelling::JavaUndeclared { java: b, .. },
        ) => a == b,
        (a, b) => a == b,
    }
}

/// What ends the loss of one state of `id` that also speaks for others, each in as many cells as
/// `others` gives.
pub(crate) fn same_for_others(id: &str, others: impl ExactSizeIterator<Item = usize>) -> String {
    let states = match others.len() {
        0 => return String::new(),
        1 => "1 more state".to_owned(),
        states => format!("{states} more states"),
    };
    let cells = cells_word(others.sum());
    format!("; the same goes for {states} of `{id}` ({cells})")
}

/// The tail of an unspelled block's loss: what an import writes and builds in its place, with its
/// connection states where the rules derive any.
pub(crate) const fn builds_by_id_alone(derives_connections: bool) -> &'static str {
    if derives_connections {
        "so it is written by its id alone and builds that block's default states, its connection \
         states as the rules derive them"
    } else {
        "so it is written by its id alone and builds that block's default states"
    }
}

/// What an import warns of `form`, which `cells` of a build hold and no canonical state at bedrock
/// `version` writes, for `why`: the warning it gives a file's block of that form.
pub(crate) fn unspelled_form_loss(
    form: &BedrockForm,
    why: &NoCanonicalSpelling,
    cells: usize,
    derives_connections: bool,
    version: &str,
) -> String {
    no_spelling_loss(
        &spelled_form(form),
        why,
        cells,
        derives_connections,
        version,
    )
}

/// What the loss of `block`, which `cells` hold and no canonical state at bedrock `version` writes
/// for `why`, says: why, and that it is written by its id alone.
pub(crate) fn no_spelling_loss(
    block: &str,
    why: &NoCanonicalSpelling,
    cells: usize,
    derives_connections: bool,
    version: &str,
) -> String {
    let block = format!("`{block}` ({})", cells_word(cells));
    let builds = builds_by_id_alone(derives_connections);
    let unbuilt =
        format!("{block} is written by its id alone, which bedrock {version} does not build");
    match why {
        NoCanonicalSpelling::NoState => {
            format!("{block} has no canonical state at bedrock {version}, {builds}")
        }
        NoCanonicalSpelling::Unsearched { java } => format!(
            "{block} is not searched for a canonical state at bedrock {version}, since the values \
             `{java}` reads its states from there take more than {MOST_COMBINATIONS} \
             combinations, {builds}"
        ),
        NoCanonicalSpelling::Undeclared { ids } => {
            let spelled = match ids.as_slice() {
                [id] => format!("`{id}`, which bedrock {version} does not declare"),
                ids => format!(
                    "`{}`, neither of which bedrock {version} declares",
                    ids.join("` or `")
                ),
            };
            format!("{unbuilt}: it is spelled {spelled}")
        }
        NoCanonicalSpelling::JavaUndeclared {
            java,
            line,
            written,
        } => {
            let line = spelled_line(line);
            let respelled = match written.as_ref() {
                Ok(form) => format!("writes `{line}` as `{}`", spelled_form(form)),
                Err(refusal) => format!("refuses `{line}`: {}", refusal_reason(refusal)),
            };
            format!(
                "{block} is a state of `{java}`, which bedrock {version} does not declare, and the \
                 state map {respelled}; {builds}"
            )
        }
        NoCanonicalSpelling::Refused(refusal) => {
            format!("{unbuilt}: {}", refusal_reason(refusal))
        }
    }
}

/// `line` as a source writes it, `id[key=value,...]`.
pub(crate) fn spelled_line(line: &BlockState) -> String {
    if line.properties.is_empty() {
        line.id.clone()
    } else {
        format!("{}[{}]", line.id, line.properties_text())
    }
}

/// `form` as a `block_palette` entry spells it, a byte state as 0 or 1.
fn spelled_form(form: &BedrockForm) -> String {
    if form.states.is_empty() {
        return form.id.clone();
    }
    let pairs: Vec<String> = form
        .states
        .iter()
        .map(|(key, value)| match value {
            StateValue::Bool(bit) => format!("{key}={}", u8::from(*bit)),
            other => format!("{key}={other}"),
        })
        .collect();
    format!("{}[{}]", form.id, pairs.join(","))
}

/// Why the state map refuses a line, as a clause.
fn refusal_reason(refusal: &StateRefusal) -> String {
    match refusal {
        StateRefusal::Unmapped { reason } => reason.clone(),
        StateRefusal::UnknownProperty { key, .. } => {
            format!("its Java block has no `{key}` there")
        }
        StateRefusal::UnknownValue { key, value, .. } => {
            format!("its Java block takes no `{key}={value}` there")
        }
    }
}

/// `1 cell` or `n cells`.
pub(crate) fn cells_word(cells: usize) -> String {
    if cells == 1 {
        "1 cell".to_owned()
    } else {
        format!("{cells} cells")
    }
}
