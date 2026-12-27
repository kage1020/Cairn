import { describe, expect, it } from "vitest";

import { type Edit, closeTable, enter } from "./indent";

/** `marked` after `edit`, where a `|` marks each end of the selection, or the cursor. */
function edited(
  marked: string,
  edit: (source: string, start: number, end: number) => Edit,
): string {
  const start = marked.indexOf("|");
  const source = marked.replaceAll("|", "");
  const { start: from, end, text } = edit(source, start, Math.max(start, marked.lastIndexOf("|") - 1));
  return `${source.slice(0, from)}${text}|${source.slice(end)}`;
}

describe("Enter", () => {
  it.each([
    ["a struct header", "struct s size=5x5|", "struct s size=5x5\n  |"],
    ["a theme header", "theme t:|", "theme t:\n  |"],
    ["an edition guard", "@edition java|", "@edition java\n  |"],
    ["a level", "struct s\n  level y=1|", "struct s\n  level y=1\n    |"],
    ["a table's opener", "  assert truth(a -> b) {  # rows|", "  assert truth(a -> b) {  # rows\n    |"],
  ])("indents after %s", (_, source, expected) => {
    expect(edited(source, enter)).toBe(expected);
  });

  it.each([
    ["a member line", "  floor mat_slot=floor|", "  floor mat_slot=floor\n  |"],
    ["a row", "    0 -> 1|", "    0 -> 1\n    |"],
    ["a comment naming an opener", "# struct s|", "# struct s\n|"],
    ["the start of an opener", "|struct s", "\n|struct s"],
    ["the spaces before an opener", "  |  level y=1", "  \n  |  level y=1"],
    ["a line break the source starts with", "|\nstruct s", "\n|\nstruct s"],
  ])("keeps the indent after %s", (_, source, expected) => {
    expect(edited(source, enter)).toBe(expected);
  });

  it.each([
    ["an empty table", "  assert truth(a -> b) {| }", "  assert truth(a -> b) {\n  |}"],
    ["a row", "  assert truth(a -> b) {\n    0 -> 1|}", "  assert truth(a -> b) {\n    0 -> 1\n  |}"],
    ["a selected row", "  assert truth(a -> b) {|\n    0 -> 1|}", "  assert truth(a -> b) {\n  |}"],
    [
      "nothing on its line",
      "  assert truth(a -> b) {\n    0 -> 1\n    |}",
      "  assert truth(a -> b) {\n    0 -> 1\n    \n  |}",
    ],
    [
      "the last row of a one-line table",
      "  assert truth(a -> b) { 0->0; 1->1 |}",
      "  assert truth(a -> b) { 0->0; 1->1 \n  |}",
    ],
  ])("puts a `}` at its opener's indent after %s", (_, source, expected) => {
    expect(edited(source, enter)).toBe(expected);
  });

  it("keeps the indent before a `}` no table is open for", () => {
    expect(edited("struct s\n  floor|}", enter)).toBe("struct s\n  floor\n  |}");
  });
});

describe("a typed `}`", () => {
  const opener = "struct s\n  assert truth(a -> b) {";

  it.each([
    ["its opener", ""],
    ["a row", "\n    0 -> 1"],
    ["a row at its opener's indent", "\n  0 -> 1"],
    ["a row and a blank line", "\n    0 -> 1\n"],
    ["a comment naming a brace at column 0", "\n    0 -> 1\n# }"],
    ["rows that start with `1`, `-` and `;`", "\n1 -> 0\n- -> 0\n; 0 -> 1"],
  ])("goes to its opener's indent under %s", (_, rows) => {
    for (const indent of ["", "  ", "    "]) {
      expect(edited(`${opener}${rows}\n${indent}|`, closeTable)).toBe(`${opener}${rows}\n  }|`);
    }
  });

  it.each([
    ["at the start of the source", "|\nstruct s", "}|\nstruct s"],
    ["after a row", `${opener}\n    0 -> 1 |`, `${opener}\n    0 -> 1 }|`],
    ["under a closed table", `${opener}\n    0 -> 1\n  }\n    |`, `${opener}\n    0 -> 1\n  }\n    }|`],
    ["under a line no table holds", `${opener}\n  floor\n    |`, `${opener}\n  floor\n    }|`],
    ["under a string holding a `{`", '  sign text="{"\n    |', '  sign text="{"\n    }|'],
  ])("stays where it is typed %s", (_, source, expected) => {
    expect(edited(source, closeTable)).toBe(expected);
  });
});
