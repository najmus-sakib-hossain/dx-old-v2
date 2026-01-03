//! Integration tests for dx-serializer LLM format V2

use super::*;
use indexmap::IndexMap;

#[test]
fn test_example1_mixed_structure() {
    // Example 1: Mixed Structure
    let input = r#"context[task="Our favorite hikes together",location=Boulder,season=spring 2025]
friends:3=ana,luis,sam
hikes(id,name,distance km,elevation gain,companion,was sunny)[
1,"Blue Lake Trail",7.5,320,ana,true
2,"Ridge Overlook",9.2,540,luis,false
3,"Wildflower Loop",5.1,180,sam,true]"#;

    let result = parse_v2(input).unwrap();
    assert_eq!(result.len(), 3);

    // Verify context
    if let DxV2Value::Object(outer) = &result[0] {
        if let Some(DxV2Value::Object(ctx)) = outer.get("context") {
            assert_eq!(ctx.get("task").unwrap().as_str(), Some("Our favorite hikes together"));
            assert_eq!(ctx.get("location").unwrap().as_str(), Some("Boulder"));
        }
    }

    // Verify friends array
    if let DxV2Value::Object(obj) = &result[1] {
        if let Some(DxV2Value::Array(friends)) = obj.get("friends") {
            assert_eq!(friends.len(), 3);
            assert_eq!(friends[0].as_str(), Some("ana"));
        }
    }

    // Verify hikes table
    if let DxV2Value::Table { name, schema, rows } = &result[2] {
        assert_eq!(name, "hikes");
        assert_eq!(schema.len(), 6);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0][1].as_str(), Some("Blue Lake Trail"));
    }
}

#[test]
fn test_example2_nested_objects() {
    // Example 2: Nested Objects
    let input = r#"logs(timestamp,level,endpoint,status code,response time,error(message,retryable))[
"2025-01-15T10:23:45Z",info,/api/users,200,45
"2025-01-15T10:24:12Z",error,/api/orders,500,120,("Database timeout",true)
"2025-01-15T10:25:03Z",info,/api/products,200,32
"2025-01-15T10:26:47Z",warn,/api/payment,429,5,("Rate limit exceeded",true)]"#;

    let result = parse_v2(input).unwrap();
    assert_eq!(result.len(), 1);

    if let DxV2Value::Table { name, schema, rows } = &result[0] {
        assert_eq!(name, "logs");
        assert_eq!(schema.len(), 6);
        assert!(schema[5].nested.is_some());
        assert_eq!(rows.len(), 4);
    }
}

#[test]
fn test_example3_deep_nesting() {
    // Example 3: Deep Nesting with Embedded Arrays
    // Note: Embedded arrays use comma-separated tuples within brackets
    let input = r#"orders(order id,customer(name,email),items(sku,quantity,price)[],total,status)[
(ORD-001,("Alice Chen",alice@example.com),[(WIDGET-A,2,29.99)(GADGET-B,1,49.99)],109.97,shipped)
(ORD-002,("Bob Smith",bob@example.com),[(THING-C,3,15)],45,delivered)]"#;

    let result = parse_v2(input).unwrap();
    assert_eq!(result.len(), 1);

    if let DxV2Value::Table { name, schema, rows } = &result[0] {
        assert_eq!(name, "orders");
        assert_eq!(schema.len(), 5);
        
        // Check customer nested schema
        assert!(schema[1].nested.is_some());
        
        // Check items array schema
        assert!(schema[2].nested.is_some());
        assert!(schema[2].is_array);
        
        assert_eq!(rows.len(), 2);
    }
}

#[test]
fn test_example4_simple_config() {
    // Example 4: Simple Config
    // Note: URLs with colons need quoting, keys with spaces use underscores or quotes
    let input = r#"config[host=localhost,port=8080,debug=true,maxConnections=100]
database[url="postgres://localhost:5432/mydb",pool=10,timeout=30]"#;

    let result = parse_v2(input).unwrap();
    assert_eq!(result.len(), 2);

    // Verify config
    if let DxV2Value::Object(outer) = &result[0] {
        if let Some(DxV2Value::Object(cfg)) = outer.get("config") {
            assert_eq!(cfg.get("host").unwrap().as_str(), Some("localhost"));
            assert_eq!(cfg.get("port").unwrap().as_number(), Some(8080.0));
            assert_eq!(cfg.get("debug").unwrap().as_bool(), Some(true));
        }
    }

    // Verify database
    if let DxV2Value::Object(outer) = &result[1] {
        if let Some(DxV2Value::Object(db)) = outer.get("database") {
            assert_eq!(db.get("pool").unwrap().as_number(), Some(10.0));
            assert_eq!(db.get("timeout").unwrap().as_number(), Some(30.0));
        }
    }
}

#[test]
fn test_serialization_roundtrip() {
    let mut obj = IndexMap::new();
    obj.insert("name".to_string(), DxV2Value::String("sumon".to_string()));
    obj.insert("title".to_string(), DxV2Value::String("The smartest man on earth".to_string()));
    obj.insert("year".to_string(), DxV2Value::Number(20.0));

    let serialized = serialize_object_v2("person", &obj);
    let parsed = parse_v2(&serialized).unwrap();
    
    if let DxV2Value::Object(outer) = &parsed[0] {
        if let Some(DxV2Value::Object(inner)) = outer.get("person") {
            assert_eq!(inner.get("name").unwrap().as_str(), Some("sumon"));
            assert_eq!(inner.get("title").unwrap().as_str(), Some("The smartest man on earth"));
            assert_eq!(inner.get("year").unwrap().as_number(), Some(20.0));
        }
    }
}

#[test]
fn test_length_prefix_format() {
    // Test the new length prefix format: friends:3=sumon,saif,arko
    let items = vec![
        DxV2Value::String("sumon".to_string()),
        DxV2Value::String("saif".to_string()),
        DxV2Value::String("arko".to_string()),
    ];

    let serialized = SerializerV2::serialize_array_with_length("friends", &items);
    assert_eq!(serialized, "friends:3=sumon,saif,arko");

    // Parse it back
    let parsed = parse_v2(&serialized).unwrap();
    if let DxV2Value::Object(obj) = &parsed[0] {
        if let Some(DxV2Value::Array(arr)) = obj.get("friends") {
            assert_eq!(arr.len(), 3);
            assert_eq!(arr[0].as_str(), Some("sumon"));
            assert_eq!(arr[1].as_str(), Some("saif"));
            assert_eq!(arr[2].as_str(), Some("arko"));
        }
    }
}

#[test]
fn test_no_camel_case_needed() {
    // Test that plain text identifiers work (spaces in field names via schema)
    // In V2, keys in objects use identifiers, but schema field names can have spaces
    let input = r#"metrics(max connections,timeout seconds)[
100,30
200,60]"#;
    let result = parse_v2(input).unwrap();
    
    if let DxV2Value::Table { schema, rows, .. } = &result[0] {
        assert_eq!(schema[0].name, "max connections");
        assert_eq!(schema[1].name, "timeout seconds");
        assert_eq!(rows[0][0].as_number(), Some(100.0));
        assert_eq!(rows[0][1].as_number(), Some(30.0));
    }
}

#[test]
fn test_comma_separator_vs_space() {
    // Verify commas are used as separators, not spaces
    let mut obj = IndexMap::new();
    obj.insert("a".to_string(), DxV2Value::Number(1.0));
    obj.insert("b".to_string(), DxV2Value::Number(2.0));
    obj.insert("c".to_string(), DxV2Value::Number(3.0));

    let serialized = serialize_object_v2("test", &obj);
    
    // Should use commas, not spaces
    assert!(serialized.contains(","));
    assert_eq!(serialized, "test[a=1,b=2,c=3]");
}
