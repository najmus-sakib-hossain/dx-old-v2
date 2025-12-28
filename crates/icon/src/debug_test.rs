#[cfg(test)]
mod debug_tests {
    use crate::dx_format::{iconset_to_llm, llm_to_iconset};
    use crate::model::{Icon, IconSet, IconSetInfo};

    #[test]
    fn debug_llm_roundtrip() {
        let iconset = IconSet {
            prefix: "aa".to_string(),
            info: IconSetInfo {
                name: "a".to_string(),
                total: 2,
                version: None,
                author: None,
                license: None,
                height: 8,
                category: None,
                palette: false,
            },
            icons: vec![
                Icon {
                    id: "a-0".to_string(),
                    body: "<circle cx=\"6\" cy=\"6\" r=\"2\"/><circle cx=\"18\" cy=\"6\" r=\"2\"/>".to_string(),
                    width: None,
                    height: None,
                },
                Icon {
                    id: "a-1".to_string(),
                    body: "<circle cx=\"6\" cy=\"6\" r=\"2\"/><circle cx=\"18\" cy=\"6\" r=\"2\"/>".to_string(),
                    width: None,
                    height: None,
                },
            ],
        };

        let llm = iconset_to_llm(&iconset);
        println!("LLM output:\n{}", llm);
        
        let parsed = llm_to_iconset(&llm).expect("Should parse");
        println!("Parsed icons: {:?}", parsed.icons);
        
        assert_eq!(iconset.icons[0].body, parsed.icons[0].body);
    }
}
