import { bindings, defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "cairn",
    entrypoint: "index.ts",
    compatibilityDate: "2026-06-14",
    assets: {
      notFoundHandling: "404-page",
      // These paths have one representation, so they skip the Worker and its quota.
      runWorkerFirst: [
        "/*",
        "!/_astro/*",
        "!/pagefind/*",
        "!/favicon.svg",
        "!/og.png",
        "!/llms.txt",
        "!/llms-full.txt",
        "!/sitemap-*",
      ],
    },
    env: { ASSETS: bindings.assets() },
  },
});
