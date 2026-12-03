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

    /// Generate a minimal Dart ThemeExtension snippet.
    pub fn to_dart_theme_extension(&self) -> String {
        format!(
            "class RufastTheme extends ThemeExtension<RufastTheme> {{\n  final double radiusClay = {};\n  final double radiusGlass = {};\n  final double blurGlass = {};\n  final double saturateGlass = {};\n  final int motionDurationMs = {};\n  const RufastTheme();\n  @override\n  RufastTheme copyWith() => const RufastTheme();\n  @override\n  RufastTheme lerp(covariant RufastTheme? other, double t) => this;\n}}\n",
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
}
