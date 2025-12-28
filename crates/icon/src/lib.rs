pub mod converters;
pub mod dx_format;
pub mod error;
pub mod model;
pub mod readers;

#[cfg(test)]
mod model_props;
#[cfg(test)]
mod dx_format_props;
#[cfg(test)]
mod debug_test;

// Re-export commonly used types
pub use error::{IconError, Result};
pub use model::{Author, Icon, IconRegistry, IconSet, IconSetInfo, License, RegistryEntry, SvglIcon};
pub use readers::{IconSetsReader, SvglReader};

// Re-export DX format conversion functions
pub use dx_format::{
    iconset_to_document, iconset_to_llm, iconset_to_machine,
    document_to_iconset, llm_to_iconset, machine_to_iconset,
    registry_to_document, registry_to_llm, registry_to_machine,
    document_to_registry, llm_to_registry, machine_to_registry,
};

/// Initialize and get access to icon-sets library
pub fn icon_sets() -> IconSetsReader {
    IconSetsReader::new()
}

/// Initialize and get access to svgl library
pub fn svgl() -> SvglReader {
    SvglReader::new()
}
