#![no_main]

use libfuzzer_sys::fuzz_target;
use serializer::machine_to_document;

fuzz_target!(|data: &[u8]| {
    // Fuzz the machine_to_document() conversion function
    // Convert bytes to string and attempt to parse as Machine format
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = machine_to_document(s);
    }
});
