/** The playground: an editor whose source the worker compiles as it changes, and what it built. */

import type { HighlighterCore } from "@shikijs/core";
import { type Stores, load, save } from "./draft";
import { type Mark, loadHighlighter, render } from "./highlight";
import { INDENT, closeTable, enter } from "./indent";
import type {
  Answers,
  BlockArray,
  Compiled,
  Diagnostic,
  Edition,
  Request,
  Response,
  RunLevelMessage,
} from "./protocol";
import { type Strings, count, fill } from "./strings";
import { colourOf, counts, draw, showsNothing } from "./view";

const examples = import.meta.glob<string>("../../../examples/*.crn", {
  query: "?raw",
  import: "default",
  eager: true,
});

const EDITIONS: readonly Edition[] = ["java", "bedrock"];
const FIRST_EXAMPLE = "cottage";
const SETTLE_MS = 250;
const LATEST = "latest";

const stores = (): Stores => ({ tab: sessionStorage, browser: localStorage });

type Pending = {
  resolve: (value: Answers[keyof Answers]) => void;
  reject: (error: Unanswered) => void;
};

/** A request of kind `K` before it is numbered. */
type Unnumbered<K extends Request["kind"]> = Omit<Extract<Request, { kind: K }>, "id"> & {
  kind: K;
};

/**
 * Why a request has no answer: the worker failed on it, trapped on it and was restarted, or was
 * restarted before it answered.
 */
class Unanswered extends Error {
  constructor(
    message: string,
    readonly reason: "failed" | "trapped" | "restarted",
  ) {
    super(message);
  }
}

class Playground extends HTMLElement {
  private t!: Strings;
  private input!: HTMLTextAreaElement;
  private code!: HTMLElement;
  private example!: HTMLSelectElement;
  private edition!: HTMLSelectElement;
  private target!: HTMLSelectElement;
  /** The target chosen, which the list may not hold yet. */
  private chosenTarget = LATEST;
  private status!: HTMLElement;
  private findings!: HTMLElement;
  private summary!: HTMLElement;
  private structure!: HTMLSelectElement;
  private layers!: HTMLInputElement;
  private layersValue!: HTMLOutputElement;
  private canvas!: HTMLCanvasElement;
  private legend!: HTMLElement;
  private ir!: HTMLDetailsElement;
  private irText!: HTMLElement;
  private downloads!: HTMLElement;
  private viewer!: HTMLElement;
  private emptyView!: HTMLElement;

  private worker: Worker | undefined;
  private requests = new Map<number, Pending>();
  private nextId = 0;
  private version = "";
  private highlighter: HighlighterCore | undefined;
  private marks: Mark[] = [];
  private compiled: Compiled | undefined;
  private turns = 0;
  private settle: number | undefined;
  private generation = 0;
  private urls: string[] = [];
  private leaveOnTab = false;
  /** Whether an edit of the playground's own is being inserted, which fires `beforeinput` too. */
  private editing = false;
  private restarted = false;

  connectedCallback(): void {
    this.t = JSON.parse(this.dataset.strings ?? "{}") as Strings;
    const find = <T extends HTMLElement>(role: string): T => {
      const element = this.querySelector<T>(`[data-role="${role}"]`);
      if (!element) throw new Error(`the playground has no \`${role}\``);
      return element;
    };
    this.input = find("input");
    this.code = find("code");
    this.example = find("example");
    this.edition = find("edition");
    this.target = find("target");
    this.status = find("status");
    this.findings = find("findings");
    this.summary = find("summary");
    this.structure = find("structure");
    this.layers = find("layers");
    this.layersValue = find("layers-value");
    this.canvas = find("canvas");
    this.legend = find("legend");
    this.ir = find("ir");
    this.irText = find("ir-text");
    this.downloads = find("downloads");
    this.viewer = find("viewer");
    this.emptyView = find("empty-view");

    const names = Object.keys(examples)
      .map((path) => path.replace(/^.*\//, "").replace(/\.crn$/, ""))
      .sort();
    const draft = load(stores);
    const shown = draft && names.includes(draft.example) ? draft.example : FIRST_EXAMPLE;
    for (const name of names) this.example.append(new Option(name, name, false, name === shown));
    for (const edition of EDITIONS) {
      this.edition.append(new Option(edition, edition, false, edition === draft?.edition));
    }
    this.chosenTarget = draft?.target ?? LATEST;
    this.input.value = draft?.source ?? this.exampleSource();

    this.input.addEventListener("input", () => this.edited());
    this.input.addEventListener("scroll", () => this.followScroll());
    this.input.addEventListener("keydown", (event) => this.keyDown(event));
    this.input.addEventListener("beforeinput", (event) => this.beforeInput(event));
    this.example.addEventListener("change", () => this.putExample(this.example));
    const reset = find("reset");
    reset.addEventListener("click", () => this.putExample(reset));
    this.edition.addEventListener("change", () => {
      this.chosenTarget = LATEST;
      this.keep();
      this.listTargets();
    });
    this.target.addEventListener("change", () => {
      this.chosenTarget = this.target.value;
      this.keep();
      this.compileNow();
    });
    window.addEventListener("pagehide", () => {
      if (this.settle !== undefined) this.keep();
    });
    this.structure.addEventListener("change", () => this.structureChanged());
    this.layers.addEventListener("input", () => this.redraw());
    find("rotate").addEventListener("click", () => {
      this.turns += 1;
      this.redraw();
    });
    this.ir.addEventListener("toggle", () => this.fillIr());
    new ResizeObserver(() => this.redraw()).observe(this.canvas);
    new MutationObserver(() => this.redraw()).observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["data-theme"],
    });

    this.paint();
    void loadHighlighter().then((highlighter) => {
      this.highlighter = highlighter;
      this.paint();
    });
    this.status.textContent = this.t.loading;
    this.spawn();
  }

  /** The source of the example chosen. */
  private exampleSource(): string {
    return examples[`../../../examples/${this.example.value}.crn`] ?? "";
  }

  /** Put the example chosen in the editor as an edit undo takes back, then focus `control`. */
  private putExample(control: HTMLElement): void {
    this.input.focus({ preventScroll: true });
    this.input.select();
    insert(this.input, this.exampleSource());
    this.input.setSelectionRange(0, 0);
    this.input.scrollTo(0, 0);
    control.focus({ preventScroll: true });
  }

  /**
   * Keep what the page holds in the browser, the text only where it is not the example's own. Where
   * the browser keeps nothing, leaving the page asks before it drops such a text.
   */
  private keep(): void {
    window.clearTimeout(this.settle);
    this.settle = undefined;
    const source = this.input.value === this.exampleSource() ? undefined : this.input.value;
    const kept = save(stores, {
      example: this.example.value,
      edition: this.edition.value as Edition,
      target: this.chosenTarget,
      source,
    });
    window.onbeforeunload =
      kept || source === undefined ? null : (event) => event.preventDefault();
  }

  private spawn(): void {
    this.worker?.terminate();
    for (const pending of this.requests.values()) {
      pending.reject(new Unanswered("restarted", "restarted"));
    }
    this.requests.clear();
    const worker = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
    worker.onmessage = (event: MessageEvent<Response>) => this.answered(event.data);
    // The worker script did not load, or threw outside a request.
    worker.onerror = (event) => {
      event.preventDefault();
      this.loadFailed(event.message || this.t.workerFailed);
    };
    worker.onmessageerror = () => this.loadFailed(this.t.workerFailed);
    this.worker = worker;
  }

  private answered(message: Response): void {
    if (message.kind === "ready") {
      this.version = message.version;
      // After a crash, compiling the same source again would only crash again; the next edit will.
      if (this.restarted) this.restarted = false;
      else this.listTargets();
      return;
    }
    if (message.kind === "unavailable") {
      this.unavailable();
      return;
    }
    if (message.kind === "load-failed") {
      this.loadFailed(message.message);
      return;
    }
    const pending = this.requests.get(message.id);
    this.requests.delete(message.id);
    if (message.kind === "answer") {
      pending?.resolve(message.value);
    } else if (message.trapped) {
      pending?.reject(new Unanswered(message.message, "trapped"));
      this.status.textContent = this.t.crashed;
      this.restarted = true;
      this.spawn();
    } else {
      pending?.reject(new Unanswered(message.message, "failed"));
    }
  }

  private ask<K extends keyof Answers>(request: Unnumbered<K>): Promise<Answers[K]> {
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      // The worker answers a request with the value its kind names.
      this.requests.set(id, { resolve: resolve as Pending["resolve"], reject });
      this.worker?.postMessage({ ...request, id });
    });
  }

  /** Says the worker cannot compile, and why, and stops offering what it would run. */
  private loadFailed(message: string): void {
    this.version = "";
    this.status.textContent = fill(this.t.loadFailed, { message });
    for (const control of [this.edition, this.target]) control.disabled = true;
    this.clearDownloads();
  }

  /** Says the worker failed on a request it did not trap on, which leaves nothing current. */
  private failed(error: unknown): void {
    if (!(error instanceof Unanswered) || error.reason !== "failed") return;
    console.error("cairn-lang-wasm:", error.message);
    this.status.textContent = fill(this.t.failed, { message: error.message });
    this.clearDownloads();
  }

  private unavailable(): void {
    this.status.replaceChildren(this.t.unavailable, " ");
    const link = document.createElement("a");
    link.href = "/development/#the-playgrounds-module";
    link.textContent = this.t.unavailableLink;
    this.status.append(link);
    for (const control of [this.edition, this.target]) control.disabled = true;
  }

  /** Lists the targets the chosen edition builds for, then compiles at the one chosen. */
  private listTargets(): void {
    this.ask({ kind: "targets", edition: this.edition.value as Edition }).then(
      (targets) => this.targetsListed(targets),
      (error: unknown) => this.failed(error),
    );
  }

  private targetsListed(targets: Answers["targets"]): void {
    this.target.replaceChildren(
      new Option(fill(this.t.latest, { version: targets.latest }), LATEST),
      ...targets.versions
        .slice()
        .reverse()
        .map((version) => new Option(version, version)),
    );
    if (!targets.versions.includes(this.chosenTarget)) this.chosenTarget = LATEST;
    this.target.value = this.chosenTarget;
    this.compileNow();
  }

  private edited(): void {
    // An answer still on its way is for the text before this edit.
    this.generation += 1;
    this.paint();
    window.clearTimeout(this.settle);
    this.settle = window.setTimeout(() => {
      this.keep();
      this.compileNow();
    }, SETTLE_MS);
  }

  private compileNow(): void {
    if (!this.version) return;
    const generation = ++this.generation;
    const source = this.input.value;
    this.status.textContent = this.t.compiling;
    this.ask({
      kind: "compile",
      source,
      edition: this.edition.value as Edition,
      target: this.target.value || LATEST,
    }).then(
      (compiled) => {
        if (generation === this.generation) this.show(compiled, source);
      },
      (error: unknown) => {
        if (generation === this.generation) this.failed(error);
      },
    );
  }

  private show(compiled: Compiled, source: string): void {
    this.compiled = compiled;
    this.status.textContent = compiled.ok
      ? fill(this.t.built, { version: this.version })
      : this.t.refused;
    this.marks = [
      ...compiled.diagnostics.map((d) => ({
        start: offsetOf(source, d.line, d.col),
        end: offsetOf(source, d.end_line, d.end_col),
        severity: d.severity,
      })),
      ...compiled.run_level
        .filter((m) => m.line !== undefined && m.col !== undefined)
        .map((m) => {
          const start = offsetOf(source, m.line ?? 1, m.col ?? 1);
          return { start, end: start, severity: m.severity };
        }),
    ];
    this.paint();
    this.listFindings(compiled, source);
    this.showResult(compiled);
    this.offerDownloads(compiled);
  }

  private paint(): void {
    render(this.code, this.input.value, this.marks, this.highlighter);
    this.followScroll();
  }

  private followScroll(): void {
    this.code.scrollTop = this.input.scrollTop;
    this.code.scrollLeft = this.input.scrollLeft;
  }

  private keyDown(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      this.leaveOnTab = true;
      return;
    }
    const leave = this.leaveOnTab;
    this.leaveOnTab = false;
    if (event.key === "Tab" && !event.shiftKey && !event.altKey && !event.ctrlKey && !leave) {
      event.preventDefault();
      insert(this.input, INDENT);
    } else if (event.key === "Enter" && !event.shiftKey && !event.altKey && !event.ctrlKey) {
      event.preventDefault();
      this.edit(enter);
    }
  }

  // Not read off the key press, since which keys type a `}` depends on the keyboard.
  private beforeInput(event: InputEvent): void {
    if (event.inputType !== "insertText" || event.data !== "}" || this.editing) return;
    event.preventDefault();
    this.edit(closeTable);
  }

  private edit(edit: typeof enter): void {
    const { value, selectionStart, selectionEnd } = this.input;
    const { start, end, text } = edit(value, selectionStart, selectionEnd);
    this.input.setSelectionRange(start, end);
    this.editing = true;
    insert(this.input, text);
    this.editing = false;
  }

  private listFindings(compiled: Compiled, source: string): void {
    const all: (Diagnostic | RunLevelMessage)[] = [...compiled.diagnostics, ...compiled.run_level];
    const errors = all.filter((d) => d.severity === "error").length;
    const warnings = all.length - errors;
    this.summary.textContent = all.length
      ? [count(this.t.errors, errors), count(this.t.warnings, warnings)].join(this.t.and)
      : this.t.noFindings;
    this.findings.replaceChildren(
      ...all.map((finding) => {
        const item = document.createElement("li");
        item.className = `cp-finding cp-finding-${finding.severity}`;
        const head = document.createElement(finding.line === undefined ? "span" : "button");
        head.className = "cp-finding-head";
        const where = finding.line === undefined ? "" : ` ${finding.line}:${finding.col}`;
        const code = finding.code ? `[${finding.code}]` : "";
        head.textContent = `${finding.severity}${code}${where}: ${finding.primary}`;
        if (head instanceof HTMLButtonElement) {
          head.type = "button";
          head.addEventListener("click", () => {
            const offset = offsetOf(source, finding.line ?? 1, finding.col ?? 1);
            this.input.focus();
            this.input.setSelectionRange(offset, offset);
          });
        }
        item.append(head);
        if (finding.notes?.length) {
          const notes = document.createElement("ul");
          for (const note of finding.notes) {
            const line = document.createElement("li");
            line.textContent =
              note.line === undefined ? note.message : `${note.line}:${note.col}: ${note.message}`;
            notes.append(line);
          }
          item.append(notes);
        }
        return item;
      }),
    );
  }

  private showResult(compiled: Compiled): void {
    const keys = compiled.ir ? Object.keys(compiled.ir.structures) : [];
    this.viewer.hidden = keys.length === 0;
    this.emptyView.hidden = keys.length > 0;
    const kept = keys.includes(this.structure.value) ? this.structure.value : keys[0];
    this.structure.replaceChildren(...keys.map((key) => new Option(key, key, false, key === kept)));
    this.structure.disabled = keys.length < 2;
    this.structureChanged(true);
    if (this.ir.open) this.fillIr();
  }

  private current(): BlockArray | undefined {
    return this.compiled?.ir?.structures[this.structure.value];
  }

  private structureChanged(keepLayers = false): void {
    const array = this.current();
    if (!array) return;
    const all = this.layers.value === this.layers.max;
    this.layers.max = String(array.dims.y);
    if (!keepLayers || all || Number(this.layers.value) > array.dims.y) {
      this.layers.value = String(array.dims.y);
    }
    this.listPalette(array);
    this.redraw();
  }

  private redraw(): void {
    const array = this.current();
    if (!array || this.viewer.hidden) return;
    const layers = Number(this.layers.value);
    this.layersValue.value = `${layers} / ${array.dims.y}`;
    const background = getComputedStyle(this.canvas).getPropertyValue("--cp-canvas").trim();
    draw(this.canvas, { array, layers, turns: this.turns }, background || "transparent");
    const { x, y, z } = array.dims;
    this.canvas.setAttribute(
      "aria-label",
      `${this.structure.value}: ${x} × ${y} × ${z}, ${this.layersValue.value}`,
    );
  }

  private listPalette(array: BlockArray): void {
    const tally = counts(array);
    this.legend.replaceChildren(
      ...array.palette.flatMap((state, index) => {
        if (showsNothing(array, index) || !tally[index]) return [];
        const item = document.createElement("li");
        const swatch = document.createElement("span");
        swatch.className = "cp-swatch";
        swatch.style.background = colourOf(state);
        const properties = Object.entries(state.properties ?? {})
          .map(([name, value]) => `${name}=${value}`)
          .join(",");
        const label = document.createElement("code");
        label.textContent = properties ? `${state.id}[${properties}]` : state.id;
        item.append(swatch, label, `× ${tally[index]}`);
        return [item];
      }),
    );
  }

  private fillIr(): void {
    if (!this.ir.open) return;
    this.irText.textContent = this.compiled?.ir ? JSON.stringify(this.compiled.ir, null, 2) : "";
  }

  private clearDownloads(): void {
    for (const url of this.urls) URL.revokeObjectURL(url);
    this.urls = [];
    const none = document.createElement("p");
    none.textContent = this.t.noDownloads;
    this.downloads.replaceChildren(none);
  }

  private offerDownloads(compiled: Compiled): void {
    this.clearDownloads();
    if (!compiled.artifacts.length) return;
    const list = document.createElement("ul");
    for (const artifact of compiled.artifacts) {
      const url = URL.createObjectURL(
        new Blob([artifact.bytes as BlobPart], { type: "application/octet-stream" }),
      );
      this.urls.push(url);
      const link = document.createElement("a");
      link.href = url;
      link.download = artifact.name;
      link.textContent = artifact.name;
      const item = document.createElement("li");
      item.append(link, ` (${artifact.bytes.length.toLocaleString()} B)`);
      list.append(item);
    }
    this.downloads.replaceChildren(list);
  }
}

/** The UTF-16 offset of 1-based `line` and `col`, a column counted in Unicode scalar values. */
function offsetOf(source: string, line: number, col: number): number {
  let offset = 0;
  for (let at = 1; at < line; at += 1) {
    const next = source.indexOf("\n", offset);
    if (next < 0) return source.length;
    offset = next + 1;
  }
  for (let at = 1; at < col && offset < source.length && source[offset] !== "\n"; at += 1) {
    offset += (source.codePointAt(offset) ?? 0) > 0xffff ? 2 : 1;
  }
  return offset;
}

/** Type `text` over the selection, keeping the browser's undo history where it can. */
function insert(input: HTMLTextAreaElement, text: string): void {
  if (!document.execCommand("insertText", false, text)) {
    input.setRangeText(text, input.selectionStart, input.selectionEnd, "end");
    input.dispatchEvent(new Event("input"));
  }
}

customElements.define("cairn-playground", Playground);
