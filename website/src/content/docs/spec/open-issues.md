---
title: "15. Open Issues"
description: What the specification has settled about once open questions, and what is still open.
---

## 15.1 Choices to settle at implementation time

**Where provenance lives:** the `.crn` header or the lock. Decided: the `.crn` carries only
`@intended_targets` as a hint and `@cairn` as the language version it was written against, and the
compiler writes records such as `verified` into the lock
([Versioning and Editions §10.6](/spec/versioning-editions/#106-provenance-and-lock)).

**Coordinate system:** keep the corner origin and `front = +z`, or move to a centre origin or an
entrance-relative orientation. Decided: a placement's origin is the low-`x`, low-`z` corner of its
full extent, overhang columns included, which its structure file writes as `(0, 0, 0)`
([Components, Editing, and Multi-building §9.3.2](/spec/components-editing-sites/#932-origin-selectors)).
Coordinates on the member lines of a `struct` or `def` body are measured from the low corner of
the `size=` footprint instead, and shift with `overhang=` as every member does
([Compilation Model §4.3](/spec/compilation/#43-gable-roof-voxel-rules)). Coordinate triples
(`from=1,1,1`, `at=4,3,2`) on those lines are read the same way
([Syntax §5.1.1](/spec/syntax/#511-literals-and-separators)). `y` rises from the floor, and
`front` / `back` / `left` / `right` face `+z` / `-z` / `-x` / `+x`
([Syntax §5.4](/spec/syntax/#54-selectors),
[§9.3.1](/spec/components-editing-sites/#931-coordinate-convention)). A centre origin would sit
off the true centre on every even side, behind a tie-break the author has to remember, as
`at=center` takes the column right of an even wall's midpoint. An entrance-relative frame would add
nothing: the author chooses which wall is `front`, and a door's `side=` already names the entrance
wall. Which way a build faces in the world is chosen when a player places its structure file in the
game, since `place` has no rotation, so a fixed frame does not fix the facing. A per-floor local
`y=0` comes from `level y=N`
([Compilation Model §4.7](/spec/compilation/#47-level-grouping-and-volume-derivation)).

**The type of the reverse-direction IR:** one IR that can degenerate, or separate Intent IR and Raw
Geometry IR types. Decided: one IR at both layers. The reverse direction reads the block-array layer
as the forward one writes it, and above it an import writes raw members of the ordinary Intent IR
rather than a type of its own ([Architecture
§3.2](/spec/architecture/#32-the-intent-ir-is-rich-and-carries-invariants)). A raw member is already
the member that names its block and skips the slot and the theme, and the source an import writes is
checked by compiling it back to the block array it came from, so the check is the compiler that
builds every source. A Raw Geometry IR would need a lowering and a check of its own for the same
blocks, and a lift would cross from one type to the other instead of refactoring one source.

**Legacy `.schematic`** from before 1.13 is unsupported in v1. A numeric-ID mapping could be
considered later as an option.

**Language-evolution policy:** a Rust-style, year-based opt-in, or changes announced per release.
Decided: per release, as
[Compatibility Tiers §C.3](/spec/compatibility/#c3-how-a-break-is-communicated) records. The tiers
already bound what a release may break, and a Stable surface's `W_DEPRECATED` window already gives a
file at least one release to move, so an opt-in would add a second bound and keep every past
revision's rules alive in the compiler. "Edition" already names Java or Bedrock, and `@cairn` stays
provenance.

**Interiors:** the wall-relative `inside.<side>` with a library of furniture, or a `room` construct
that groups what a room holds. Decided: the first. A member such as a `chest` or a `bed` stands by a
wall at `inside.<side>`, a body's `place` builds a piece of the furniture library against a wall or
at a cell ([Components, Editing, and Multi-building
§9.1.2](/spec/components-editing-sites/#912-the-furniture-library)), and a `fill` lays the rest,
such as a bar counter. That writes every request of the prompt set's interiors topic, and three runs
of the topic converged on the first attempt at each prompt. A `room` would be a second member that
groups others beside `level`, where the language keeps nesting shallow ([Syntax
§5.2](/spec/syntax/#52-nesting)), and a vocabulary addition is adopted on runs that show it improves
the metrics ([Evaluation Framework §13.3](/spec/evaluation/#133-operating-rule)). A proposal that
cites such runs can bring it back; the interiors topic and its edit prompts measure how a model
builds without it.

## 15.2 Untouched topics

**Primitive promotion.** Which shapes beyond `column`, `arch` and `window shape=arch` should
become semantic primitives. The decision rests on experimental data from the [Evaluation
Framework](/spec/evaluation/): the prompt set's columns and arches topic and its edit prompts
measure how a model builds with the primitives there are.
