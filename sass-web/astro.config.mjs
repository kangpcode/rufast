import { defineConfig } from "astro/config";
import sitemap from "@astrojs/sitemap";

export default defineConfig({
  site: "https://kangpcode.github.io/rufast",
  base: "/",
  output: "static",
  trailingSlash: "ignore",
  integrations: [sitemap()],
});
