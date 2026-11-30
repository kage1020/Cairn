import { describe, expect, it } from "vitest";

import { loadHighlighter } from "./highlight";

const STATEMENT = "keyword.other.statement.cairn";
const ASSERTION = "keyword.operator.assertion.cairn";
const LOGICAL = "keyword.operator.logical.cairn";
const BUILTIN = "support.function.builtin.cairn";
const OPERAND = "variable.parameter.operand.cairn";
const ATTRIBUTE = "variable.parameter.attribute.cairn";
const ASSIGNMENT = "keyword.operator.assignment.cairn";
const ARROW = "keyword.operator.arrow.cairn";
const NUMBER = "constant.numeric.cairn";

/** Each grammar token of `line` that a pattern names, as its text and its innermost scope. */
async function highlighted(line: string): Promise<[string, string][]> {
  const highlighter = await loadHighlighter();
  const [tokens] = highlighter.codeToTokensBase(line, {
    lang: "cairn",
    theme: "github-light",
    includeExplanation: true,
  });
  return tokens
    .flatMap((token) => token.explanation ?? [])
    .map(({ content, scopes }): [string, string] => [content, scopes[scopes.length - 1].scopeName])
    .filter(([, scope]) => !scope.startsWith("meta.") && scope !== "source.cairn");
}

describe("the playground's highlighter", () => {
  it.each<[string, string, [string, string][]]>([
    [
      "a logic line's keyword and its infix and prefix primitives",
      "  logic sig.lamps = sig.power and not sig.day",
      [
        ["logic", STATEMENT],
        ["and", LOGICAL],
        ["not", LOGICAL],
      ],
    ],
    [
      "a called primitive and the operands it names",
      "  logic sig.mem = latch(set=sig.a, reset=sig.b)",
      [
        ["logic", STATEMENT],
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
        ["logic", STATEMENT],
        ["pulse", BUILTIN],
        ["4", NUMBER],
        ["# monostable", "comment.line.number-sign.cairn"],
      ],
    ],
    [
      "a truth table and its rows",
      "  assert truth(sig.a, sig.b -> sig.out) { 00->0; 11->1 }",
      [
        ["assert", STATEMENT],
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
      "a latency bound",
      "  assert latency(sig.in -> sig.out) <= 4",
      [
        ["assert", STATEMENT],
        ["latency", ASSERTION],
        ["->", ARROW],
        ["<=", "keyword.operator.comparison.cairn"],
        ["4", NUMBER],
      ],
    ],
    [
      "a bounded-eventually property",
      "  assert always(sig.button -> eventually sig.door_open within 8)",
      [
        ["assert", STATEMENT],
        ["always", ASSERTION],
        ["->", ARROW],
        ["eventually", ASSERTION],
        ["within", ASSERTION],
        ["8", NUMBER],
      ],
    ],
    [
      "a part's requires line",
      "  requires java version>=1.21.4",
      [
        ["requires", STATEMENT],
        ["1.21", NUMBER],
        ["4", NUMBER],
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
    expect(await highlighted(line)).toEqual(expected);
  });
});
