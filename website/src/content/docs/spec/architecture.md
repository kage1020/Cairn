---
title: "3. Architecture"
description: The layers a source is compiled through, from the intent DSL to the block array every format is written from.
---

```
Intent DSL
   ↓ parse
Semantic / Component-Theme IR    named members: id / class / role / mat_slot / intent_state
   ↓ resolve                     phase evaluation, geometry expansion, theme injection, derived blockstate
block-array IR                   voxel grid + palette + block entities + entities   ← universal pivot
   ↓ serialize                   per edition, version, format backend
.nbt (Java) / .litematic / .schem / .mcstructure (Bedrock)
```

## 3.1 The block-array IR is the universal pivot

Every format's frontend and backend meets at this layer, and diff, IoU, and serialization all happen
here. It holds a voxel grid, a palette, block entities, and entities, and is neutral to format,
edition, and version.

It is the output target of the forward direction and what the reverse one reads, and an import is
checked here: the source it writes must lower to the block array its file holds ([Ecosystem
Interop](/spec/ecosystem-interop/)).

## 3.2 The Intent IR is rich and carries invariants

A named member carries `id`, `class`, `role`, its address ([Syntax
§5.5](/spec/syntax/#55-ids-classes-addresses)), `mat_slot`, `intent_state`, and `resolved_state`
([Blockstate Model](/spec/blockstate/)). Lowering derives `resolved_state` and the member's anchor,
declared and actual bboxes and host face ([Entities §8.2](/spec/entities/#82-anchor-conventions)),
so they are recorded with the block-array IR the member was lowered to, keyed by structure, and not
on the Intent IR the lowering reads. A source's `edit` lines are applied to the Intent IR before any
pass reads it, so every pass after it sees the edited members ([Components, Editing, and
Multi-building §9.2](/spec/components-editing-sites/#92-editing-model)).

An import adds no IR of its own. `cairn import` writes source, a `.crn` of the raw members that are
the Intent IR's escape hatch, and the source parses and lowers as any other does, to the block array
the file held ([Ecosystem Interop
§12.2](/spec/ecosystem-interop/#122-reverse-direction-the-compiler-transliterates-an-llm-lifts)). A
raw member names its block and reads no `mat_slot`, so what it writes sits at
`semantic_level: grouped`, L1, and a lift refactors the source toward `lifted`, the members the
invariants above describe.

## 3.3 Redstone sub-layers

When redstone is described logically ([Redstone](/spec/redstone/)), four IR layers with distinct
roles sit between the Intent IR and the block-array IR, the same separation HDL uses:

```
Logic IR            logical expressions, dependency DAG. Edition-neutral, no ticks
Netlist IR          cells and nets. Logical cell selection. Still no delay
Edition Netlist IR  the same cells and nets. Edition cell selection. Still no wire
Placement IR        cell coordinates, then actual wire length. Delay and ticks determined here
```

The logic is edition-neutral; the edition cells and the place-and-route result (tiles, timing) are
edition-specific. **Delay is not carried in the Logic or Netlist IR.** The Placement IR determines
it: an edition cell fixes the ticks from each of its ports, but there is no wire before routing.
Each legalized circuit is then laid into the block-array IR, in the layers its `circuit` line
reserves under the struct ([Redstone §14.8](/spec/redstone/#148-connection-to-the-ir-and-phases)).

## 3.4 What the split buys

The block-array IR at the bottom is shared across forward and reverse directions and across every
format. The member/Intent IR above it is an independent type with invariants: every member has an
`intent_state`, every slot is resolved, and so on.

That separation lets serialization, diff, lint, and IoU evaluation be shared at the bottom layer
while the semantic layer stays type-safe.
