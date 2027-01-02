/** What a visitor has written in the playground, kept in their browser between visits. */

import type { Edition } from "./protocol";

const KEY = "cairn-playground";

/** The playground's choices, with the source while it differs from the example's. */
export interface Draft {
  example: string;
  edition: Edition;
  target: string;
  source?: string;
}

/** The two stores a draft is kept in: this tab's own, and the one each new tab starts from. */
export interface Stores {
  tab: Storage;
  browser: Storage;
}

/**
 * The draft to open the page with: this tab's own if it has one, so a tab left open elsewhere
 * replaces nothing here, or else the last one any tab kept.
 */
export function load(stores: () => Stores): Draft | undefined {
  try {
    const { tab, browser } = stores();
    return parse(tab.getItem(KEY)) ?? parse(browser.getItem(KEY));
  } catch {
    // A browser that blocks storage throws on the first touch of it.
    return undefined;
  }
}

/** Keep `draft`, and answer whether the browser took it. */
export function save(stores: () => Stores, draft: Draft): boolean {
  const text = JSON.stringify(draft);
  try {
    const { tab, browser } = stores();
    tab.setItem(KEY, text);
    browser.setItem(KEY, text);
    return true;
  } catch {
    return false;
  }
}

function parse(text: string | null): Draft | undefined {
  if (text === null) return undefined;
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return undefined;
  }
  if (typeof value !== "object" || value === null) return undefined;
  const { example, edition, target, source } = value as Record<string, unknown>;
  if (typeof example !== "string" || typeof target !== "string") return undefined;
  if (edition !== "java" && edition !== "bedrock") return undefined;
  if (source !== undefined && typeof source !== "string") return undefined;
  return { example, edition, target, source };
}
