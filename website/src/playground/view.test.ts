import { describe, expect, it } from "vitest";

import type { BlockArray } from "./protocol";
import { showsNothing } from "./view";

/** A row of gravel either side of a structure void, as a walkway's array holds them. */
const WALKWAY: BlockArray = {
  dims: { x: 3, y: 1, z: 1 },
  palette: [
    { id: "minecraft:air" },
    { id: "minecraft:gravel" },
    { id: "minecraft:structure_void" },
  ],
  voxels: [1, 2, 1],
  source_scope: "walkway::s::a.entry__b.entry",
};

describe("showsNothing", () => {
  it("shows the blocks a file places, and neither air nor a structure void", () => {
    expect([0, 1, 2].map((index) => showsNothing(WALKWAY, index))).toEqual([true, false, true]);
  });
});
