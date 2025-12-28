use crate::converters::utils::{
    svg_to_astro, svg_to_jsx, svg_to_qwik, svg_to_react_native, svg_to_solid, to_pascal_case,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize, Serialize)]
pub struct Author {
    pub name: String,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct License {
    pub title: String,
    pub spdx: String,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct IconSetInfo {
    pub name: String,
    pub total: u32,
    pub version: Option<String>,
    pub author: Option<Author>,
    pub license: Option<License>,
    pub height: Option<u32>,
    pub category: Option<String>,
    pub palette: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct IconData {
    pub body: String,
    #[serde(default)]
    pub width: Option<f32>,
    #[serde(default)]
    pub height: Option<f32>,
}

impl IconData {
    #[allow(dead_code)]
    pub fn to_svg(&self, default_width: u32, default_height: u32) -> String {
        let w = self.width.unwrap_or(default_width as f32);
        let h = self.height.unwrap_or(default_height as f32);
        format!(
            "<svg viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\" fill=\"currentColor\">{}</svg>",
            w, h, w, h, self.body
        )
    }

    #[allow(dead_code)]
    pub fn to_react_component(
        &self,
        name: &str,
        default_width: u32,
        default_height: u32,
        typescript: bool,
    ) -> String {
        let name = to_pascal_case(name);
        let svg = self.to_svg(default_width, default_height);
        let jsx = svg_to_jsx(&svg);

        if typescript {
            format!(
                "import * as React from 'react';\n\n\
                const {} = (props: React.SVGProps<SVGSVGElement>) => (\n\
                {}\n\
                );\n\n\
                export default {};",
                name, jsx, name
            )
        } else {
            format!(
                "import * as React from 'react';\n\n\
                const {} = (props) => (\n\
                {}\n\
                );\n\n\
                export default {};",
                name, jsx, name
            )
        }
    }

    #[allow(dead_code)]
    pub fn to_vue_component(
        &self,
        default_width: u32,
        default_height: u32,
        typescript: bool,
    ) -> String {
        let svg = self.to_svg(default_width, default_height);
        let script_lang = if typescript { " lang=\"ts\"" } else { "" };

        format!(
            "<script setup{}>\n</script>\n\n\
            <template>\n\
            {}\n\
            </template>",
            script_lang, svg
        )
    }

    #[allow(dead_code)]
    pub fn to_svelte_component(
        &self,
        default_width: u32,
        default_height: u32,
        typescript: bool,
    ) -> String {
        let svg = self.to_svg(default_width, default_height);
        let script_lang = if typescript { " lang=\"ts\"" } else { "" };

        format!(
            "<script{}>\n</script>\n\n\
            {}",
            script_lang, svg
        )
    }

    #[allow(dead_code)]
    pub fn to_react_native_component(
        &self,
        name: &str,
        default_width: u32,
        default_height: u32,
        _typescript: bool,
    ) -> String {
        let name = to_pascal_case(name);
        let svg = self.to_svg(default_width, default_height);
        svg_to_react_native(&svg, &name, false)
    }

    #[allow(dead_code)]
    pub fn to_qwik_component(
        &self,
        name: &str,
        default_width: u32,
        default_height: u32,
        _typescript: bool,
    ) -> String {
        let name = to_pascal_case(name);
        let svg = self.to_svg(default_width, default_height);
        svg_to_qwik(&svg, &name, false)
    }

    #[allow(dead_code)]
    pub fn to_solid_component(
        &self,
        name: &str,
        default_width: u32,
        default_height: u32,
        _typescript: bool,
    ) -> String {
        let name = to_pascal_case(name);
        let svg = self.to_svg(default_width, default_height);
        svg_to_solid(&svg, &name, false)
    }

    #[allow(dead_code)]
    pub fn to_astro_component(&self, default_width: u32, default_height: u32) -> String {
        let svg = self.to_svg(default_width, default_height);
        svg_to_astro(&svg)
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct IconSetJson {
    pub prefix: String,
    pub info: IconSetInfo,
    #[serde(rename = "lastModified")]
    pub last_modified: Option<u64>,
    pub icons: HashMap<String, IconData>,
}

impl IconSetJson {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let iconset: IconSetJson = serde_json::from_str(&content)?;
        Ok(iconset)
    }

    // Note: to_flatbuffer() removed - DX Serializer conversion will be in dx_format.rs (Task 4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_icon_json() {
        // Test with sample JSON structure
        let json = r#"{
            "prefix": "test",
            "info": {
                "name": "Test Icons",
                "total": 1,
                "version": "1.0.0"
            },
            "icons": {
                "test-icon": {
                    "body": "<path d='M10 10'/>"
                }
            }
        }"#;

        let iconset: IconSetJson = serde_json::from_str(json).unwrap();
        assert_eq!(iconset.prefix, "test");
        assert_eq!(iconset.info.name, "Test Icons");
        assert_eq!(iconset.icons.len(), 1);
    }
}
