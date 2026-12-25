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

/** `line` without its strings and its comment, whose braces are text. */
const code = (line: string): string => line.replace(/"[^"]*"?|#.*/g, "");

/** A line that leaves a truth table open: a row, a blank line or a comment. */
const staysInTable = /^\s*([01;-]|$)/;

/** The indent of the line whose `{` is still open where `before` ends, if a table is. */
function openerIndent(before: string): string | undefined {
  for (const line of before.split("\n").reverse()) {
    const brace = /[{}](?=[^{}]*$)/.exec(code(line))?.[0];
    if (brace === "{") return spacesAt(line);
    if (brace === "}" || !staysInTable.test(code(line))) return undefined;
  }
  return undefined;
}

/** What Enter does with `start` to `end` selected. */
export function enter(source: string, start: number, end: number): Edit {
  const before = source.slice(0, start);
  const [after] = source.slice(end).split("\n", 1);
  const closing = closesTable.test(after) ? openerIndent(before) : undefined;
  if (closing !== undefined) {
    return { start, end: end + spacesAt(after).length, text: `\n${closing}` };
  }
  const line = lastLine(before);
  return { start, end, text: `\n${spacesAt(line)}${opensBody.test(line) ? INDENT : ""}` };
}

/** What typing a `}` does with `start` to `end` selected. */
export function closeTable(source: string, start: number, end: number): Edit {
  const before = source.slice(0, start);
  const line = lastLine(before);
  const closing = line.trim() === "" ? openerIndent(before) : undefined;
  if (closing === undefined) return { start, end, text: "}" };
  return { start: start - line.length, end, text: `${closing}}` };
}
