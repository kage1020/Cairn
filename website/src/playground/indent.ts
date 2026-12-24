/** The editor's automatic indentation, by the rules the VS Code extension declares. */

import language from "../../../editors/vscode/language-configuration.json";

/** One level of nesting. */
export const INDENT = "  ";

/** `text` in place of the source from `start` to `end`. */
export interface Edit {
  start: number;
  end: number;
  text: string;
}

const opensBody = new RegExp(language.indentationRules.increaseIndentPattern);
const closesTable = new RegExp(language.indentationRules.decreaseIndentPattern);

const spacesAt = (text: string): string => /^ */.exec(text)?.[0] ?? "";

const lastLine = (text: string): string => text.slice(text.lastIndexOf("\n") + 1);

/** The indent of a `}` that starts the line after `before`: the one its table's opener has. */
function closingIndent(before: string): string {
  const above = lastLine(before.trimEnd());
  return opensBody.test(above) ? spacesAt(above) : spacesAt(above).slice(INDENT.length);
}

/** What Enter does with `start` to `end` selected. */
export function enter(source: string, start: number, end: number): Edit {
  const before = source.slice(0, start);
  const [after] = source.slice(end).split("\n", 1);
  if (closesTable.test(after)) {
    return { start, end: end + spacesAt(after).length, text: `\n${closingIndent(before)}` };
  }
  const line = lastLine(before);
  return { start, end, text: `\n${spacesAt(line)}${opensBody.test(line) ? INDENT : ""}` };
}

/** What typing a `}` does with `start` to `end` selected. */
export function closeTable(source: string, start: number, end: number): Edit {
  const before = source.slice(0, start);
  const line = lastLine(before);
  if (line.trim() !== "") return { start, end, text: "}" };
  return { start: start - line.length, end, text: `${closingIndent(before)}}` };
}
