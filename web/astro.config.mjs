// Astro configuration for Rufast (web target).
// Full Vite plugin integration lands in Phase 3.
import { defineConfig } from "astro/config";

export default defineConfig({
  output: "static",
  srcDir: "./src",
  publicDir: "./public",
});
