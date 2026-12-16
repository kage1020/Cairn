import { existsSync } from "node:fs";

import { cloudflare } from "@cloudflare/vite-plugin";
import { defineConfig } from "vite";

const site = new URL("../dist/", import.meta.url);
// Vite skips a missing `publicDir` in silence, which would deploy a Worker with no pages.
if (!existsSync(new URL("index.html", site))) {
  throw new Error(`no site in ${site.pathname}; run \`pnpm run build\` in website/ first`);
}

export default defineConfig({ publicDir: "../dist", plugins: [cloudflare()] });
