//! The redstone integration tests, one module per behaviour.

mod common;

mod actuator_patch_targets;
mod actuator_schema;
mod binding_hosts;
mod circuit;
mod components;
mod delay;
mod edition_netlist;
mod front_end_cascades;
mod latency;
mod legalize;
mod logic_synth;
mod macros;
mod netlist;
mod placement;
mod portable;
mod primitives;
mod quoted_ids;
mod routing;
mod signal_drivers;
mod source_order;
mod truth_and_temporal;
