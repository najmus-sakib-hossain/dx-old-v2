//! Integration tests for dx-serializer LLM format
//!
//! Tests all examples from the dx-serializer specification.

use super::ast::{DxValue, FieldDef};
use super::parser::parse;
use super::serializer::{serialize_object, serialize_statements, serialize_table};
use indexmap::IndexMap;

#[test]
fn test_example_1_simple_config() {
    let input = "config[host=localhost port=8080 debug=true maxConnections=100]";
    let result = parse(input).unwrap();
    assert_eq!(result.len(), 1);

    if let DxValue::Object(outer) = &result[0] {
        if let Some(DxValue::Object(obj)) = outer.get("config") {
            assert_eq!(obj.get("host").unwrap().as_str(), Some("localhost"));
            assert_eq!(obj.get("port").unwrap().as_number(), Some(8080.0));
            assert_eq!(obj.get("debug").unwrap().as_bool(), Some(true));
            assert_eq!(obj.get("maxConnections").unwrap().as_number(), Some(100.0));
        } else {
            panic!("Expected config object");
        }
    }
}

#[test]
fn test_example_2_context_with_quoted_strings() {
    let input =
        r#"context[task="Our favorite hikes together" location=Boulder season=spring_2025]"#;
    let result = parse(input).unwrap();

    if let DxValue::Object(outer) = &result[0] {
        if let Some(DxValue::Object(obj)) = outer.get("context") {
            assert_eq!(obj.get("task").unwrap().as_str(), Some("Our favorite hikes together"));
            assert_eq!(obj.get("location").unwrap().as_str(), Some("Boulder"));
            assert_eq!(obj.get("season").unwrap().as_str(), Some("spring_2025"));
        }
    }
}

#[test]
fn test_example_3_simple_array() {
    let input = "friends=ana luis sam";
    let result = parse(input).unwrap();

    if let DxValue::Object(obj) = &result[0] {
        if let Some(DxValue::Array(arr)) = obj.get("friends") {
            assert_eq!(arr.len(), 3);
            assert_eq!(arr[0].as_str(), Some("ana"));
            assert_eq!(arr[1].as_str(), Some("luis"));
            assert_eq!(arr[2].as_str(), Some("sam"));
        }
    }
}

#[test]
fn test_example_4_tabular_metrics() {
    let input = r#"metrics(date views clicks conversions revenue)[
2025-01-01 5200 180 24 2890.5
2025-01-02 6100 220 31 3450
2025-01-03 4800 165 19 2100.25
2025-01-04 5900 205 28 3200]"#;

    let result = parse(input).unwrap();

    if let DxValue::Table { name, schema, rows } = &result[0] {
        assert_eq!(name, "metrics");
        assert_eq!(schema.len(), 5);
        assert_eq!(schema[0].name, "date");
        assert_eq!(schema[1].name, "views");
        assert_eq!(schema[2].name, "clicks");
        assert_eq!(schema[3].name, "conversions");
        assert_eq!(schema[4].name, "revenue");

        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0][0].as_str(), Some("2025-01-01"));
        assert_eq!(rows[0][1].as_number(), Some(5200.0));
        assert_eq!(rows[0][4].as_number(), Some(2890.5));
    }
}

#[test]
fn test_example_5_hikes_with_quoted_names() {
    let input = r#"hikes(id name distanceKm elevationGain companion wasSunny)[
1 "Blue Lake Trail" 7.5 320 ana true
2 "Ridge Overlook" 9.2 540 luis false
3 "Wildflower Loop" 5.1 180 sam true]"#;

    let result = parse(input).unwrap();

    if let DxValue::Table { name, schema, rows } = &result[0] {
        assert_eq!(name, "hikes");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0][1].as_str(), Some("Blue Lake Trail"));
        assert_eq!(rows[0][2].as_number(), Some(7.5));
        assert_eq!(rows[0][5].as_bool(), Some(true));
        assert_eq!(rows[1][1].as_str(), Some("Ridge Overlook"));
        assert_eq!(rows[1][5].as_bool(), Some(false));
    }
}

#[test]
fn test_example_6_nested_error_objects() {
    let input = r#"logs(timestamp level endpoint statusCode responseTime error(message retryable))[
"2025-01-15T10:23:45Z" info /api/users 200 45
"2025-01-15T10:24:12Z" error /api/orders 500 120 ("Database timeout" true)
"2025-01-15T10:25:03Z" info /api/products 200 32
"2025-01-15T10:26:47Z" warn /api/payment 429 5 ("Rate limit exceeded" true)]"#;

    let result = parse(input).unwrap();

    if let DxValue::Table { name, schema, rows } = &result[0] {
        assert_eq!(name, "logs");
        assert_eq!(schema.len(), 6);

        // Check nested schema
        let error_field = &schema[5];
        assert_eq!(error_field.name, "error");
        assert!(error_field.nested.is_some());
        let nested = error_field.nested.as_ref().unwrap();
        assert_eq!(nested[0].name, "message");
        assert_eq!(nested[1].name, "retryable");

        // Check rows
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0][1].as_str(), Some("info"));
        assert_eq!(rows[0][2].as_str(), Some("/api/users"));
    }
}

#[test]
fn test_example_7_database_config() {
    let input = "database[url=postgres://localhost:5432/mydb pool=10 timeout=30]";
    let result = parse(input).unwrap();

    if let DxValue::Object(outer) = &result[0] {
        if let Some(DxValue::Object(obj)) = outer.get("database") {
            assert_eq!(obj.get("url").unwrap().as_str(), Some("postgres://localhost:5432/mydb"));
            assert_eq!(obj.get("pool").unwrap().as_number(), Some(10.0));
            assert_eq!(obj.get("timeout").unwrap().as_number(), Some(30.0));
        }
    }
}

#[test]
fn test_example_8_user_with_email() {
    let input = r#"user[name="Alice Chen" email=alice@example.com role=admin]"#;
    let result = parse(input).unwrap();

    if let DxValue::Object(outer) = &result[0] {
        if let Some(DxValue::Object(obj)) = outer.get("user") {
            assert_eq!(obj.get("name").unwrap().as_str(), Some("Alice Chen"));
            assert_eq!(obj.get("email").unwrap().as_str(), Some("alice@example.com"));
            assert_eq!(obj.get("role").unwrap().as_str(), Some("admin"));
        }
    }
}

#[test]
fn test_mixed_document() {
    let input = r#"context[task="Our favorite hikes together" location=Boulder season=spring_2025]
friends=ana luis sam
hikes(id name distanceKm elevationGain companion wasSunny)[
1 "Blue Lake Trail" 7.5 320 ana true
2 "Ridge Overlook" 9.2 540 luis false
3 "Wildflower Loop" 5.1 180 sam true]"#;

    let result = parse(input).unwrap();
    assert_eq!(result.len(), 3);

    // First: context object
    if let DxValue::Object(outer) = &result[0] {
        assert!(outer.contains_key("context"));
    }

    // Second: friends array
    if let DxValue::Object(obj) = &result[1] {
        assert!(obj.contains_key("friends"));
    }

    // Third: hikes table
    if let DxValue::Table { name, .. } = &result[2] {
        assert_eq!(name, "hikes");
    }
}

#[test]
fn test_serialize_roundtrip_object() {
    let mut obj = IndexMap::new();
    obj.insert("host".into(), DxValue::String("localhost".into()));
    obj.insert("port".into(), DxValue::Number(8080.0));
    obj.insert("debug".into(), DxValue::Bool(true));

    let serialized = serialize_object("config", &obj);
    let parsed = parse(&serialized).unwrap();

    assert_eq!(parsed.len(), 1);
    if let DxValue::Object(outer) = &parsed[0] {
        if let Some(DxValue::Object(inner)) = outer.get("config") {
            assert_eq!(inner.get("host").unwrap().as_str(), Some("localhost"));
            assert_eq!(inner.get("port").unwrap().as_number(), Some(8080.0));
            assert_eq!(inner.get("debug").unwrap().as_bool(), Some(true));
        }
    }
}

#[test]
fn test_serialize_roundtrip_table() {
    let schema = vec![
        FieldDef::simple("date"),
        FieldDef::simple("views"),
        FieldDef::simple("clicks"),
    ];
    let rows = vec![
        vec![
            DxValue::String("2025-01-01".into()),
            DxValue::Number(5200.0),
            DxValue::Number(180.0),
        ],
        vec![
            DxValue::String("2025-01-02".into()),
            DxValue::Number(6100.0),
            DxValue::Number(220.0),
        ],
    ];

    let serialized = serialize_table("metrics", &schema, &rows);
    let parsed = parse(&serialized).unwrap();

    assert_eq!(parsed.len(), 1);
    if let DxValue::Table {
        name,
        schema: parsed_schema,
        rows: parsed_rows,
    } = &parsed[0]
    {
        assert_eq!(name, "metrics");
        assert_eq!(parsed_schema.len(), 3);
        assert_eq!(parsed_rows.len(), 2);
    }
}

#[test]
fn test_key_equals_value_no_spaces() {
    // Critical test: verify key=value has no spaces
    let mut obj = IndexMap::new();
    obj.insert("key".into(), DxValue::String("value".into()));

    let serialized = serialize_object("test", &obj);

    // Must NOT contain "key = value" or "key= value" or "key =value"
    assert!(serialized.contains("key=value"));
    assert!(!serialized.contains("key = value"));
    assert!(!serialized.contains("key= value"));
    assert!(!serialized.contains("key =value"));
}

#[test]
fn test_space_separator_between_pairs() {
    let mut obj = IndexMap::new();
    obj.insert("a".into(), DxValue::Number(1.0));
    obj.insert("b".into(), DxValue::Number(2.0));
    obj.insert("c".into(), DxValue::Number(3.0));

    let serialized = serialize_object("test", &obj);

    // Must use spaces to separate pairs, not commas
    assert!(serialized.contains("a=1 b=2 c=3"));
    assert!(!serialized.contains(","));
}

#[test]
fn test_quotes_only_when_needed() {
    let mut obj = IndexMap::new();
    obj.insert("simple".into(), DxValue::String("Boulder".into()));
    obj.insert("spaces".into(), DxValue::String("Hello World".into()));

    let serialized = serialize_object("test", &obj);

    // "Boulder" should NOT be quoted
    assert!(serialized.contains("simple=Boulder"));
    assert!(!serialized.contains("simple=\"Boulder\""));

    // "Hello World" MUST be quoted
    assert!(serialized.contains("spaces=\"Hello World\""));
}

#[test]
fn test_no_indentation() {
    let schema = vec![FieldDef::simple("col1"), FieldDef::simple("col2")];
    let rows = vec![
        vec![DxValue::Number(1.0), DxValue::Number(2.0)],
        vec![DxValue::Number(3.0), DxValue::Number(4.0)],
    ];

    let serialized = serialize_table("table", &schema, &rows);

    // Check no leading whitespace on any line
    for line in serialized.lines() {
        let trimmed = line.trim_start();
        // Lines should not start with spaces (except empty lines)
        if !line.is_empty() {
            assert_eq!(line, trimmed, "Line should not have leading whitespace: {:?}", line);
        }
    }
}
