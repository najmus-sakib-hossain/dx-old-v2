//! Core AST types for DX Markdown documents.
//!
//! This module defines the internal representation (AST) that serves as the hub
//! for all format conversions.

use std::collections::HashMap;

/// The internal document representation (AST hub).
///
/// All DXM formats (LLM, Human, Machine) convert through this common representation.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DxmDocument {
    /// Document metadata (Brain Header)
    pub meta: DxmMeta,
    /// Reference definitions (key -> value)
    pub refs: HashMap<String, String>,
    /// Document content nodes
    pub nodes: Vec<DxmNode>,
}

/// Document metadata for AI query planning.
///
/// The "Brain Header" provides topology information that allows LLMs to plan
/// their reading strategy before loading full content.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DxmMeta {
    /// DXM format version (e.g., "1.0")
    pub version: String,
    /// Total token count (LLM format)
    pub token_count: usize,
    /// Section hierarchy with byte offsets
    pub sections: Vec<SectionInfo>,
    /// Priority distribution
    pub priorities: PriorityDistribution,
}

/// Information about a document section for navigation.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SectionInfo {
    /// Section title
    pub title: String,
    /// Header level (1-6)
    pub level: u8,
    /// Byte offset in the document
    pub offset: usize,
    /// Token count for this section
    pub token_count: usize,
}


/// Distribution of priority markers in the document.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PriorityDistribution {
    /// Count of critical priority sections (!!!)
    pub critical: usize,
    /// Count of important priority sections (!!)
    pub important: usize,
    /// Count of low priority sections (!)
    pub low: usize,
}

/// A single node in the document tree.
#[derive(Debug, Clone, PartialEq)]
pub enum DxmNode {
    /// Header with level 1-6
    Header(HeaderNode),
    /// Paragraph with inline content
    Paragraph(Vec<InlineNode>),
    /// Code block with language
    CodeBlock(CodeBlockNode),
    /// Table with schema
    Table(TableNode),
    /// List (ordered or unordered)
    List(ListNode),
    /// Semantic block (warning, FAQ, quote, etc.)
    SemanticBlock(SemanticBlockNode),
    /// Horizontal rule
    HorizontalRule,
}

/// Header node with level and priority.
#[derive(Debug, Clone, PartialEq)]
pub struct HeaderNode {
    /// Header level (1-6)
    pub level: u8,
    /// Header content (inline nodes)
    pub content: Vec<InlineNode>,
    /// Optional priority marker
    pub priority: Option<Priority>,
}

impl Default for HeaderNode {
    fn default() -> Self {
        Self {
            level: 1,
            content: Vec::new(),
            priority: None,
        }
    }
}

/// Inline content types.
#[derive(Debug, Clone, PartialEq)]
pub enum InlineNode {
    /// Plain text
    Text(String),
    /// Bold text (!)
    Bold(Vec<InlineNode>),
    /// Italic text (/)
    Italic(Vec<InlineNode>),
    /// Strikethrough (~)
    Strikethrough(Vec<InlineNode>),
    /// Inline code (@)
    Code(String),
    /// Reference usage (^key)
    Reference(String),
    /// Link with optional title
    Link {
        text: Vec<InlineNode>,
        url: String,
        title: Option<String>,
    },
    /// Image
    Image {
        alt: String,
        url: String,
        title: Option<String>,
    },
}


/// Code block with language annotation.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CodeBlockNode {
    /// Programming language (e.g., "rust", "python")
    pub language: Option<String>,
    /// Code content
    pub content: String,
    /// Optional priority marker
    pub priority: Option<Priority>,
}

/// Table with typed schema.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableNode {
    /// Column definitions
    pub schema: Vec<ColumnDef>,
    /// Table rows (each row is a vector of cell values)
    pub rows: Vec<Vec<CellValue>>,
}

/// Column definition for tables.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ColumnDef {
    /// Column name
    pub name: String,
    /// Optional type hint for the column
    pub type_hint: Option<TypeHint>,
}

/// Type hints for table columns.
#[derive(Debug, Clone, PartialEq)]
pub enum TypeHint {
    /// String/text type
    String,
    /// Integer type
    Integer,
    /// Float type
    Float,
    /// Boolean type
    Boolean,
    /// Date type
    Date,
}

/// Cell value in a table.
#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    /// Text value
    Text(String),
    /// Integer value
    Integer(i64),
    /// Float value
    Float(f64),
    /// Boolean value
    Boolean(bool),
    /// Null/empty value
    Null,
}

impl Default for CellValue {
    fn default() -> Self {
        Self::Null
    }
}

/// List node (ordered or unordered).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ListNode {
    /// Whether the list is ordered (numbered)
    pub ordered: bool,
    /// List items
    pub items: Vec<ListItem>,
}

/// A single list item.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ListItem {
    /// Item content (inline nodes)
    pub content: Vec<InlineNode>,
    /// Nested list (for hierarchical lists)
    pub nested: Option<Box<ListNode>>,
}


/// Semantic block node with typed content.
#[derive(Debug, Clone, PartialEq)]
pub struct SemanticBlockNode {
    /// Type of semantic block
    pub block_type: SemanticBlockType,
    /// Block content (inline nodes)
    pub content: Vec<InlineNode>,
    /// Optional priority marker
    pub priority: Option<Priority>,
}

impl Default for SemanticBlockNode {
    fn default() -> Self {
        Self {
            block_type: SemanticBlockType::Info,
            content: Vec::new(),
            priority: None,
        }
    }
}

/// Semantic block types.
///
/// These provide semantic meaning to content blocks, allowing AI systems
/// to understand the purpose of each section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticBlockType {
    /// Warning block (#!)
    Warning,
    /// FAQ block (#?)
    FAQ,
    /// Quote block (#>)
    Quote,
    /// Info block (#i)
    Info,
    /// Example block (#x)
    Example,
}

impl Default for SemanticBlockType {
    fn default() -> Self {
        Self::Info
    }
}

/// Priority levels for content filtering.
///
/// Priority markers allow AI systems to filter content based on importance,
/// loading high-priority content first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    /// Low priority (!)
    Low,
    /// Important priority (!!)
    Important,
    /// Critical priority (!!!)
    Critical,
}

impl Priority {
    /// Parse priority from marker string.
    pub fn from_marker(marker: &str) -> Option<Self> {
        match marker {
            "!!!" => Some(Self::Critical),
            "!!" => Some(Self::Important),
            "!" => Some(Self::Low),
            _ => None,
        }
    }

    /// Convert priority to marker string.
    pub fn to_marker(self) -> &'static str {
        match self {
            Self::Critical => "!!!",
            Self::Important => "!!",
            Self::Low => "!",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_priority_from_marker() {
        assert_eq!(Priority::from_marker("!!!"), Some(Priority::Critical));
        assert_eq!(Priority::from_marker("!!"), Some(Priority::Important));
        assert_eq!(Priority::from_marker("!"), Some(Priority::Low));
        assert_eq!(Priority::from_marker(""), None);
        assert_eq!(Priority::from_marker("!!!!"), None);
    }

    #[test]
    fn test_priority_to_marker() {
        assert_eq!(Priority::Critical.to_marker(), "!!!");
        assert_eq!(Priority::Important.to_marker(), "!!");
        assert_eq!(Priority::Low.to_marker(), "!");
    }

    #[test]
    fn test_default_document() {
        let doc = DxmDocument::default();
        assert!(doc.nodes.is_empty());
        assert!(doc.refs.is_empty());
        assert_eq!(doc.meta.version, "");
    }

    #[test]
    fn test_header_node_default() {
        let header = HeaderNode::default();
        assert_eq!(header.level, 1);
        assert!(header.content.is_empty());
        assert!(header.priority.is_none());
    }
}
