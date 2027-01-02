import type { APIRoute } from "astro";

import {
  houseSections,
  kilobytes,
  markdownPages,
  markdownUrl,
  sidebarGroups,
  summary,
  type Page,
} from "../llms";

export const GET: APIRoute = async ({ site }) => {
  if (!site) {
    throw new Error("llms.txt links absolute URLs, so `site` must be set in astro.config.mjs");
  }
  const link = (page: Page) => `[${page.data.title}](${markdownUrl(page, site)})`;
  const groups = (await sidebarGroups()).map(({ label, pages }) => {
    const links = pages.map((page) => `- ${link(page)}: ${page.data.description}`);
    return `## ${label}\n\n${links.join("\n")}`;
  });
  const pages = await markdownPages();
  const authoring = pages.find((page) => page.id === "authoring");
  if (!authoring) {
    throw new Error("llms.txt opens with the page `authoring`, which the site does not have");
  }
  const spec = pages.filter((page) => /^spec(\/|$)/.test(page.id));
  const sections = (await houseSections()).map(({ page, titles }) => {
    const quoted = titles.map((title) => `"${title}"`).join(", ");
    return `- ${link(page)}: ${quoted}`;
  });
  const full = new URL("/llms-full.txt", site);
  const text = `# Cairn

> ${summary}

To write a build, read ${link(authoring)} first. It shows where each cell
is, every member a house is built from with its keys, recipes, and whole files that compile, in
${kilobytes([authoring])} KB. The specification is ${kilobytes(spec)} KB, and "The sections a house rests on" below names the parts
of it to read when that page does not answer.

The specification is normative: where the compiler and the specification disagree, the compiler is
wrong. Each page below is linked as Markdown, at the page's URL followed by \`index.md\`, and
[llms-full.txt](${full}) holds every one of them in a single file.
Most pages have a Japanese copy at the same path under \`/ja/\`.

An installed \`cairn\` carries these pages for the release it was built from, which makes it the copy
to read when one is at hand, since this site follows the latest release:

- \`cairn docs\` lists the pages, and \`cairn docs spec/syntax\` prints one.
- \`cairn docs spec/lint "Error vs warning"\` prints the part of a page a citation names, and
  \`cairn docs /spec/#two-version-axes\` the part a link names. Each link below works as written.
- \`cairn check FILE --format json\` says what is wrong with a source, what would be valid, and how
  to fix it.

## When to use Cairn

Reach for Cairn when a task asks for a Minecraft build as a file someone loads into the game:

- Design a house, tower, wall or other structure and hand it over as a Java \`.nbt\` structure
  file, a Litematica \`.litematic\` or Sponge \`.schem\` schematic, or a Bedrock \`.mcstructure\`,
  for a structure block, a schematic mod, a datapack or an add-on.
- Edit a build as text: change a material across the whole build with a theme, move an opening, or
  resize a wall, and recompile instead of editing every block.
- Ship one build to both editions, or to several Minecraft versions, from one source.
- Lay out a redstone circuit from a description of its logic, and simulate it before it is placed.
- Convert a structure file or schematic that already exists into a source to keep and edit.
  \`cairn import\` reads any of the four kinds above back as a \`.crn\` of raw members, which
  recover the blocks and not the intent. Lifting them into walls, windows and themes is your job.

Cairn is generation-first: the \`.crn\` source is what to keep and edit. It writes structure files,
not datapack functions or mods.

To use it, install the compiler with \`cargo install cairn-lang-cli\`, write a \`.crn\` source, and
iterate:

1. \`cairn check FILE --format json\` until it reports no errors.
2. \`cairn lower FILE\` to see each layer of the build as ASCII and confirm the shape.
3. \`cairn compile FILE --edition java --target 1.21.4\` (or \`--edition bedrock\` with a Bedrock
   version) to write the structure files and their lockfile. \`--structure-format litematic\` or
   \`schem\` writes Java's as schematics instead.

To convert an existing build, start from \`cairn import STRUCTURE\`, rewrite the raw members it
wrote, and run \`cairn diff-blocks STRUCTURE FILE\` until it reports that the lift converges. It
names each region that differs, with its likely cause.

## The sections a house rests on

A house, its furniture and a site of several need only these sections of the specification.
\`cairn docs spec/syntax "Selectors"\` prints one alone:

${sections.join("\n")}

${groups.join("\n\n")}
`;
  return new Response(text);
};
