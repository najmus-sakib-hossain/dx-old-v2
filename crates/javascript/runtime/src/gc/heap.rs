//! GC Heap - Memory management for JavaScript objects
//!
//! This module implements a generational garbage collector with:
//! - Young generation (nursery) for short-lived objects
//! - Old generation for long-lived objects
//! - Write barriers for tracking old-to-young pointers

use std::alloc::{alloc, dealloc, Layout};
use std::collections::HashSet;
use std::ptr::NonNull;

use super::gc_ref::{GcRef, GcObject, GcString};
use super::header::{GcHeader, GcColor, ObjectType};

/// Configuration for the garbage collector
#[derive(Clone, Debug)]
pub struct GcConfig {
    /// Size of the young generation in bytes
    pub young_size: usize,
    /// Size of the old generation in bytes
    pub old_size: usize,
    /// Threshold for triggering minor GC (percentage of young gen used)
    pub minor_gc_threshold: f64,
    /// Threshold for triggering major GC (percentage of old gen used)
    pub major_gc_threshold: f64,
    /// Number of collections before promoting to old generation
    pub promotion_threshold: u8,
}

impl Default for GcConfig {
    fn default() -> Self {
        Self {
            young_size: 16 * 1024 * 1024,      // 16 MB
            old_size: 256 * 1024 * 1024,       // 256 MB
            minor_gc_threshold: 0.8,           // 80%
            major_gc_threshold: 0.9,           // 90%
            promotion_threshold: 2,            // Promote after 2 collections
        }
    }
}

/// Arena for allocating objects
struct Arena {
    /// Start of the arena
    start: NonNull<u8>,
    /// Current allocation pointer
    cursor: *mut u8,
    /// End of the arena
    end: *const u8,
    /// Total size in bytes
    size: usize,
}

impl Arena {
    /// Create a new arena with the given size
    fn new(size: usize) -> Option<Self> {
        let layout = Layout::from_size_align(size, 16).ok()?;
        let ptr = unsafe { alloc(layout) };
        let start = NonNull::new(ptr)?;
        
        Some(Self {
            start,
            cursor: ptr,
            end: unsafe { ptr.add(size) },
            size,
        })
    }

    /// Allocate memory in the arena
    fn alloc(&mut self, size: usize, align: usize) -> Option<NonNull<u8>> {
        // Align the cursor
        let aligned = (self.cursor as usize + align - 1) & !(align - 1);
        let new_cursor = aligned + size;
        
        if new_cursor > self.end as usize {
            return None; // Out of memory
        }
        
        let ptr = aligned as *mut u8;
        self.cursor = new_cursor as *mut u8;
        
        NonNull::new(ptr)
    }

    /// Reset the arena (for copying GC)
    fn reset(&mut self) {
        self.cursor = self.start.as_ptr();
    }

    /// Get the amount of memory used
    fn used(&self) -> usize {
        self.cursor as usize - self.start.as_ptr() as usize
    }

    /// Get the amount of memory available
    fn available(&self) -> usize {
        self.end as usize - self.cursor as usize
    }

    /// Check if the arena contains a pointer
    fn contains(&self, ptr: *const u8) -> bool {
        let addr = ptr as usize;
        let start = self.start.as_ptr() as usize;
        let end = self.end as usize;
        addr >= start && addr < end
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        unsafe {
            let layout = Layout::from_size_align_unchecked(self.size, 16);
            dealloc(self.start.as_ptr(), layout);
        }
    }
}

/// Generational garbage collector heap
pub struct GcHeap {
    /// Young generation (nursery)
    young: Arena,
    /// Old generation
    old: Arena,
    /// Remembered set (old -> young pointers)
    remembered: HashSet<usize>,
    /// Root set (objects that should not be collected)
    roots: HashSet<usize>,
    /// Gray worklist for tricolor marking
    gray_worklist: Vec<NonNull<GcHeader>>,
    /// Configuration
    config: GcConfig,
    /// Statistics
    stats: GcStats,
    /// All allocated objects (for iteration during GC)
    objects: Vec<NonNull<GcHeader>>,
}

/// GC statistics
#[derive(Clone, Debug, Default)]
pub struct GcStats {
    /// Number of minor GCs performed
    pub minor_gc_count: u64,
    /// Number of major GCs performed
    pub major_gc_count: u64,
    /// Total bytes allocated
    pub total_allocated: u64,
    /// Total bytes collected
    pub total_collected: u64,
    /// Current live bytes
    pub live_bytes: u64,
}

impl GcHeap {
    /// Create a new GC heap with default configuration
    pub fn new() -> Option<Self> {
        Self::with_config(GcConfig::default())
    }

    /// Create a new GC heap with custom configuration
    pub fn with_config(config: GcConfig) -> Option<Self> {
        let young = Arena::new(config.young_size)?;
        let old = Arena::new(config.old_size)?;
        
        Some(Self {
            young,
            old,
            remembered: HashSet::new(),
            roots: HashSet::new(),
            gray_worklist: Vec::new(),
            config,
            stats: GcStats::default(),
            objects: Vec::new(),
        })
    }

    /// Allocate a new object
    pub fn alloc<T: GcObject>(&mut self, value: T) -> Option<GcRef<T>> {
        let size = value.size();
        let align = std::mem::align_of::<GcHeader>().max(std::mem::align_of::<T>());
        
        // Try to allocate in young generation first
        let ptr = self.young.alloc(size, align)
            .or_else(|| {
                // Young gen full, try minor GC
                self.minor_gc(&[]);
                self.young.alloc(size, align)
            })
            .or_else(|| {
                // Still full, allocate in old generation
                self.old.alloc(size, align)
            })?;
        
        // Initialize the header
        let header_ptr = ptr.as_ptr() as *mut GcHeader;
        unsafe {
            header_ptr.write(GcHeader::new(T::object_type(), size as u32));
        }
        
        // Initialize the object data
        let data_ptr = unsafe { ptr.as_ptr().add(GcHeader::header_size()) as *mut T };
        unsafe {
            data_ptr.write(value);
        }
        
        // Track the allocation
        self.objects.push(unsafe { NonNull::new_unchecked(header_ptr) });
        self.stats.total_allocated += size as u64;
        self.stats.live_bytes += size as u64;
        
        Some(unsafe { GcRef::from_header_ptr(NonNull::new_unchecked(header_ptr)) })
    }

    /// Allocate a string
    pub fn alloc_string(&mut self, s: &str) -> Option<GcRef<GcString>> {
        let total_size = GcString::total_size(s.len());
        let align = std::mem::align_of::<GcHeader>();
        
        // Try to allocate
        let ptr = self.young.alloc(total_size, align)
            .or_else(|| {
                self.minor_gc(&[]);
                self.young.alloc(total_size, align)
            })
            .or_else(|| {
                self.old.alloc(total_size, align)
            })?;
        
        // Initialize header
        let header_ptr = ptr.as_ptr() as *mut GcHeader;
        unsafe {
            header_ptr.write(GcHeader::new(ObjectType::String, total_size as u32));
        }
        
        // Initialize GcString header
        let string_ptr = unsafe { ptr.as_ptr().add(GcHeader::header_size()) as *mut GcString };
        unsafe {
            // Write the GcString fields directly using raw pointer writes
            let len_ptr = string_ptr as *mut u32;
            let hash_ptr = (string_ptr as *mut u8).add(4) as *mut u32;
            
            std::ptr::write(len_ptr, s.len() as u32);
            std::ptr::write(hash_ptr, hash_string(s));
            
            // Copy string data
            let data_ptr = (string_ptr as *mut u8).add(std::mem::size_of::<GcString>());
            std::ptr::copy_nonoverlapping(s.as_ptr(), data_ptr, s.len());
        }
        
        // Track allocation
        self.objects.push(unsafe { NonNull::new_unchecked(header_ptr) });
        self.stats.total_allocated += total_size as u64;
        self.stats.live_bytes += total_size as u64;
        
        Some(unsafe { GcRef::from_header_ptr(NonNull::new_unchecked(header_ptr)) })
    }

    /// Perform a minor GC (young generation only)
    pub fn minor_gc(&mut self, roots: &[GcRef<()>]) {
        self.stats.minor_gc_count += 1;
        
        // Clear gray worklist
        self.gray_worklist.clear();
        
        // Mark phase - add roots to gray worklist
        for root in roots {
            self.mark_gray(root.header_ptr());
        }
        
        // Also mark from remembered set
        let remembered_addrs: Vec<usize> = self.remembered.iter().copied().collect();
        for addr in remembered_addrs {
            let header = addr as *const GcHeader;
            self.mark_gray(header);
        }
        
        // Also mark from persistent roots
        let root_addrs: Vec<usize> = self.roots.iter().copied().collect();
        for addr in root_addrs {
            let header = addr as *const GcHeader;
            self.mark_gray(header);
        }
        
        // Process gray worklist (tricolor marking)
        self.process_gray_worklist();
        
        // Sweep phase (only young generation)
        self.sweep_young();
        
        // Clear remembered set entries that were collected
        self.remembered.retain(|&addr| {
            let header = unsafe { &*(addr as *const GcHeader) };
            header.color() == GcColor::Black
        });
        
        // Reset colors for next GC
        self.reset_colors();
    }

    /// Perform a major GC (full collection)
    pub fn major_gc(&mut self, roots: &[GcRef<()>]) {
        self.stats.major_gc_count += 1;
        
        // Clear gray worklist
        self.gray_worklist.clear();
        
        // Mark phase - add roots to gray worklist
        for root in roots {
            self.mark_gray(root.header_ptr());
        }
        
        // Also mark from persistent roots
        let root_addrs: Vec<usize> = self.roots.iter().copied().collect();
        for addr in root_addrs {
            let header = addr as *const GcHeader;
            self.mark_gray(header);
        }
        
        // Process gray worklist (tricolor marking)
        self.process_gray_worklist();
        
        // Sweep phase (both generations)
        self.sweep_all();
        
        // Clear remembered set
        self.remembered.clear();
        
        // Reset colors
        self.reset_colors();
    }

    /// Add an object to the gray worklist (mark as gray)
    fn mark_gray(&mut self, header_ptr: *const GcHeader) {
        let header = unsafe { &*header_ptr };
        
        // Already marked (gray or black)?
        if header.color() != GcColor::White {
            return;
        }
        
        // Mark as gray (being processed)
        header.set_color(GcColor::Gray);
        
        // Add to worklist
        if let Some(nn) = NonNull::new(header_ptr as *mut GcHeader) {
            self.gray_worklist.push(nn);
        }
    }

    /// Process the gray worklist until empty (tricolor marking)
    fn process_gray_worklist(&mut self) {
        while let Some(obj_ptr) = self.gray_worklist.pop() {
            let header = unsafe { obj_ptr.as_ref() };
            
            // Skip if already black (processed by another path)
            if header.color() == GcColor::Black {
                continue;
            }
            
            // Trace children based on object type
            self.trace_object(obj_ptr);
            
            // Mark as black (fully processed)
            header.set_color(GcColor::Black);
        }
    }

    /// Trace an object's children and add them to the gray worklist
    fn trace_object(&mut self, obj_ptr: NonNull<GcHeader>) {
        let header = unsafe { obj_ptr.as_ref() };
        let obj_type = header.object_type();
        
        // Get pointer to object data (after header)
        let data_ptr = unsafe {
            (obj_ptr.as_ptr() as *const u8).add(GcHeader::header_size())
        };
        
        match obj_type {
            ObjectType::String => {
                // Strings don't contain references
            }
            ObjectType::Array => {
                // Arrays contain TaggedValues that may be references
                // TODO: Implement array tracing when GcArray is fully integrated
            }
            ObjectType::Object => {
                // Objects contain properties that may be references
                // TODO: Implement object tracing when GcObject is fully integrated
            }
            ObjectType::Function | ObjectType::Closure => {
                // Functions may capture variables
                // TODO: Implement closure tracing
            }
            _ => {
                // Other types - trace if they contain references
            }
        }
    }

    /// Mark an object and its children (legacy method for compatibility)
    fn mark(&mut self, header_ptr: *const GcHeader) {
        self.mark_gray(header_ptr);
    }

    /// Sweep young generation
    fn sweep_young(&mut self) {
        let mut collected = 0u64;
        
        self.objects.retain(|&obj_ptr| {
            let header = unsafe { obj_ptr.as_ref() };
            
            // Only sweep young generation objects
            if !header.is_young() {
                return true;
            }
            
            // Keep black objects, collect white objects
            if header.color() == GcColor::Black {
                true
            } else {
                collected += header.size() as u64;
                false
            }
        });
        
        self.stats.total_collected += collected;
        self.stats.live_bytes = self.stats.live_bytes.saturating_sub(collected);
    }

    /// Sweep all generations
    fn sweep_all(&mut self) {
        let mut collected = 0u64;
        
        self.objects.retain(|&obj_ptr| {
            let header = unsafe { obj_ptr.as_ref() };
            
            if header.color() == GcColor::Black {
                true
            } else {
                collected += header.size() as u64;
                false
            }
        });
        
        self.stats.total_collected += collected;
        self.stats.live_bytes = self.stats.live_bytes.saturating_sub(collected);
    }

    /// Reset all colors to white for next GC cycle
    fn reset_colors(&self) {
        for &obj_ptr in &self.objects {
            let header = unsafe { obj_ptr.as_ref() };
            header.set_color(GcColor::White);
        }
    }

    /// Write barrier - call when writing a reference from old to young
    pub fn write_barrier<T, U>(&mut self, old_obj: GcRef<T>, _new_ref: GcRef<U>) {
        let header = old_obj.header();
        
        // Only track if old object is in old generation
        if !header.is_young() {
            self.remembered.insert(old_obj.addr());
        }
    }

    /// Add an object to the root set (prevents collection)
    pub fn add_root<T>(&mut self, obj: GcRef<T>) {
        self.roots.insert(obj.addr());
    }

    /// Remove an object from the root set
    pub fn remove_root<T>(&mut self, obj: GcRef<T>) {
        self.roots.remove(&obj.addr());
    }

    /// Clear all roots (use with caution)
    pub fn clear_roots(&mut self) {
        self.roots.clear();
    }

    /// Get the number of roots
    pub fn root_count(&self) -> usize {
        self.roots.len()
    }

    /// Get GC statistics
    pub fn stats(&self) -> &GcStats {
        &self.stats
    }

    /// Get memory usage
    pub fn memory_usage(&self) -> MemoryUsage {
        MemoryUsage {
            young_used: self.young.used(),
            young_available: self.young.available(),
            old_used: self.old.used(),
            old_available: self.old.available(),
            total_objects: self.objects.len(),
        }
    }

    /// Check if we should trigger a minor GC
    pub fn should_minor_gc(&self) -> bool {
        let usage = self.young.used() as f64 / self.config.young_size as f64;
        usage >= self.config.minor_gc_threshold
    }

    /// Check if we should trigger a major GC
    pub fn should_major_gc(&self) -> bool {
        let usage = self.old.used() as f64 / self.config.old_size as f64;
        usage >= self.config.major_gc_threshold
    }
}

impl Default for GcHeap {
    fn default() -> Self {
        Self::new().expect("Failed to create GC heap")
    }
}

/// Memory usage information
#[derive(Clone, Debug)]
pub struct MemoryUsage {
    pub young_used: usize,
    pub young_available: usize,
    pub old_used: usize,
    pub old_available: usize,
    pub total_objects: usize,
}

/// Simple string hash function
fn hash_string(s: &str) -> u32 {
    let mut hash = 0u32;
    for byte in s.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(byte as u32);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heap_creation() {
        let heap = GcHeap::new();
        assert!(heap.is_some());
    }

    #[test]
    fn test_string_allocation() {
        let mut heap = GcHeap::new().unwrap();
        
        let s = heap.alloc_string("hello, world!");
        assert!(s.is_some());
        
        let gc_string = s.unwrap();
        assert_eq!(gc_string.as_str(), "hello, world!");
        assert_eq!(gc_string.len(), 13);
    }

    #[test]
    fn test_multiple_allocations() {
        let mut heap = GcHeap::new().unwrap();
        
        let strings: Vec<_> = (0..100)
            .map(|i| heap.alloc_string(&format!("string_{}", i)).unwrap())
            .collect();
        
        for (i, s) in strings.iter().enumerate() {
            assert_eq!(s.as_str(), format!("string_{}", i));
        }
    }

    #[test]
    fn test_memory_usage() {
        let mut heap = GcHeap::new().unwrap();
        
        let initial = heap.memory_usage();
        assert_eq!(initial.young_used, 0);
        
        heap.alloc_string("test").unwrap();
        
        let after = heap.memory_usage();
        assert!(after.young_used > 0);
        assert_eq!(after.total_objects, 1);
    }
}
