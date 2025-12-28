//! Framework component generation for icons.
//!
//! This module provides methods to generate framework-specific components
//! from icons, supporting React, Vue, Svelte, Solid, Qwik, and Astro.

use regex::{Captures, Regex};

use crate::model::Icon;

impl Icon {
    /// Generate complete SVG markup for this icon.
    ///
    /// # Arguments
    ///
    /// * `default_size` - Default size to use if icon doesn't specify width/height
    ///
    /// # Returns
    ///
    /// Complete SVG markup as a string.
    pub fn to_svg(&self, default_size: u32) -> String {
        let w = self.width.unwrap_or(default_size);
        let h = self.height.unwrap_or(default_size);
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}" width="{}" height="{}" fill="currentColor">{}</svg>"#,
            w, h, w, h, self.body
        )
    }

    /// Generate a React component for this icon.
    ///
    /// # Arguments
    ///
    /// * `name` - Component name (PascalCase recommended)
    /// * `typescript` - Whether to generate TypeScript
    ///
    /// # Returns
    ///
    /// React component code as a string.
    pub fn to_react(&self, name: &str, typescript: bool) -> String {
        let svg = self.to_svg(24);
        let jsx = svg_to_jsx(&svg);
        
        // Inject props into SVG
        let re_svg = Regex::new(r"<svg (.*?)>").unwrap();
        let jsx_with_props = re_svg.replace(&jsx, "<svg $1 {...props}>").to_string();

        if typescript {
            format!(
                r#"import type {{ SVGProps }} from 'react';

export function {}(props: SVGProps<SVGSVGElement>) {{
  return (
    {}
  );
}}

export default {};
"#,
                name, jsx_with_props, name
            )
        } else {
            format!(
                r#"export function {}(props) {{
  return (
    {}
  );
}}

export default {};
"#,
                name, jsx_with_props, name
            )
        }
    }

    /// Generate a Vue SFC (Single File Component) for this icon.
    ///
    /// # Arguments
    ///
    /// * `typescript` - Whether to use TypeScript in script section
    ///
    /// # Returns
    ///
    /// Vue SFC code as a string.
    pub fn to_vue(&self, typescript: bool) -> String {
        let svg = self.to_svg(24);
        
        // Inject v-bind for props
        let re_svg = Regex::new(r"<svg (.*?)>").unwrap();
        let svg_with_props = re_svg.replace(&svg, "<svg $1 v-bind=\"$attrs\">").to_string();

        if typescript {
            format!(
                r#"<template>
  {}
</template>

<script setup lang="ts">
defineOptions({{ inheritAttrs: false }});
</script>
"#,
                svg_with_props
            )
        } else {
            format!(
                r#"<template>
  {}
</template>

<script setup>
defineOptions({{ inheritAttrs: false }});
</script>
"#,
                svg_with_props
            )
        }
    }

    /// Generate a Svelte component for this icon.
    ///
    /// # Returns
    ///
    /// Svelte component code as a string.
    pub fn to_svelte(&self) -> String {
        let svg = self.to_svg(24);
        
        // Inject $$restProps for props
        let re_svg = Regex::new(r"<svg (.*?)>").unwrap();
        let svg_with_props = re_svg.replace(&svg, "<svg $1 {...$$restProps}>").to_string();

        format!(
            r#"<script>
  // Props are spread via $$restProps
</script>

{}
"#,
            svg_with_props
        )
    }

    /// Generate a Solid component for this icon.
    ///
    /// # Arguments
    ///
    /// * `name` - Component name (PascalCase recommended)
    ///
    /// # Returns
    ///
    /// Solid component code as a string.
    pub fn to_solid(&self, name: &str) -> String {
        let svg = self.to_svg(24);
        
        // Inject props
        let re_svg = Regex::new(r"<svg (.*?)>").unwrap();
        let svg_with_props = re_svg.replace(&svg, "<svg $1 {...props}>").to_string();

        format!(
            r#"import type {{ JSX }} from 'solid-js';

export function {}(props: JSX.IntrinsicElements['svg']) {{
  return (
    {}
  );
}}

export default {};
"#,
            name, svg_with_props, name
        )
    }

    /// Generate a Qwik component for this icon.
    ///
    /// # Arguments
    ///
    /// * `name` - Component name (PascalCase recommended)
    ///
    /// # Returns
    ///
    /// Qwik component code as a string.
    pub fn to_qwik(&self, name: &str) -> String {
        let svg = self.to_svg(24);
        let jsx = svg_to_jsx(&svg);
        
        // Inject props and key
        let re_svg = Regex::new(r"<svg (.*?)>").unwrap();
        let jsx_with_props = re_svg.replace(&jsx, "<svg $1 {...props} key={key}>").to_string();

        format!(
            r#"import type {{ QwikIntrinsicElements }} from '@builder.io/qwik';

export function {}(props: QwikIntrinsicElements['svg'], key: string) {{
  return (
    {}
  );
}}

export default {};
"#,
            name, jsx_with_props, name
        )
    }

    /// Generate an Astro component for this icon.
    ///
    /// # Returns
    ///
    /// Astro component code as a string.
    pub fn to_astro(&self) -> String {
        let svg = self.to_svg(24);
        
        // Inject props using Astro syntax
        let re_svg = Regex::new(r"<svg (.*?)>").unwrap();
        let svg_with_props = re_svg.replace(&svg, "<svg $1 {...Astro.props}>").to_string();

        format!(
            r#"---
const props = Astro.props;
---

{}
"#,
            svg_with_props
        )
    }
}

/// Convert SVG to JSX format (for React, Qwik).
fn svg_to_jsx(content: &str) -> String {
    let mut jsx = content.to_string();

    // Replace class= with className=
    let re_class = Regex::new(r"class=").unwrap();
    jsx = re_class.replace_all(&jsx, "className=").to_string();

    // Replace kebab-case attributes with camelCase
    let re_attr = Regex::new(r"([a-z]+-[a-z0-9-]+)=").unwrap();
    jsx = re_attr
        .replace_all(&jsx, |caps: &Captures| {
            let attr = &caps[1];
            // Skip data-* and aria-* attributes
            if attr.starts_with("data-") || attr.starts_with("aria-") {
                return format!("{}=", attr);
            }

            let parts: Vec<&str> = attr.split('-').collect();
            let mut camel = parts[0].to_string();
            for part in parts.iter().skip(1) {
                let mut chars = part.chars();
                if let Some(f) = chars.next() {
                    camel.push(f.to_uppercase().next().unwrap());
                    camel.push_str(chars.as_str());
                }
            }
            format!("{}=", camel)
        })
        .to_string();

    // Replace comments <!-- --> with {/* */}
    jsx = jsx.replace("<!--", "{/*").replace("-->", "*/}");

    jsx
}

/// Convert a string to PascalCase.
pub fn to_pascal_case(s: &str) -> String {
    let s = s.replace(['-', '_'], " ");
    s.split_whitespace()
        .map(|s| {
            let mut chars = s.chars();
            match chars.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_icon() -> Icon {
        Icon {
            id: "home".to_string(),
            body: r#"<path d="M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z"/>"#.to_string(),
            width: Some(24),
            height: Some(24),
        }
    }

    #[test]
    fn test_to_svg() {
        let icon = sample_icon();
        let svg = icon.to_svg(24);
        
        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
        assert!(svg.contains(&icon.body));
        assert!(svg.contains("viewBox=\"0 0 24 24\""));
    }

    #[test]
    fn test_to_react() {
        let icon = sample_icon();
        let react = icon.to_react("HomeIcon", false);
        
        assert!(react.contains("function HomeIcon"));
        assert!(react.contains(&icon.body));
        assert!(react.contains("{...props}"));
    }

    #[test]
    fn test_to_react_typescript() {
        let icon = sample_icon();
        let react = icon.to_react("HomeIcon", true);
        
        assert!(react.contains("SVGProps<SVGSVGElement>"));
        assert!(react.contains(&icon.body));
    }

    #[test]
    fn test_to_vue() {
        let icon = sample_icon();
        let vue = icon.to_vue(false);
        
        assert!(vue.contains("<template>"));
        assert!(vue.contains("<script setup>"));
        assert!(vue.contains(&icon.body));
        // The v-bind directive should be present in the SVG tag
        assert!(vue.contains("v-bind="), "Vue output should contain v-bind directive: {}", vue);
    }

    #[test]
    fn test_to_svelte() {
        let icon = sample_icon();
        let svelte = icon.to_svelte();
        
        assert!(svelte.contains("<script>"));
        assert!(svelte.contains(&icon.body));
        assert!(svelte.contains("$$restProps"));
    }

    #[test]
    fn test_to_solid() {
        let icon = sample_icon();
        let solid = icon.to_solid("HomeIcon");
        
        assert!(solid.contains("function HomeIcon"));
        assert!(solid.contains(&icon.body));
        assert!(solid.contains("JSX.IntrinsicElements"));
    }

    #[test]
    fn test_to_qwik() {
        let icon = sample_icon();
        let qwik = icon.to_qwik("HomeIcon");
        
        assert!(qwik.contains("function HomeIcon"));
        assert!(qwik.contains(&icon.body));
        assert!(qwik.contains("QwikIntrinsicElements"));
    }

    #[test]
    fn test_to_astro() {
        let icon = sample_icon();
        let astro = icon.to_astro();
        
        assert!(astro.contains("---"));
        assert!(astro.contains(&icon.body));
        assert!(astro.contains("Astro.props"));
    }

    #[test]
    fn test_to_pascal_case() {
        assert_eq!(to_pascal_case("home-icon"), "HomeIcon");
        assert_eq!(to_pascal_case("arrow-left"), "ArrowLeft");
        assert_eq!(to_pascal_case("my_icon_name"), "MyIconName");
    }

    #[test]
    fn test_svg_body_preserved() {
        let icon = Icon {
            id: "test".to_string(),
            body: r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>"#.to_string(),
            width: None,
            height: None,
        };

        // Test that body is preserved in all outputs
        assert!(icon.to_svg(24).contains(&icon.body));
        assert!(icon.to_react("Test", false).contains(&icon.body));
        assert!(icon.to_vue(false).contains(&icon.body));
        assert!(icon.to_svelte().contains(&icon.body));
        assert!(icon.to_solid("Test").contains(&icon.body));
        assert!(icon.to_qwik("Test").contains(&icon.body));
        assert!(icon.to_astro().contains(&icon.body));
    }
}
