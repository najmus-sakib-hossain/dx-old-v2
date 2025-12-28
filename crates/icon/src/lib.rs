pub mod components;
pub mod converters;
pub mod dx_format;
pub mod error;
pub mod generated;
pub mod model;
pub mod reader;
pub mod readers;
pub mod svgl_reader;

#[cfg(test)]
mod model_props;
#[cfg(test)]
mod dx_format_props;
#[cfg(test)]
mod reader_props;
#[cfg(test)]
mod components_props;

// Re-export commonly used types
pub use error::{IconError, Result};
pub use model::{Author, Icon, IconRegistry, IconSet, IconSetInfo, License, RegistryEntry, SvglIcon};
pub use reader::IconReader;
pub use svgl_reader::SvglReader as SvglIconReader;
pub use readers::{IconSetsReader, SvglReader};

// Re-export DX format conversion functions
pub use dx_format::{
    iconset_to_document, iconset_to_llm, iconset_to_machine,
    document_to_iconset, llm_to_iconset, machine_to_iconset,
    registry_to_document, registry_to_llm, registry_to_machine,
    document_to_registry, llm_to_registry, machine_to_registry,
};

/// Initialize and get access to icon-sets library (new API)
pub fn icons() -> IconReader {
    IconReader::new()
}

/// Initialize and get access to SVGL brand icons (new API)
pub fn svgl_icons() -> svgl_reader::SvglReader {
    svgl_reader::SvglReader::new()
}

/// Initialize and get access to icon-sets library (legacy API)
pub fn icon_sets() -> IconSetsReader {
    IconSetsReader::new()
}

/// Initialize and get access to svgl library (legacy API)
pub fn svgl() -> SvglReader {
    SvglReader::new()
}
