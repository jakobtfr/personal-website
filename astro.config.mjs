import mdx from "@astrojs/mdx";
import sitemap from "@astrojs/sitemap";
import { defineConfig } from "astro/config";
import process from "node:process";

export default defineConfig({
  site: process.env.SITE_URL ?? "https://jakobtfr.github.io",
  base: process.env.BASE_PATH ?? "/personal-website",
  integrations: [mdx(), sitemap()],
});
