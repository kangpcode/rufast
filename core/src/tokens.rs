//! Design tokens (Liquid Glass + Claymorphism).
//!
//! Single source of truth: `resources/design-tokens.json`.
//! This module parses the file and generates CSS variables (`--rf-*`)
//! for Web/Desktop and a Dart `ThemeExtension` snippet for Flutter.

use serde::Deserialize;
use std::collections::BTreeMap;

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

    /// Generate CSS custom properties for the default (aurora) tint.
    pub fn to_css_variables(&self) -> String {
        let mut out = String::new();
        out.push_str(":root {\n");
        if let Some(tint) = self.tints.get("aurora") {
            out.push_str(&format!(
                "  --rf-color-bg: {};\n  --rf-color-surface: {};\n  --rf-color-text: {};\n  --rf-color-border: {};\n",
                tint.light.bg, tint.light.surface, tint.light.text, tint.light.border
            ));
        }
        out.push_str(&format!("  --rf-radius-clay: {}px;\n", self.radius.clay));
        out.push_str(&format!("  --rf-radius-glass: {}px;\n", self.radius.glass));
        out.push_str(&format!("  --rf-blur-glass: {}px;\n", self.blur.glass));
        out.push_str(&format!(
            "  --rf-saturate-glass: {}%;\n",
            self.saturate.glass
        ));
        out.push_str(&format!(
            "  --rf-motion-duration: {}ms;\n  --rf-motion-easing: {};\n",
            self.motion.duration_ms, self.motion.easing
        ));
        out.push_str("}\n");
        out
    }

    /// Generate a minimal Dart ThemeExtension snippet.
    pub fn to_dart_theme_extension(&self) -> String {
        format!(
            "class RufastTheme extends ThemeExtension<RufastTheme> {{\n  final double radiusClay = {};\n  final double blurGlass = {};\n  const RufastTheme();\n  @override\n  RufastTheme copyWith() => const RufastTheme();\n  @override\n  RufastTheme lerp(covariant RufastTheme? other, double t) => this;\n}}\n",
            self.radius.clay, self.blur.glass
        )
    }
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
    }
}
