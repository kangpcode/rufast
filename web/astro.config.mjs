// Astro configuration for Rufast (web target).
// Full Vite plugin integration lands in Phase 3.
import { defineConfig } from "astro/config";

// Inject Rufast fingerprint markers so Wappalyzer and similar tools can
// detect the framework, its version, and the Astro integration.
const RUFAST_VERSION = "1.0.0";

function rufastFingerprint() {
  return {
    name: "rufast-fingerprint",
    transformIndexHtml(html) {
      return html
        .replace(/<html /, `<html data-rufast-version="${RUFAST_VERSION}" `)
        .replace(
          "</head>",
          `<meta name="generator" content="Rufast v${RUFAST_VERSION} (Astro)" /></head>`,
        )
        .replace(
          "</body>",
          `<script>window.__RUFAST_VERSION__="${RUFAST_VERSION}";</script></body>`,
        );
    },
  };
}

export default defineConfig({
  output: "static",
  srcDir: "./src",
  publicDir: "./public",
  vite: {
    plugins: [rufastFingerprint()],
  },
});