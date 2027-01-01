//! Name, theme and version resolution, and what it hands the passes after it.

#[path = "../common/mod.rs"]
pub mod common;

mod body_place;
mod composite_version_floors;
mod def_member;
mod intended_targets;
mod quoted_text;
mod resolver;
mod selector_level_attrs;
mod selector_list_attrs;
mod selector_number_attrs;
mod selector_state_attrs;
mod self_connect;
mod silent_skip_arms;
mod site_place;
mod slot_targets;
mod target_floors;
