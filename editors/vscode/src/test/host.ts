import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout } from "node:timers/promises";
import {
  OpenDialogOptions,
  Selection,
  Uri,
  commands,
  extensions,
  window,
  workspace,
} from "vscode";
import type { ReportShown } from "../extension";
import type {
  DiffBlocks,
  ServerEvent,
  ShowInfo,
  Typing,
} from "./server-event";

const EXTENSION_ID = "kage1020.cairn-lang";
const ACTIVATION_TIMEOUT_MS = 30_000;
const PIN_TIMEOUT_MS = 30_000;

/**
 * Waits for the `.crn` document the window opened with to activate the
 * extension, runs `cairn.setTarget` with the edition and version
 * `CAIRN_TEST_SET_TARGET` holds as JSON, runs `Cairn: Show Info` as the
 * `ShowInfo` `CAIRN_TEST_SHOW_INFO` holds as JSON says, and `Cairn: Diff
 * Blocks` as the `DiffBlocks` `CAIRN_TEST_DIFF_BLOCKS` holds says, types as
 * the `Typing` `CAIRN_TEST_TYPING` holds says, then stops its language client
 * through `deactivate`.
 */
export async function run(): Promise<void> {
  const extension = extensions.getExtension(EXTENSION_ID);
  if (!extension) {
    throw new Error(`${EXTENSION_ID} is not loaded in the test instance`);
  }
  const deadline = Date.now() + ACTIVATION_TIMEOUT_MS;
  while (!extension.isActive) {
    if (Date.now() > deadline) {
      throw new Error(
        `${EXTENSION_ID}: activate did not finish within ${ACTIVATION_TIMEOUT_MS / 1_000} s`,
      );
    }
    await setTimeout(100);
  }
  const asked = process.env.CAIRN_TEST_SET_TARGET;
  if (asked) {
    const [edition, version] = JSON.parse(asked) as [string, string];
    await commands.executeCommand("cairn.setTarget", edition, version);
    // A refused command writes nothing, so no new pin is coming.
    if (workspace.getConfiguration("cairn").get("target") === version) {
      await pinReached(version);
    }
  }
  const showInfo = process.env.CAIRN_TEST_SHOW_INFO;
  if (showInfo) {
    const { to, editor } = JSON.parse(showInfo) as ShowInfo;
    if (editor) {
      const language = editor === "untitled" ? "cairn" : "plaintext";
      await window.showTextDocument(
        await workspace.openTextDocument({ language, content: "" }),
      );
    }
    writeShown(to, await commands.executeCommand<ReportShown>("cairn.showInfo"));
  }
  const diffBlocks = process.env.CAIRN_TEST_DIFF_BLOCKS;
  if (diffBlocks) {
    const { to, structure, dialog } = JSON.parse(diffBlocks) as DiffBlocks;
    if (dialog) {
      const { shown, filters } = await withOpenDialog(
        dialog === "pick" ? [Uri.file(structure)] : undefined,
        () => commands.executeCommand<ReportShown>("cairn.showDiffBlocks"),
      );
      writeShown(to, shown, filters);
    } else {
      writeShown(
        to,
        await commands.executeCommand<ReportShown>(
          "cairn.showDiffBlocks",
          Uri.file(structure),
        ),
      );
    }
  }
  const typing = process.env.CAIRN_TEST_TYPING;
  if (typing) {
    const { to, documents } = JSON.parse(typing) as Typing;
    writeFileSync(to, JSON.stringify(await lastLinesTyped(documents)));
  }
  const main = join(extension.extensionPath, extension.packageJSON.main);
  const loaded = require.cache[require.resolve(main)];
  if (!loaded) {
    throw new Error(`${main} is not the module VS Code loaded`);
  }
  // VS Code's own deactivate at shutdown races the window's exit, which can
  // kill the stand-in before it records shutdown and exit.
  const { deactivate } = loaded.exports as typeof import("../extension");
  await deactivate();
}

/**
 * Each document's last line once its typed text is typed at its end, each in
 * a new `cairn` document that is closed again.
 */
async function lastLinesTyped(
  documents: Typing["documents"],
): Promise<string[]> {
  const lines = [];
  for (const [content, typed] of documents) {
    const editor = await window.showTextDocument(
      await workspace.openTextDocument({ language: "cairn", content }),
    );
    const { document } = editor;
    const end = document.lineAt(document.lineCount - 1).range.end;
    editor.selection = new Selection(end, end);
    for (const character of typed) {
      // VS Code re-indents a typed character only on a line it has tokenized,
      // which it does in the idle time between a person's keystrokes.
      await commands.executeCommand("editor.action.forceRetokenize");
      await commands.executeCommand("type", { text: character });
    }
    lines.push(document.lineAt(document.lineCount - 1).text);
    await commands.executeCommand("workbench.action.revertAndCloseActiveEditor");
  }
  return lines;
}

/**
 * Writes what a report command did to `to`, as `{ opened?, message?, filters? }`
 * JSON, with the filters its open dialog offered.
 */
function writeShown(
  to: string,
  shown: ReportShown,
  filters?: OpenDialogOptions["filters"],
): void {
  writeFileSync(
    to,
    JSON.stringify({
      opened: shown.opened?.getText(),
      message: shown.message,
      filters,
    }),
  );
}

/**
 * Runs `command` with `window.showOpenDialog` answering `picked`, and returns
 * what it did and the filters the dialog was asked to offer.
 */
async function withOpenDialog(
  picked: Uri[] | undefined,
  command: () => Thenable<ReportShown>,
): Promise<{ shown: ReportShown; filters?: OpenDialogOptions["filters"] }> {
  const stubbed = window as { showOpenDialog: typeof window.showOpenDialog };
  const showOpenDialog = stubbed.showOpenDialog;
  let filters: OpenDialogOptions["filters"];
  stubbed.showOpenDialog = async (options) => {
    filters = options?.filters;
    return picked;
  };
  try {
    return { shown: await command(), filters };
  } finally {
    stubbed.showOpenDialog = showOpenDialog;
  }
}

/**
 * Waits until a stand-in records a configuration change that pins `target`,
 * so the client is not stopped before the change reaches it.
 */
async function pinReached(target: string): Promise<void> {
  const record = process.env.CAIRN_TEST_RECORD;
  if (!record) {
    throw new Error("CAIRN_TEST_RECORD names no record to read the pin from");
  }
  const deadline = Date.now() + PIN_TIMEOUT_MS;
  for (;;) {
    const reached = readFileSync(record, "utf8")
      .split("\n")
      .filter((line) => line.length > 0)
      .some((line) => {
        const event = JSON.parse(line) as ServerEvent;
        return "pin" in event && event.pin.target === target;
      });
    if (reached) {
      return;
    }
    if (Date.now() > deadline) {
      throw new Error(
        `no stand-in received a pin of ${target} within ${PIN_TIMEOUT_MS / 1_000} s`,
      );
    }
    await setTimeout(100);
  }
}
