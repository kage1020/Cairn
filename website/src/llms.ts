import { getCollection, type CollectionEntry } from "astro:content";

import { sidebar } from "../sidebar.mjs";

export type Page = CollectionEntry<"docs">;

/** Every Markdown page the build renders, in every locale; an MDX page is left out. */
export async function markdownPages(): Promise<Page[]> {
  return getCollection(
    "docs",
    // Starlight leaves a draft out of a production build, and `cairn-lang-docs` does too.
    (page) =>
      (page.filePath?.endsWith(".md") ?? false) && !(import.meta.env.PROD && page.data.draft),
  );
}

/** A page as Markdown: its title as a heading over its body, the text `cairn docs` prints. */
export function asMarkdown(page: Page): string {
  return `# ${page.data.title}\n\n${(page.body ?? "").trim()}\n`;
}

/** The URL a page's Markdown is served at. */
export function markdownUrl(page: Page, site: URL): URL {
  return new URL(`/${page.id}/index.md`, site);
}

/** The sidebar's groups with the English Markdown pages each lists, empty groups left out. */
export async function sidebarGroups(): Promise<{ label: string; pages: Page[] }[]> {
  const pages = new Map((await markdownPages()).map((page) => [page.id, page]));
  return sidebar
    .map((group) => ({
      label: group.label,
      pages: group.items.flatMap((item) => pages.get(item.slug) ?? []),
    }))
    .filter((group) => group.pages.length > 0);
}

/**
 * The sections a house, its furniture and a site of several rest on, by page and by title without
 * the number, in the order to read them.
 */
const HOUSE_SECTIONS: [string, string[]][] = [
  ["spec/syntax", ["Literals and separators", "Nesting", "Selectors", "Keyword reference"]],
  [
    "spec/compilation",
    ["Phase evaluation", "Gable roof voxel rules", "Level grouping and volume derivation"],
  ],
  [
    "spec/materials-themes",
    ["Slots as dependency injection", "Canonical vocabulary", "Raw blocks"],
  ],
  ["spec/blockstate", ["Derive by default, promote on override"]],
  [
    "spec/components-editing-sites",
    ["A `def` placed in a body", "The furniture library", "Origin selectors"],
  ],
];

/** The pages of {@link HOUSE_SECTIONS} with the titles to read on each, all of them headings. */
export async function houseSections(): Promise<{ page: Page; titles: string[] }[]> {
  const pages = new Map((await markdownPages()).map((page) => [page.id, page]));
  return HOUSE_SECTIONS.map(([id, titles]) => {
    const page = pages.get(id);
    const headings = (page?.body ?? "")
      .split("\n")
      .flatMap((line) => /^#{2,6} (?:[\d.]+ )?(.+)$/.exec(line)?.[1] ?? []);
    const missing = titles.find((title) => !headings.includes(title));
    if (!page || missing) {
      throw new Error(`/llms.txt names "${missing}" on ${id}, which has no such heading`);
    }
    return { page, titles };
  });
}

/** The size of what {@link asMarkdown} makes of `pages`, in whole kilobytes. */
export function kilobytes(pages: Page[]): number {
  return Math.round(new TextEncoder().encode(pages.map(asMarkdown).join("")).length / 1000);
}

/** What Cairn is, in one sentence. */
export const summary =
  "Cairn is a description language for Minecraft builds: a `.crn` file declares intent (walls, " +
  "roofs, windows, themes, redstone) and the `cairn` compiler resolves it into structure files " +
  "for the Minecraft edition and version it is asked to build for.";
