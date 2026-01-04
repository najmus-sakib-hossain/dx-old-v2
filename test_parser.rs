use pulldown_cmark::{Parser, Options, Event, Tag, TagEnd};

fn main() {
    let input = r#"```markdown
[![Build](https://example.com)](https://ci.example.com)
```"#;
    let options = Options::ENABLE_TABLES;
    let parser = Parser::new_ext(input, options);
    for event in parser {
        println!("{:?}", event);
    }
}
