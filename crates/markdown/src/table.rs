//! Table conversion for the DX Markdown Context Compiler.
//!
//! This module converts Markdown tables to TSV (Tab-Separated Values) format
//! for significant token savings (40-60% per table).

use crate::types::TableInfo;

/// Marker for data blocks in output.
pub const DX_DATA_START: &str = "<DX_DATA>";
pub const DX_DATA_END: &str = "</DX_DATA>";

/// Convert a table to TSV format.
///
/// # Arguments
/// * `table` - The table information from analysis
///
/// # Returns
/// TSV-formatted string with DX_DATA markers.
pub fn table_to_tsv(table: &TableInfo) -> String {
    let mut output = String::new();
    
    // Add start marker
    output.push_str(DX_DATA_START);
    output.push('\n');
    
    // Add header row
    output.push_str(&table.headers.join("\t"));
    output.push('\n');
    
    // Add data rows
    for row in &table.rows {
        output.push_str(&row.join("\t"));
        output.push('\n');
    }
    
    // Add end marker
    output.push_str(DX_DATA_END);
    
    output
}

/// Convert a table to TSV format without markers.
///
/// Useful when you want raw TSV without the DX_DATA wrapper.
pub fn table_to_tsv_raw(table: &TableInfo) -> String {
    let mut output = String::new();
    
    // Add header row
    output.push_str(&table.headers.join("\t"));
    output.push('\n');
    
    // Add data rows
    for row in &table.rows {
        output.push_str(&row.join("\t"));
        output.push('\n');
    }
    
    output
}

/// Convert a table to CSV format.
///
/// # Arguments
/// * `table` - The table information from analysis
///
/// # Returns
/// CSV-formatted string.
pub fn table_to_csv(table: &TableInfo) -> String {
    let mut output = String::new();
    
    // Add header row
    output.push_str(&escape_csv_row(&table.headers));
    output.push('\n');
    
    // Add data rows
    for row in &table.rows {
        output.push_str(&escape_csv_row(row));
        output.push('\n');
    }
    
    output
}

/// Escape a CSV row, quoting fields that contain commas or quotes.
fn escape_csv_row(row: &[String]) -> String {
    row.iter()
        .map(|cell| escape_csv_field(cell))
        .collect::<Vec<_>>()
        .join(",")
}

/// Escape a single CSV field.
fn escape_csv_field(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

/// Check if a table should be kept inline (fewer than 3 rows).
pub fn should_keep_inline(table: &TableInfo) -> bool {
    table.rows.len() < 2
}

/// Convert a small table to inline format.
///
/// For tables with fewer than 3 rows, keep them inline for readability.
pub fn table_to_inline(table: &TableInfo) -> String {
    let mut parts = Vec::new();
    
    // Format: Header1: Value1, Header2: Value2
    for row in &table.rows {
        let pairs: Vec<String> = table
            .headers
            .iter()
            .zip(row.iter())
            .map(|(h, v)| format!("{}: {}", h, v))
            .collect();
        parts.push(pairs.join(", "));
    }
    
    parts.join("; ")
}

/// Parse a Markdown table string into TableInfo.
///
/// # Arguments
/// * `markdown` - The Markdown table string
///
/// # Returns
/// Parsed TableInfo or None if parsing fails.
pub fn parse_markdown_table(markdown: &str) -> Option<TableInfo> {
    let lines: Vec<&str> = markdown.lines().filter(|l| !l.trim().is_empty()).collect();
    
    if lines.len() < 2 {
        return None;
    }
    
    // Parse header row
    let headers = parse_table_row(lines[0])?;
    
    // Skip alignment row (line 1)
    // Parse data rows (lines 2+)
    let mut rows = Vec::new();
    for line in lines.iter().skip(2) {
        if let Some(row) = parse_table_row(line) {
            rows.push(row);
        }
    }
    
    Some(TableInfo {
        headers,
        rows,
        start_line: 0,
        end_line: 0,
        original: markdown.to_string(),
    })
}

/// Parse a single table row.
fn parse_table_row(line: &str) -> Option<Vec<String>> {
    let trimmed = line.trim();
    
    // Skip alignment rows
    if trimmed.chars().all(|c| c == '|' || c == '-' || c == ':' || c.is_whitespace()) {
        return None;
    }
    
    // Remove leading/trailing pipes and split
    let content = trimmed.trim_matches('|');
    let cells: Vec<String> = content
        .split('|')
        .map(|s| s.trim().to_string())
        .collect();
    
    if cells.is_empty() {
        None
    } else {
        Some(cells)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_table() -> TableInfo {
        TableInfo {
            headers: vec!["Name".to_string(), "Age".to_string(), "City".to_string()],
            rows: vec![
                vec!["Alice".to_string(), "30".to_string(), "NYC".to_string()],
                vec!["Bob".to_string(), "25".to_string(), "LA".to_string()],
            ],
            start_line: 1,
            end_line: 5,
            original: String::new(),
        }
    }

    #[test]
    fn test_table_to_tsv() {
        let table = sample_table();
        let tsv = table_to_tsv(&table);
        
        assert!(tsv.starts_with(DX_DATA_START));
        assert!(tsv.ends_with(DX_DATA_END));
        assert!(tsv.contains("Name\tAge\tCity"));
        assert!(tsv.contains("Alice\t30\tNYC"));
        assert!(tsv.contains("Bob\t25\tLA"));
    }

    #[test]
    fn test_table_to_tsv_raw() {
        let table = sample_table();
        let tsv = table_to_tsv_raw(&table);
        
        assert!(!tsv.contains(DX_DATA_START));
        assert!(tsv.contains("Name\tAge\tCity"));
    }

    #[test]
    fn test_table_to_csv() {
        let table = sample_table();
        let csv = table_to_csv(&table);
        
        assert!(csv.contains("Name,Age,City"));
        assert!(csv.contains("Alice,30,NYC"));
    }

    #[test]
    fn test_csv_escaping() {
        let table = TableInfo {
            headers: vec!["Name".to_string(), "Description".to_string()],
            rows: vec![
                vec!["Test".to_string(), "Has, comma".to_string()],
                vec!["Quote".to_string(), "Has \"quotes\"".to_string()],
            ],
            ..Default::default()
        };
        
        let csv = table_to_csv(&table);
        assert!(csv.contains("\"Has, comma\""));
        assert!(csv.contains("\"Has \"\"quotes\"\"\""));
    }

    #[test]
    fn test_should_keep_inline() {
        let small_table = TableInfo {
            headers: vec!["A".to_string()],
            rows: vec![vec!["1".to_string()]],
            ..Default::default()
        };
        assert!(should_keep_inline(&small_table));
        
        let large_table = sample_table();
        assert!(!should_keep_inline(&large_table));
    }

    #[test]
    fn test_table_to_inline() {
        let table = TableInfo {
            headers: vec!["Name".to_string(), "Value".to_string()],
            rows: vec![vec!["foo".to_string(), "bar".to_string()]],
            ..Default::default()
        };
        
        let inline = table_to_inline(&table);
        assert_eq!(inline, "Name: foo, Value: bar");
    }

    #[test]
    fn test_parse_markdown_table() {
        let markdown = r#"
| Name | Age |
|------|-----|
| Alice | 30 |
| Bob | 25 |
"#;
        
        let table = parse_markdown_table(markdown).unwrap();
        assert_eq!(table.headers, vec!["Name", "Age"]);
        assert_eq!(table.rows.len(), 2);
        assert_eq!(table.rows[0], vec!["Alice", "30"]);
    }

    #[test]
    fn test_parse_empty_table() {
        let result = parse_markdown_table("");
        assert!(result.is_none());
    }
}


#[cfg(test)]
mod prop_tests {
    use super::*;
    use proptest::prelude::*;

    /// Strategy for generating valid table cell content (non-empty, no tabs or newlines).
    fn cell_strategy() -> impl Strategy<Value = String> {
        "[a-zA-Z0-9]{1,20}".prop_map(|s| s.trim().to_string())
            .prop_filter("cell must not be empty", |s| !s.is_empty())
    }

    /// Strategy for generating a table row.
    fn row_strategy(num_cols: usize) -> impl Strategy<Value = Vec<String>> {
        prop::collection::vec(cell_strategy(), num_cols)
    }

    /// Strategy for generating a complete table.
    fn table_strategy() -> impl Strategy<Value = TableInfo> {
        (2usize..=5, 1usize..=10).prop_flat_map(|(num_cols, num_rows)| {
            (
                row_strategy(num_cols),
                prop::collection::vec(row_strategy(num_cols), num_rows),
            )
                .prop_map(|(headers, rows)| TableInfo {
                    headers,
                    rows,
                    start_line: 0,
                    end_line: 0,
                    original: String::new(),
                })
        })
    }

    proptest! {
        /// Property: Table integrity - TSV output contains same number of rows and columns.
        /// Validates: Requirements 2.4 (preserve header row as first line)
        #[test]
        fn prop_table_integrity(table in table_strategy()) {
            let tsv = table_to_tsv(&table);
            
            // Remove markers and parse
            let content = tsv
                .strip_prefix(DX_DATA_START)
                .unwrap()
                .strip_suffix(DX_DATA_END)
                .unwrap()
                .trim();
            
            let lines: Vec<&str> = content.lines().collect();
            
            // Should have header + data rows
            prop_assert_eq!(lines.len(), table.rows.len() + 1);
            
            // Each line should have correct number of columns
            for line in &lines {
                let cols: Vec<&str> = line.split('\t').collect();
                prop_assert_eq!(cols.len(), table.headers.len());
            }
        }

        /// Property: Header preservation - headers appear in first line of TSV.
        /// Validates: Requirements 2.4
        #[test]
        fn prop_header_preservation(table in table_strategy()) {
            let tsv = table_to_tsv(&table);
            
            // Extract first data line (after marker)
            let content = tsv.strip_prefix(DX_DATA_START).unwrap().trim();
            let first_line = content.lines().next().unwrap();
            let headers: Vec<&str> = first_line.split('\t').collect();
            
            // Headers should match
            prop_assert_eq!(headers.len(), table.headers.len());
            for (i, header) in headers.iter().enumerate() {
                prop_assert_eq!(*header, table.headers[i].as_str());
            }
        }

        /// Property: Data preservation - all cell values are preserved in TSV.
        /// Validates: Requirements 2.1
        #[test]
        fn prop_data_preservation(table in table_strategy()) {
            let tsv = table_to_tsv(&table);
            
            // All cell values should appear in output
            for row in &table.rows {
                for cell in row {
                    prop_assert!(tsv.contains(cell.as_str()));
                }
            }
        }

        /// Property: No alignment row - TSV should not contain alignment markers.
        /// Validates: Requirements 2.2
        #[test]
        fn prop_no_alignment_row(table in table_strategy()) {
            let tsv = table_to_tsv(&table);
            
            // Should not contain alignment patterns
            prop_assert!(!tsv.contains("|---"));
            prop_assert!(!tsv.contains(":---"));
            prop_assert!(!tsv.contains("---:"));
        }
    }
}
