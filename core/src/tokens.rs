//! Design tokens (Liquid Glass + Claymorphism).
//!
//! Single source of truth: `resources/design-tokens.json`.
//! This module parses the file and generates CSS variables (`--rf-*`)
//! for Web/Desktop and a Dart `ThemeExtension` snippet for Flutter.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct ColorSet {
    pub bg: String,
    pub surface: String,
    pub text: String,
    pub border: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Tint {
    pub light: ColorSet,
    pub dark: ColorSet,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Tokens {
    pub tints: BTreeMap<String, Tint>,
    pub radius: Radius,
    pub blur: Blur,
    pub saturate: Saturate,
    pub motion: Motion,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Radius {
    pub clay: u32,
    pub glass: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Blur {
    pub glass: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Saturate {
    pub glass: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Motion {
    pub duration_ms: u32,
    pub easing: String,
}

impl Tokens {
    pub fn from_json_str(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }

    /// Load design tokens from a JSON file on disk.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let p = path.as_ref();
        let raw = std::fs::read_to_string(p)
            .map_err(|e| format!("failed to read {}: {e}", p.display()))?;
        Self::from_json_str(&raw)
            .map_err(|e| format!("invalid tokens JSON in {}: {e}", p.display()))
    }

    /// Built-in default Liquid Glass + Claymorphism token set.
    pub fn default_builtin() -> Self {
        Self::from_json_str(
            r##"{
  "tints": {
    "aurora": {
      "light": { "bg": "#faf5ff", "surface": "#f3e8ff", "text": "#3b0764", "border": "#d8b4fe" },
      "dark": { "bg": "#1e1b4b", "surface": "#312e81", "text": "#e9d5ff", "border": "#4c1d95" }
    }
  },
  "radius": { "clay": 24, "glass": 20 },
  "blur": { "glass": 22 },
  "saturate": { "glass": 180 },
  "motion": { "duration_ms": 200, "easing": "cubic-bezier(.4,0,.2,1)" }
}"##,
        )
        .expect("builtin design tokens must be valid JSON")
    }

    /// Load design tokens from a JSON file on disk.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let p = path.as_ref();
        let raw = std::fs::read_to_string(p)
            .map_err(|e| format!("failed to read {}: {e}", p.display()))?;
        Self::from_json_str(&raw).map_err(|e| format!("invalid tokens JSON in {}: {e}", p.display()))
    }

    /// Built-in default Liquid Glass + Claymorphism token set.
    pub fn default_builtin() -> Self {
        Self::from_json_str(
            r##"{
  "tints": {
    "aurora": {
      "light": { "bg": "#faf5ff", "surface": "#f3e8ff", "text": "#3b0764", "border": "#d8b4fe" },
      "dark": { "bg": "#1e1b4b", "surface": "#312e81", "text": "#e9d5ff", "border": "#4c1d95" }
    }
  },
  "radius": { "clay": 24, "glass": 20 },
  "blur": { "glass": 22 },
  "saturate": { "glass": 180 },
  "motion": { "duration_ms": 200, "easing": "cubic-bezier(.4,0,.2,1)" }
}"##,
        )
        .expect("builtin design tokens must be valid JSON")
    }

    /// Generate CSS custom properties for every tint (light + dark),
    /// plus reduced-motion and reduced-transparency fallbacks.
    pub fn to_css_variables(&self) -> String {
        let mut out = String::new();

        // Base (theme-independent) tokens + default tint (first declared).
        out.push_str(":root {\n");
        out.push_str(&format!("  --rf-radius-clay: {}px;\n", self.radius.clay));
        out.push_str(&format!("  --rf-radius-glass: {}px;\n", self.radius.glass));
        out.push_str(&format!("  --rf-blur-glass: {}px;\n", self.blur.glass));
        out.push_str(&format!(
            "  --rf-saturate-glass: {}%;\n",
            self.saturate.glass
        ));
        out.push_str(&format!(
            "  --rf-motion-duration: {}ms;\n",
            self.motion.duration_ms
        ));
        out.push_str(&format!("  --rf-motion-easing: {};\n", self.motion.easing));
        if let Some((name, tint)) = self.tints.iter().next() {
            out.push_str(&format!("  /* default tint: {} (light) */\n", name));
            push_colors(&mut out, "  ", &tint.light);
        }
        out.push_str("}\n\n");

        // Per-tint light overrides.
        for (name, tint) in &self.tints {
            out.push_str(&format!("[data-tint=\"{}\"] {{\n", name));
            push_colors(&mut out, "  ", &tint.light);
            out.push_str("}\n");
        }
        out.push('\n');

        // Dark mode via media query (auto) and explicit attribute.
        let dark = self.dark_rules("  ");
        out.push_str("@media (prefers-color-scheme: dark) {\n");
        out.push_str(&dark);
        out.push_str("}\n\n");
        out.push_str("[data-theme=\"dark\"] {\n");
        out.push_str(&self.dark_rules("  "));
        out.push_str("}\n\n");

        // Fallback when backdrop-filter is unsupported: solid-ish surface.
        let fallback_surface = self
            .tints
            .values()
            .next()
            .map(|t| t.light.surface.clone())
            .unwrap_or_else(|| "rgba(255,255,255,0.9)".to_string());
        out.push_str("@supports not ((backdrop-filter: blur(1px)) or (-webkit-backdrop-filter: blur(1px))) {\n");
        out.push_str(&format!(
            "  .rf-glass {{ background: {}; }}\n",
            fallback_surface
        ));
        out.push_str("}\n\n");

        // Reduced transparency: drop the blur, keep a readable surface.
        out.push_str("@media (prefers-reduced-transparency: reduce) {\n");
        out.push_str("  .rf-glass { backdrop-filter: none; -webkit-backdrop-filter: none; }\n");
        out.push_str("}\n\n");

        // Reduced motion: neutralise animation durations.
        out.push_str("@media (prefers-reduced-motion: reduce) {\n");
        out.push_str("  :root { --rf-motion-duration: 0ms; }\n");
        out.push_str("}\n");

        out
    }

    /// Build the dark-mode colour rules (default + per-tint) at a given indent.
    fn dark_rules(&self, indent: &str) -> String {
        let mut out = String::new();
        if let Some((name, tint)) = self.tints.iter().next() {
            out.push_str(&format!("{} /* dark default tint: {} */\n", indent, name));
            out.push_str(&format!("{}:root {{\n", indent));
            push_colors(&mut out, &format!("{}  ", indent), &tint.dark);
            out.push_str(&format!("{}}}\n", indent));
        }
        for (name, tint) in &self.tints {
            out.push_str(&format!("{}[data-tint=\"{}\"] {{\n", indent, name));
            push_colors(&mut out, &format!("{}  ", indent), &tint.dark);
            out.push_str(&format!("{}}}\n", indent));
        }
        out
    }

    /// Generate a complete CSS stylesheet combining `--rf-*` custom properties
    /// with Liquid Glass & Claymorphism surface classes and RufastUI component defaults.
    pub fn to_css_stylesheet(&self) -> String {
        let mut out = self.to_css_variables();
        out.push_str(
            r#"
/* RufastUI: Liquid Glass + Claymorphism Base Styles */
page, .rf-page {
  display: block;
  min-height: 100vh;
  padding: 2rem 1.5rem;
  background: var(--rf-color-bg);
  color: var(--rf-color-text);
  font-family: system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  line-height: 1.6;
}
liquidnavbar, glasspanel, liquidmodal, .rf-glass {
  display: block;
  background: color-mix(in srgb, var(--rf-color-surface) 74%, transparent);
  backdrop-filter: blur(var(--rf-blur-glass)) saturate(var(--rf-saturate-glass));
  -webkit-backdrop-filter: blur(var(--rf-blur-glass)) saturate(var(--rf-saturate-glass));
  border: 1px solid rgba(255, 255, 255, 0.38);
  border-radius: var(--rf-radius-glass);
  padding: 1.25rem 1.5rem;
  box-shadow: 0 12px 32px rgba(15, 23, 42, 0.12);
  margin-bottom: 1rem;
}
claycard, alert, .rf-clay {
  display: block;
  background: var(--rf-color-surface);
  border: 1px solid var(--rf-color-border);
  border-radius: var(--rf-radius-clay);
  padding: 1.25rem;
  box-shadow:
    0 14px 28px rgba(15, 23, 42, 0.12),
    inset 3px 3px 6px rgba(255, 255, 255, 0.65),
    inset -3px -3px 8px rgba(15, 23, 42, 0.10);
  margin-bottom: 1rem;
}
claybutton, .rf-clay-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  cursor: pointer;
  user-select: none;
  font-weight: 600;
  padding: 0.7rem 1.35rem;
  border-radius: var(--rf-radius-clay);
  border: 1px solid var(--rf-color-border);
  background: var(--rf-color-surface);
  color: var(--rf-color-text);
  box-shadow:
    0 10px 20px rgba(15, 23, 42, 0.14),
    inset 2px 2px 4px rgba(255, 255, 255, 0.70),
    inset -2px -2px 6px rgba(15, 23, 42, 0.12);
  transition: transform var(--rf-motion-duration) var(--rf-motion-easing),
              box-shadow var(--rf-motion-duration) var(--rf-motion-easing);
}
claybutton:hover, .rf-clay-btn:hover {
  transform: translateY(-1px);
}
claybutton:active, .rf-clay-btn:active {
  transform: scale(0.97);
}
clayinput, .rf-clay-input {
  display: block;
  padding: 0.65rem 1rem;
  border-radius: var(--rf-radius-clay);
  border: 1px solid var(--rf-color-border);
  background: var(--rf-color-bg);
  color: var(--rf-color-text);
}
heading { display: block; font-size: 1.5rem; font-weight: 700; margin-bottom: 0.5rem; }
text { display: block; margin-bottom: 0.5rem; }
column { display: flex; flex-direction: column; gap: 0.75rem; }
row { display: flex; flex-direction: row; flex-wrap: wrap; gap: 0.75rem; align-items: center; }
grid { display: grid; gap: 1rem; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); }
"#,
        );
        out
    }

    /// Generate a Dart `ThemeExtension` and tint palette from the tokens.
    pub fn to_dart_theme_extension(&self) -> String {
        let mut tints_dart = String::new();
        for (name, tint) in &self.tints {
            tints_dart.push_str(&format!(
                "  '{name}': RufastTintPair(\n    light: RufastTintColors(bg: '{}', surface: '{}', text: '{}', border: '{}'),\n    dark: RufastTintColors(bg: '{}', surface: '{}', text: '{}', border: '{}'),\n  ),\n",
                tint.light.bg,
                tint.light.surface,
                tint.light.text,
                tint.light.border,
                tint.dark.bg,
                tint.dark.surface,
                tint.dark.text,
                tint.dark.border,
            ));
        }
        format!(
            "class RufastTintColors {{\n  final String bg;\n  final String surface;\n  final String text;\n  final String border;\n  const RufastTintColors({{required this.bg, required this.surface, required this.text, required this.border}});\n}}\n\nclass RufastTintPair {{\n  final RufastTintColors light;\n  final RufastTintColors dark;\n  const RufastTintPair({{required this.light, required this.dark}});\n}}\n\nclass RufastTheme extends ThemeExtension<RufastTheme> {{\n  final double radiusClay = {};\n  final double radiusGlass = {};\n  final double blurGlass = {};\n  final double saturateGlass = {};\n  final int motionDurationMs = {};\n  static const Map<String, RufastTintPair> tints = {{\n{tints_dart}  }};\n  const RufastTheme();\n  @override\n  RufastTheme copyWith() => const RufastTheme();\n  @override\n  RufastTheme lerp(covariant RufastTheme? other, double t) => this;\n}}\n",
            self.radius.clay,
            self.radius.glass,
            self.blur.glass,
            self.saturate.glass,
            self.motion.duration_ms
        )
    }
}

fn push_colors(out: &mut String, indent: &str, c: &ColorSet) {
    out.push_str(&format!("{indent}--rf-color-bg: {};\n", c.bg));
    out.push_str(&format!("{indent}--rf-color-surface: {};\n", c.surface));
    out.push_str(&format!("{indent}--rf-color-text: {};\n", c.text));
    out.push_str(&format!("{indent}--rf-color-border: {};\n", c.border));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r##"{
      "tints": {
        "aurora": {
          "light": {"bg":"#fff","surface":"#f5f3ff","text":"#1e1b4b","border":"#c4b5fd"},
          "dark": {"bg":"#0f0a1f","surface":"#1e1b4b","text":"#e9d5ff","border":"#4c1d95"}
        }
      },
      "radius": {"clay":24,"glass":20},
      "blur": {"glass":22},
      "saturate": {"glass":180},
      "motion": {"duration_ms":200,"easing":"cubic-bezier(.4,0,.2,1)"}
    }"##;

    #[test]
    fn parse_tokens() {
        let t = Tokens::from_json_str(SAMPLE).unwrap();
        assert_eq!(t.radius.clay, 24);
        assert!(t.tints.contains_key("aurora"));
    }

    #[test]
    fn generates_css() {
        let t = Tokens::from_json_str(SAMPLE).unwrap();
        let css = t.to_css_variables();
        assert!(css.contains("--rf-radius-clay: 24px;"));
        assert!(css.contains("--rf-blur-glass: 22px;"));
        // Per-tint + dark + accessibility fallbacks are emitted.
        assert!(css.contains("[data-tint=\"aurora\"]"));
        assert!(css.contains("prefers-color-scheme: dark"));
        assert!(css.contains("[data-theme=\"dark\"]"));
        assert!(css.contains("prefers-reduced-motion: reduce"));
        assert!(css.contains("prefers-reduced-transparency: reduce"));
        assert!(css.contains("@supports not"));
    }

    #[test]
    fn generates_stylesheet_and_dart_theme() {
        let t = Tokens::default_builtin();
        let sheet = t.to_css_stylesheet();
        assert!(sheet.contains(".rf-glass"));
        assert!(sheet.contains(".rf-clay"));
        assert!(sheet.contains("scale(0.97)"));
        let dart = t.to_dart_theme_extension();
        assert!(dart.contains("class RufastTheme"));
        assert!(dart.contains("aurora"));
    }

    #[test]
    fn parses_workspace_design_tokens_json() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../resources/design-tokens.json"
        );
        let t = Tokens::from_file(path).expect("resources/design-tokens.json must parse");
        assert!(t.tints.contains_key("aurora"));
        assert!(t.tints.contains_key("ocean"));
        assert!(t.tints.contains_key("sunset"));
        assert!(t.tints.contains_key("mint"));
        assert!(t.tints.contains_key("lavender"));
    }

    #[test]
    fn generates_stylesheet_and_dart_theme() {
        let t = Tokens::default_builtin();
        let sheet = t.to_css_stylesheet();
        assert!(sheet.contains(".rf-glass"));
        assert!(sheet.contains(".rf-clay"));
        assert!(sheet.contains("scale(0.97)"));
        let dart = t.to_dart_theme_extension();
        assert!(dart.contains("class RufastTheme"));
        assert!(dart.contains("aurora"));
    }

    #[test]
    fn parses_workspace_design_tokens_json() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../resources/design-tokens.json");
        let t = Tokens::from_file(path).expect("resources/design-tokens.json must parse");
        assert!(t.tints.contains_key("aurora"));
        assert!(t.tints.contains_key("ocean"));
        assert!(t.tints.contains_key("sunset"));
        assert!(t.tints.contains_key("mint"));
        assert!(t.tints.contains_key("lavender"));
    }
}
