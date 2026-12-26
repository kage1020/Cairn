import { describe, expect, it } from "vitest";

import { loadHighlighter } from "./highlight";

const COMMENT = "comment.line.number-sign.cairn";
const DIRECTIVE = "keyword.control.directive.cairn";
const NON_MEMBER = "keyword.other.non-member.cairn";
const ASSERTION = "keyword.operator.assertion.cairn";
const LOGICAL = "keyword.operator.logical.cairn";
const BUILTIN = "support.function.builtin.cairn";
const OPERAND = "variable.parameter.operand.cairn";
const ATTRIBUTE = "variable.parameter.attribute.cairn";
const ASSIGNMENT = "keyword.operator.assignment.cairn";
const ARROW = "keyword.operator.arrow.cairn";
const NUMBER = "constant.numeric.cairn";
const COMPARISON = "keyword.operator.comparison.cairn";

/** Each line of `source`, as the grammar tokens on it a pattern names, with innermost scopes. */
async function highlighted(source: string): Promise<[string, string][][]> {
  const highlighter = await loadHighlighter();
  const lines = highlighter.codeToTokensBase(source, {
    lang: "cairn",
    theme: "github-light",
    includeExplanation: true,
  });
  return lines.map((tokens) =>
    tokens
      .flatMap((token) => token.explanation ?? [])
      .map(({ content, scopes }): [string, string] => [
        content,
        scopes[scopes.length - 1].scopeName,
      ])
      .filter(([, scope]) => !scope.startsWith("meta.") && scope !== "source.cairn"),
  );
}

describe("the playground's highlighter", () => {
  it.each<[string, string, [string, string][]]>([
    [
      "a logic line's keyword and its infix and prefix primitives",
      "  logic sig.lamps = sig.power and not sig.day",
      [
        ["logic", NON_MEMBER],
        ["and", LOGICAL],
        ["not", LOGICAL],
      ],
    ],
    [
      "a called primitive and the operands it names",
      "  logic sig.mem = latch(set=sig.a, reset=sig.b)",
      [
        ["logic", NON_MEMBER],
        ["latch", BUILTIN],
        ["set", OPERAND],
        ["=", ASSIGNMENT],
        ["reset", OPERAND],
        ["=", ASSIGNMENT],
      ],
    ],
    [
      "an applied primitive, not a signal of the same name",
      "  logic sig.pulse = pulse(sig.ring, 4)   # monostable",
      [
        ["logic", NON_MEMBER],
        ["pulse", BUILTIN],
        ["4", NUMBER],
        ["# monostable", COMMENT],
      ],
    ],
    [
      "a truth table and its rows",
      "  assert truth(sig.a, sig.b -> sig.out) { 00->0; 11->1 }",
      [
        ["assert", NON_MEMBER],
        ["truth", ASSERTION],
        ["->", ARROW],
        ["00", NUMBER],
        ["->", ARROW],
        ["0", NUMBER],
        ["11", NUMBER],
        ["->", ARROW],
        ["1", NUMBER],
      ],
    ],
    [
      "a don't-care on either side of a row, touching the arrow or not",
      "  assert truth(sig.a, sig.b -> sig.out) { 1- -> -; ---> 0 }",
      [
        ["assert", NON_MEMBER],
        ["truth", ASSERTION],
        ["->", ARROW],
        ["1-", NUMBER],
        ["->", ARROW],
        ["-", NUMBER],
        ["--", NUMBER],
        ["->", ARROW],
        ["0", NUMBER],
      ],
    ],
    [
      "a latency bound",
      "  assert latency(sig.in -> sig.out) <= 4",
      [
        ["assert", NON_MEMBER],
        ["latency", ASSERTION],
        ["->", ARROW],
        ["<=", COMPARISON],
        ["4", NUMBER],
      ],
    ],
    [
      "a bounded-eventually property",
      "  assert always(sig.button -> eventually sig.door_open within 8)",
      [
        ["assert", NON_MEMBER],
        ["always", ASSERTION],
        ["->", ARROW],
        ["eventually", ASSERTION],
        ["within", ASSERTION],
        ["8", NUMBER],
      ],
    ],
    [
      "a member line's `delay=` as a key, not a primitive",
      "  repeater at=1,0,1 facing=north delay=2",
      [
        ["repeater", "keyword.other.member.cairn"],
        ["at", ATTRIBUTE],
        ["=", ASSIGNMENT],
        ["1,0,1", "constant.numeric.coordinate.cairn"],
        ["facing", ATTRIBUTE],
        ["=", ASSIGNMENT],
        ["delay", ATTRIBUTE],
        ["=", ASSIGNMENT],
        ["2", NUMBER],
      ],
    ],
    [
      "the compound an edit line sets",
      'edit spawn[id=e] set nbt={CustomName:"x"}',
      [
        ["edit", "keyword.other.edit.cairn"],
        ["spawn", "keyword.other.member.cairn"],
        ["id", ATTRIBUTE],
        ["=", ASSIGNMENT],
        ["set", "keyword.other.edit.cairn"],
        ["nbt", ATTRIBUTE],
        ["=", ASSIGNMENT],
        ["{", "punctuation.section.braces.begin.cairn"],
        ["CustomName", "variable.other.property.cairn"],
        ['"x"', "string.quoted.double.cairn"],
        ["}", "punctuation.section.braces.end.cairn"],
      ],
    ],
  ])("highlights %s", async (_, line, expected) => {
    expect(await highlighted(line)).toEqual([expected]);
  });

  it.each([
    ["@requires", "@requires", DIRECTIVE],
    ["a part's requires", "  requires", NON_MEMBER],
  ])("highlights the expression after %s the same way", async (_, opener, scope) => {
    const keyword: [string, string] = [opener.trim(), scope];
    expect(
      await highlighted(
        [
          `${opener} java version>=1.21.4 # floor`,
          `${opener} feature="x # y" # floor`,
          `${opener} feature={a:'x # y'} # floor`,
        ].join("\n"),
      ),
    ).toEqual([
      [
        keyword,
        ["java", "constant.language.edition.cairn"],
        ["version", "variable.language.version.cairn"],
        [">=", COMPARISON],
        ["1.21.4", "constant.numeric.version.cairn"],
        ["# floor", COMMENT],
      ],
      [
        keyword,
        ['"', "string.quoted.double.cairn"],
        ["x # y", "string.quoted.double.cairn"],
        ['"', "string.quoted.double.cairn"],
        ["# floor", COMMENT],
      ],
      [
        keyword,
        ["{", "punctuation.section.braces.begin.cairn"],
        ["a", "variable.other.property.cairn"],
        ["'x # y'", "string.quoted.single.cairn"],
        ["}", "punctuation.section.braces.end.cairn"],
        ["# floor", COMMENT],
      ],
    ]);
  });

  it.each(["1.21", "24w14a", "1.21.4-rc1", "26.3-rc-1", "1.21-pre.2"])(
    "highlights the label %s as one token",
    async (label) => {
      const floor: [string, string][] = [
        ["version", "variable.language.version.cairn"],
        [">=", COMPARISON],
        [label, "constant.numeric.version.cairn"],
      ];
      expect(
        await highlighted(`@requires version>=${label}\n  requires version >= ${label}`),
      ).toEqual([
        [["@requires", DIRECTIVE], ...floor],
        [["requires", NON_MEMBER], ...floor],
      ]);
    },
  );

  it("highlights a truth table's rows on lines of their own, then the next member", async () => {
    expect(
      await highlighted("  assert truth(sig.a -> sig.b) {\n    0 -> 1\n    - -> -\n  }\n  floor"),
    ).toEqual([
      [
        ["assert", NON_MEMBER],
        ["truth", ASSERTION],
        ["->", ARROW],
      ],
      [
        ["0", NUMBER],
        ["->", ARROW],
        ["1", NUMBER],
      ],
      [
        ["-", NUMBER],
        ["->", ARROW],
        ["-", NUMBER],
      ],
      [],
      [["floor", "keyword.other.member.cairn"]],
    ]);
  });
});
