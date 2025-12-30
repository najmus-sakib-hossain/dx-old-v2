//! CPython C Extension Compatibility Layer
//!
//! Implements PyObject_* functions, buffer protocol, and GIL compatibility API
//! for running C extensions like NumPy.

// Allow non-standard naming conventions to match CPython's C API
#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::ffi::{c_char, c_int, c_void};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Mutex;
use thiserror::Error;

/// Errors from C extension operations
#[derive(Debug, Error)]
pub enum CExtError {
    #[error("Null pointer")]
    NullPointer,

    #[error("Type error: {0}")]
    TypeError(String),

    #[error("Attribute error: {0}")]
    AttributeError(String),

    #[error("Buffer error: {0}")]
    BufferError(String),

    #[error("GIL error: {0}")]
    GilError(String),
}

/// Result type for C extension operations
pub type CExtResult<T> = Result<T, CExtError>;

// =============================================================================
// PyObject - Core object structure
// =============================================================================

/// PyObject structure compatible with CPython's PyObject
#[repr(C)]
pub struct PyObject {
    /// Reference count
    pub ob_refcnt: AtomicI64,
    /// Type object pointer
    pub ob_type: *mut PyTypeObject,
}

impl PyObject {
    /// Create a new PyObject with refcount 1
    pub fn new(ob_type: *mut PyTypeObject) -> Self {
        Self {
            ob_refcnt: AtomicI64::new(1),
            ob_type,
        }
    }
}

/// PyTypeObject structure (simplified)
#[repr(C)]
pub struct PyTypeObject {
    /// Base object
    pub ob_base: PyObject,
    /// Type name
    pub tp_name: *const c_char,
    /// Basic size
    pub tp_basicsize: isize,
    /// Item size (for variable-size objects)
    pub tp_itemsize: isize,
    /// Destructor
    pub tp_dealloc: Option<unsafe extern "C" fn(*mut PyObject)>,
    /// Get attribute
    pub tp_getattr: Option<unsafe extern "C" fn(*mut PyObject, *mut c_char) -> *mut PyObject>,
    /// Set attribute
    pub tp_setattr:
        Option<unsafe extern "C" fn(*mut PyObject, *mut c_char, *mut PyObject) -> c_int>,
    /// Repr
    pub tp_repr: Option<unsafe extern "C" fn(*mut PyObject) -> *mut PyObject>,
    /// Hash
    pub tp_hash: Option<unsafe extern "C" fn(*mut PyObject) -> isize>,
    /// Call
    pub tp_call:
        Option<unsafe extern "C" fn(*mut PyObject, *mut PyObject, *mut PyObject) -> *mut PyObject>,
    /// Str
    pub tp_str: Option<unsafe extern "C" fn(*mut PyObject) -> *mut PyObject>,
    /// Get attribute (new style)
    pub tp_getattro: Option<unsafe extern "C" fn(*mut PyObject, *mut PyObject) -> *mut PyObject>,
    /// Set attribute (new style)
    pub tp_setattro:
        Option<unsafe extern "C" fn(*mut PyObject, *mut PyObject, *mut PyObject) -> c_int>,
    /// Buffer protocol
    pub tp_as_buffer: *mut PyBufferProcs,
    /// Type flags
    pub tp_flags: u64,
    /// Documentation string
    pub tp_doc: *const c_char,
    /// Traverse for GC
    pub tp_traverse: Option<unsafe extern "C" fn(*mut PyObject, visitproc, *mut c_void) -> c_int>,
    /// Clear for GC
    pub tp_clear: Option<unsafe extern "C" fn(*mut PyObject) -> c_int>,
    /// Rich compare
    pub tp_richcompare:
        Option<unsafe extern "C" fn(*mut PyObject, *mut PyObject, c_int) -> *mut PyObject>,
    /// Iterator
    pub tp_iter: Option<unsafe extern "C" fn(*mut PyObject) -> *mut PyObject>,
    /// Iterator next
    pub tp_iternext: Option<unsafe extern "C" fn(*mut PyObject) -> *mut PyObject>,
    /// Methods
    pub tp_methods: *mut PyMethodDef,
    /// Members
    pub tp_members: *mut PyMemberDef,
    /// Getset descriptors
    pub tp_getset: *mut PyGetSetDef,
    /// Base type
    pub tp_base: *mut PyTypeObject,
    /// Dict
    pub tp_dict: *mut PyObject,
    /// Descriptor get
    pub tp_descr_get:
        Option<unsafe extern "C" fn(*mut PyObject, *mut PyObject, *mut PyObject) -> *mut PyObject>,
    /// Descriptor set
    pub tp_descr_set:
        Option<unsafe extern "C" fn(*mut PyObject, *mut PyObject, *mut PyObject) -> c_int>,
    /// Dict offset
    pub tp_dictoffset: isize,
    /// Init
    pub tp_init: Option<unsafe extern "C" fn(*mut PyObject, *mut PyObject, *mut PyObject) -> c_int>,
    /// Alloc
    pub tp_alloc: Option<unsafe extern "C" fn(*mut PyTypeObject, isize) -> *mut PyObject>,
    /// New
    pub tp_new: Option<
        unsafe extern "C" fn(*mut PyTypeObject, *mut PyObject, *mut PyObject) -> *mut PyObject,
    >,
    /// Free
    pub tp_free: Option<unsafe extern "C" fn(*mut c_void)>,
}

/// Visitor function for GC traversal
pub type visitproc = unsafe extern "C" fn(*mut PyObject, *mut c_void) -> c_int;

/// Method definition
#[repr(C)]
pub struct PyMethodDef {
    pub ml_name: *const c_char,
    pub ml_meth: Option<unsafe extern "C" fn(*mut PyObject, *mut PyObject) -> *mut PyObject>,
    pub ml_flags: c_int,
    pub ml_doc: *const c_char,
}

/// Member definition
#[repr(C)]
pub struct PyMemberDef {
    pub name: *const c_char,
    pub type_code: c_int,
    pub offset: isize,
    pub flags: c_int,
    pub doc: *const c_char,
}

/// GetSet definition
#[repr(C)]
pub struct PyGetSetDef {
    pub name: *const c_char,
    pub get: Option<unsafe extern "C" fn(*mut PyObject, *mut c_void) -> *mut PyObject>,
    pub set: Option<unsafe extern "C" fn(*mut PyObject, *mut PyObject, *mut c_void) -> c_int>,
    pub doc: *const c_char,
    pub closure: *mut c_void,
}

// =============================================================================
// Buffer Protocol (PEP 3118)
// =============================================================================

/// Buffer protocol procedures
#[repr(C)]
pub struct PyBufferProcs {
    pub bf_getbuffer: Option<unsafe extern "C" fn(*mut PyObject, *mut Py_buffer, c_int) -> c_int>,
    pub bf_releasebuffer: Option<unsafe extern "C" fn(*mut PyObject, *mut Py_buffer)>,
}

/// Buffer structure (Py_buffer)
#[repr(C)]
pub struct Py_buffer {
    /// Pointer to the buffer data
    pub buf: *mut c_void,
    /// Product of shape (total number of items)
    pub len: isize,
    /// Size of each element
    pub itemsize: isize,
    /// Read-only flag
    pub readonly: c_int,
    /// Number of dimensions
    pub ndim: c_int,
    /// Format string (struct module style)
    pub format: *mut c_char,
    /// Shape array
    pub shape: *mut isize,
    /// Strides array
    pub strides: *mut isize,
    /// Suboffsets array (for PIL-style arrays)
    pub suboffsets: *mut isize,
    /// Internal data for the exporter
    pub internal: *mut c_void,
    /// The exporting object
    pub obj: *mut PyObject,
}

impl Py_buffer {
    /// Create a new empty buffer
    pub fn new() -> Self {
        Self {
            buf: ptr::null_mut(),
            len: 0,
            itemsize: 0,
            readonly: 0,
            ndim: 0,
            format: ptr::null_mut(),
            shape: ptr::null_mut(),
            strides: ptr::null_mut(),
            suboffsets: ptr::null_mut(),
            internal: ptr::null_mut(),
            obj: ptr::null_mut(),
        }
    }

    /// Check if buffer is valid
    pub fn is_valid(&self) -> bool {
        !self.buf.is_null()
    }

    /// Get buffer as a slice (unsafe - caller must ensure validity)
    ///
    /// # Safety
    /// Caller must ensure the buffer is valid and properly aligned for type T.
    /// The buffer must remain valid for the lifetime of the returned slice.
    pub unsafe fn as_slice<T>(&self) -> Option<&[T]> {
        if self.buf.is_null() || self.len <= 0 {
            return None;
        }
        let count = self.len as usize / std::mem::size_of::<T>();
        Some(std::slice::from_raw_parts(self.buf as *const T, count))
    }

    /// Get buffer as a mutable slice (unsafe - caller must ensure validity)
    ///
    /// # Safety
    /// Caller must ensure the buffer is valid, properly aligned for type T,
    /// and not read-only. The buffer must remain valid for the lifetime of
    /// the returned slice.
    pub unsafe fn as_mut_slice<T>(&mut self) -> Option<&mut [T]> {
        if self.buf.is_null() || self.len <= 0 || self.readonly != 0 {
            return None;
        }
        let count = self.len as usize / std::mem::size_of::<T>();
        Some(std::slice::from_raw_parts_mut(self.buf as *mut T, count))
    }
}

impl Default for Py_buffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Buffer flags
pub mod buffer_flags {
    use std::ffi::c_int;

    pub const PyBUF_SIMPLE: c_int = 0;
    pub const PyBUF_WRITABLE: c_int = 0x0001;
    pub const PyBUF_FORMAT: c_int = 0x0004;
    pub const PyBUF_ND: c_int = 0x0008;
    pub const PyBUF_STRIDES: c_int = 0x0010 | PyBUF_ND;
    pub const PyBUF_C_CONTIGUOUS: c_int = 0x0020 | PyBUF_STRIDES;
    pub const PyBUF_F_CONTIGUOUS: c_int = 0x0040 | PyBUF_STRIDES;
    pub const PyBUF_ANY_CONTIGUOUS: c_int = 0x0080 | PyBUF_STRIDES;
    pub const PyBUF_INDIRECT: c_int = 0x0100 | PyBUF_STRIDES;
    pub const PyBUF_CONTIG: c_int = PyBUF_ND | PyBUF_WRITABLE;
    pub const PyBUF_CONTIG_RO: c_int = PyBUF_ND;
    pub const PyBUF_STRIDED: c_int = PyBUF_STRIDES | PyBUF_WRITABLE;
    pub const PyBUF_STRIDED_RO: c_int = PyBUF_STRIDES;
    pub const PyBUF_RECORDS: c_int = PyBUF_STRIDES | PyBUF_WRITABLE | PyBUF_FORMAT;
    pub const PyBUF_RECORDS_RO: c_int = PyBUF_STRIDES | PyBUF_FORMAT;
    pub const PyBUF_FULL: c_int = PyBUF_INDIRECT | PyBUF_WRITABLE | PyBUF_FORMAT;
    pub const PyBUF_FULL_RO: c_int = PyBUF_INDIRECT | PyBUF_FORMAT;
}

// =============================================================================
// GIL Compatibility API
// =============================================================================

/// Global Interpreter Lock state
static GIL_LOCKED: AtomicBool = AtomicBool::new(false);
static GIL_HOLDER: Mutex<Option<std::thread::ThreadId>> = Mutex::new(None);

/// GIL state for PyGILState_Ensure/Release
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PyGILState_STATE {
    PyGILState_LOCKED = 0,
    PyGILState_UNLOCKED = 1,
}

/// Thread state structure (simplified)
#[repr(C)]
pub struct PyThreadState {
    /// Previous thread state
    pub prev: *mut PyThreadState,
    /// Next thread state
    pub next: *mut PyThreadState,
    /// Interpreter state
    pub interp: *mut PyInterpreterState,
    /// Current frame
    pub frame: *mut c_void,
    /// Recursion depth
    pub recursion_depth: c_int,
    /// Thread ID
    pub thread_id: u64,
}

/// Interpreter state structure (simplified)
#[repr(C)]
pub struct PyInterpreterState {
    /// Next interpreter
    pub next: *mut PyInterpreterState,
    /// Thread state head
    pub tstate_head: *mut PyThreadState,
    /// Modules dict
    pub modules: *mut PyObject,
    /// Builtins dict
    pub builtins: *mut PyObject,
}

/// GIL state manager
pub struct GilState {
    /// Whether we acquired the GIL
    acquired: bool,
    /// Previous state
    prev_state: PyGILState_STATE,
}

impl GilState {
    /// Ensure the GIL is held (like PyGILState_Ensure)
    pub fn ensure() -> Self {
        let current_thread = std::thread::current().id();
        let mut holder = GIL_HOLDER.lock().unwrap();

        let acquired = if *holder == Some(current_thread) {
            // Already hold the GIL
            false
        } else {
            // Need to acquire
            while GIL_LOCKED
                .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
                .is_err()
            {
                std::hint::spin_loop();
            }
            *holder = Some(current_thread);
            true
        };

        Self {
            acquired,
            prev_state: if acquired {
                PyGILState_STATE::PyGILState_UNLOCKED
            } else {
                PyGILState_STATE::PyGILState_LOCKED
            },
        }
    }

    /// Release the GIL (like PyGILState_Release)
    pub fn release(self) {
        if self.acquired {
            let mut holder = GIL_HOLDER.lock().unwrap();
            *holder = None;
            GIL_LOCKED.store(false, Ordering::Release);
        }
    }

    /// Get the previous state
    pub fn prev_state(&self) -> PyGILState_STATE {
        self.prev_state
    }
}

/// RAII guard for GIL
pub struct GilGuard {
    state: Option<GilState>,
}

impl GilGuard {
    /// Acquire the GIL
    pub fn acquire() -> Self {
        Self {
            state: Some(GilState::ensure()),
        }
    }

    /// Check if GIL is held
    pub fn is_held() -> bool {
        GIL_LOCKED.load(Ordering::Acquire)
    }
}

impl Drop for GilGuard {
    fn drop(&mut self) {
        if let Some(state) = self.state.take() {
            state.release();
        }
    }
}

/// Allow GIL-free execution (like Py_BEGIN_ALLOW_THREADS)
pub struct AllowThreads {
    _guard: (),
}

impl AllowThreads {
    /// Begin allowing threads (release GIL temporarily)
    pub fn begin() -> Self {
        // In a real implementation, this would release the GIL
        // For now, we just mark that threads are allowed
        Self { _guard: () }
    }
}

impl Drop for AllowThreads {
    fn drop(&mut self) {
        // Re-acquire GIL when dropped
    }
}

// =============================================================================
// PyObject_* Functions
// =============================================================================

/// Increment reference count
///
/// # Safety
/// The pointer must be null or point to a valid PyObject.
#[no_mangle]
pub unsafe extern "C" fn Py_IncRef(obj: *mut PyObject) {
    if !obj.is_null() {
        (*obj).ob_refcnt.fetch_add(1, Ordering::Relaxed);
    }
}

/// Decrement reference count
///
/// # Safety
/// The pointer must be null or point to a valid PyObject with refcnt > 0.
#[no_mangle]
pub unsafe extern "C" fn Py_DecRef(obj: *mut PyObject) {
    if !obj.is_null() {
        let old = (*obj).ob_refcnt.fetch_sub(1, Ordering::Release);
        if old == 1 {
            std::sync::atomic::fence(Ordering::Acquire);
            // Would call tp_dealloc here
            if let Some(dealloc) = (*(*obj).ob_type).tp_dealloc {
                dealloc(obj);
            }
        }
    }
}

/// Get reference count
///
/// # Safety
/// The pointer must be null or point to a valid PyObject.
#[no_mangle]
pub unsafe extern "C" fn Py_REFCNT(obj: *const PyObject) -> isize {
    if obj.is_null() {
        0
    } else {
        (*obj).ob_refcnt.load(Ordering::Relaxed) as isize
    }
}

/// Get type object
///
/// # Safety
/// The pointer must be null or point to a valid PyObject.
#[no_mangle]
pub unsafe extern "C" fn Py_TYPE(obj: *const PyObject) -> *mut PyTypeObject {
    if obj.is_null() {
        ptr::null_mut()
    } else {
        (*obj).ob_type
    }
}

/// Get attribute by name (string)
///
/// # Safety
/// All pointers must be null or point to valid objects. The name must be a
/// valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn PyObject_GetAttrString(
    obj: *mut PyObject,
    name: *const c_char,
) -> *mut PyObject {
    if obj.is_null() || name.is_null() {
        return ptr::null_mut();
    }

    let type_obj = (*obj).ob_type;
    if type_obj.is_null() {
        return ptr::null_mut();
    }

    // Try tp_getattr first (old style)
    if let Some(getattr) = (*type_obj).tp_getattr {
        return getattr(obj, name as *mut c_char);
    }

    // Would need to convert name to PyObject and use tp_getattro
    ptr::null_mut()
}

/// Set attribute by name (string)
///
/// # Safety
/// All pointers must be null or point to valid objects. The name must be a
/// valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn PyObject_SetAttrString(
    obj: *mut PyObject,
    name: *const c_char,
    value: *mut PyObject,
) -> c_int {
    if obj.is_null() || name.is_null() {
        return -1;
    }

    let type_obj = (*obj).ob_type;
    if type_obj.is_null() {
        return -1;
    }

    // Try tp_setattr first (old style)
    if let Some(setattr) = (*type_obj).tp_setattr {
        return setattr(obj, name as *mut c_char, value);
    }

    -1
}

/// Check if object has attribute
///
/// # Safety
/// All pointers must be null or point to valid objects. The name must be a
/// valid null-terminated C string.
#[no_mangle]
pub unsafe extern "C" fn PyObject_HasAttrString(obj: *mut PyObject, name: *const c_char) -> c_int {
    let attr = PyObject_GetAttrString(obj, name);
    if attr.is_null() {
        0
    } else {
        Py_DecRef(attr);
        1
    }
}

/// Get attribute by PyObject name
///
/// # Safety
/// All pointers must be null or point to valid PyObjects.
#[no_mangle]
pub unsafe extern "C" fn PyObject_GetAttr(
    obj: *mut PyObject,
    name: *mut PyObject,
) -> *mut PyObject {
    if obj.is_null() || name.is_null() {
        return ptr::null_mut();
    }

    let type_obj = (*obj).ob_type;
    if type_obj.is_null() {
        return ptr::null_mut();
    }

    if let Some(getattro) = (*type_obj).tp_getattro {
        return getattro(obj, name);
    }

    ptr::null_mut()
}

/// Set attribute by PyObject name
///
/// # Safety
/// All pointers must be null or point to valid PyObjects.
#[no_mangle]
pub unsafe extern "C" fn PyObject_SetAttr(
    obj: *mut PyObject,
    name: *mut PyObject,
    value: *mut PyObject,
) -> c_int {
    if obj.is_null() || name.is_null() {
        return -1;
    }

    let type_obj = (*obj).ob_type;
    if type_obj.is_null() {
        return -1;
    }

    if let Some(setattro) = (*type_obj).tp_setattro {
        return setattro(obj, name, value);
    }

    -1
}

/// Call object with args and kwargs
///
/// # Safety
/// All pointers must be null or point to valid PyObjects.
#[no_mangle]
pub unsafe extern "C" fn PyObject_Call(
    callable: *mut PyObject,
    args: *mut PyObject,
    kwargs: *mut PyObject,
) -> *mut PyObject {
    if callable.is_null() {
        return ptr::null_mut();
    }

    let type_obj = (*callable).ob_type;
    if type_obj.is_null() {
        return ptr::null_mut();
    }

    if let Some(call) = (*type_obj).tp_call {
        return call(callable, args, kwargs);
    }

    ptr::null_mut()
}

/// Get string representation
///
/// # Safety
/// The pointer must be null or point to a valid PyObject.
#[no_mangle]
pub unsafe extern "C" fn PyObject_Repr(obj: *mut PyObject) -> *mut PyObject {
    if obj.is_null() {
        return ptr::null_mut();
    }

    let type_obj = (*obj).ob_type;
    if type_obj.is_null() {
        return ptr::null_mut();
    }

    if let Some(repr) = (*type_obj).tp_repr {
        return repr(obj);
    }

    ptr::null_mut()
}

/// Get string representation (str)
///
/// # Safety
/// The pointer must be null or point to a valid PyObject.
#[no_mangle]
pub unsafe extern "C" fn PyObject_Str(obj: *mut PyObject) -> *mut PyObject {
    if obj.is_null() {
        return ptr::null_mut();
    }

    let type_obj = (*obj).ob_type;
    if type_obj.is_null() {
        return ptr::null_mut();
    }

    if let Some(str_fn) = (*type_obj).tp_str {
        return str_fn(obj);
    }

    // Fall back to repr
    PyObject_Repr(obj)
}

/// Get hash value
///
/// # Safety
/// The pointer must be null or point to a valid PyObject.
#[no_mangle]
pub unsafe extern "C" fn PyObject_Hash(obj: *mut PyObject) -> isize {
    if obj.is_null() {
        return -1;
    }

    let type_obj = (*obj).ob_type;
    if type_obj.is_null() {
        return -1;
    }

    if let Some(hash) = (*type_obj).tp_hash {
        return hash(obj);
    }

    // Default: use pointer as hash
    obj as isize
}

/// Check if object is true
///
/// # Safety
/// The pointer must be null or point to a valid PyObject.
#[no_mangle]
pub unsafe extern "C" fn PyObject_IsTrue(obj: *mut PyObject) -> c_int {
    if obj.is_null() {
        return 0;
    }

    // Would check __bool__ or __len__
    1
}

/// Rich comparison
///
/// # Safety
/// All pointers must be null or point to valid PyObjects.
#[no_mangle]
pub unsafe extern "C" fn PyObject_RichCompare(
    obj1: *mut PyObject,
    obj2: *mut PyObject,
    op: c_int,
) -> *mut PyObject {
    if obj1.is_null() || obj2.is_null() {
        return ptr::null_mut();
    }

    let type_obj = (*obj1).ob_type;
    if type_obj.is_null() {
        return ptr::null_mut();
    }

    if let Some(richcompare) = (*type_obj).tp_richcompare {
        return richcompare(obj1, obj2, op);
    }

    ptr::null_mut()
}

/// Rich comparison operators
pub mod compare_ops {
    use std::ffi::c_int;

    pub const Py_LT: c_int = 0;
    pub const Py_LE: c_int = 1;
    pub const Py_EQ: c_int = 2;
    pub const Py_NE: c_int = 3;
    pub const Py_GT: c_int = 4;
    pub const Py_GE: c_int = 5;
}

// =============================================================================
// Buffer Protocol Functions
// =============================================================================

/// Get buffer from object
///
/// # Safety
/// All pointers must be null or point to valid objects. The view pointer
/// must point to a valid Py_buffer struct that can be written to.
#[no_mangle]
pub unsafe extern "C" fn PyObject_GetBuffer(
    obj: *mut PyObject,
    view: *mut Py_buffer,
    flags: c_int,
) -> c_int {
    if obj.is_null() || view.is_null() {
        return -1;
    }

    let type_obj = (*obj).ob_type;
    if type_obj.is_null() {
        return -1;
    }

    let buffer_procs = (*type_obj).tp_as_buffer;
    if buffer_procs.is_null() {
        return -1;
    }

    if let Some(getbuffer) = (*buffer_procs).bf_getbuffer {
        let result = getbuffer(obj, view, flags);
        if result == 0 {
            // Success - increment ref on obj
            (*view).obj = obj;
            Py_IncRef(obj);
        }
        return result;
    }

    -1
}

/// Release buffer
///
/// # Safety
/// The pointer must be null or point to a valid Py_buffer that was
/// previously obtained via PyObject_GetBuffer.
#[no_mangle]
pub unsafe extern "C" fn PyBuffer_Release(view: *mut Py_buffer) {
    if view.is_null() {
        return;
    }

    let obj = (*view).obj;
    if obj.is_null() {
        return;
    }

    let type_obj = (*obj).ob_type;
    if !type_obj.is_null() {
        let buffer_procs = (*type_obj).tp_as_buffer;
        if !buffer_procs.is_null() {
            if let Some(releasebuffer) = (*buffer_procs).bf_releasebuffer {
                releasebuffer(obj, view);
            }
        }
    }

    Py_DecRef(obj);
    (*view).obj = ptr::null_mut();
}

/// Check if object supports buffer protocol
///
/// # Safety
/// The pointer must be null or point to a valid PyObject.
#[no_mangle]
pub unsafe extern "C" fn PyObject_CheckBuffer(obj: *mut PyObject) -> c_int {
    if obj.is_null() {
        return 0;
    }

    let type_obj = (*obj).ob_type;
    if type_obj.is_null() {
        return 0;
    }

    let buffer_procs = (*type_obj).tp_as_buffer;
    if buffer_procs.is_null() {
        return 0;
    }

    if (*buffer_procs).bf_getbuffer.is_some() {
        1
    } else {
        0
    }
}

/// Check if buffer is contiguous
///
/// # Safety
/// The pointer must be null or point to a valid Py_buffer.
#[no_mangle]
pub unsafe extern "C" fn PyBuffer_IsContiguous(view: *const Py_buffer, order: c_char) -> c_int {
    if view.is_null() {
        return 0;
    }

    let view = &*view;

    // Simple case: 1D array is always contiguous
    if view.ndim <= 1 {
        return 1;
    }

    // Check strides for contiguity
    if view.strides.is_null() {
        return 1; // No strides means C-contiguous
    }

    let shape = std::slice::from_raw_parts(view.shape, view.ndim as usize);
    let strides = std::slice::from_raw_parts(view.strides, view.ndim as usize);

    match order as u8 as char {
        'C' | 'c' => {
            // C-contiguous: last dimension has stride = itemsize
            let mut expected_stride = view.itemsize;
            for i in (0..view.ndim as usize).rev() {
                if strides[i] != expected_stride {
                    return 0;
                }
                expected_stride *= shape[i];
            }
            1
        }
        'F' | 'f' => {
            // Fortran-contiguous: first dimension has stride = itemsize
            let mut expected_stride = view.itemsize;
            for i in 0..view.ndim as usize {
                if strides[i] != expected_stride {
                    return 0;
                }
                expected_stride *= shape[i];
            }
            1
        }
        'A' | 'a' => {
            // Any contiguous
            if PyBuffer_IsContiguous(view, b'C' as c_char) != 0
                || PyBuffer_IsContiguous(view, b'F' as c_char) != 0
            {
                1
            } else {
                0
            }
        }
        _ => 0,
    }
}

// =============================================================================
// GIL Functions
// =============================================================================

/// Ensure GIL is held
#[no_mangle]
pub extern "C" fn PyGILState_Ensure() -> PyGILState_STATE {
    let state = GilState::ensure();
    let prev = state.prev_state();
    // Note: GilState doesn't implement Drop, so we just let it go out of scope
    // without releasing. The caller is responsible for calling PyGILState_Release.
    let _ = state;
    prev
}

/// Release GIL
#[no_mangle]
pub extern "C" fn PyGILState_Release(state: PyGILState_STATE) {
    if state == PyGILState_STATE::PyGILState_UNLOCKED {
        // We acquired the GIL, so release it
        let mut holder = GIL_HOLDER.lock().unwrap();
        *holder = None;
        GIL_LOCKED.store(false, Ordering::Release);
    }
}

/// Check if GIL is held by current thread
#[no_mangle]
pub extern "C" fn PyGILState_Check() -> c_int {
    let current_thread = std::thread::current().id();
    let holder = GIL_HOLDER.lock().unwrap();
    if *holder == Some(current_thread) {
        1
    } else {
        0
    }
}

// =============================================================================
// Type Flags
// =============================================================================

pub mod type_flags {
    pub const Py_TPFLAGS_DEFAULT: u64 = 0;
    pub const Py_TPFLAGS_HEAPTYPE: u64 = 1 << 9;
    pub const Py_TPFLAGS_BASETYPE: u64 = 1 << 10;
    pub const Py_TPFLAGS_HAVE_GC: u64 = 1 << 14;
    pub const Py_TPFLAGS_HAVE_FINALIZE: u64 = 1 << 0;
    pub const Py_TPFLAGS_HAVE_VERSION_TAG: u64 = 1 << 18;
    pub const Py_TPFLAGS_VALID_VERSION_TAG: u64 = 1 << 19;
    pub const Py_TPFLAGS_IS_ABSTRACT: u64 = 1 << 20;
    pub const Py_TPFLAGS_LONG_SUBCLASS: u64 = 1 << 24;
    pub const Py_TPFLAGS_LIST_SUBCLASS: u64 = 1 << 25;
    pub const Py_TPFLAGS_TUPLE_SUBCLASS: u64 = 1 << 26;
    pub const Py_TPFLAGS_BYTES_SUBCLASS: u64 = 1 << 27;
    pub const Py_TPFLAGS_UNICODE_SUBCLASS: u64 = 1 << 28;
    pub const Py_TPFLAGS_DICT_SUBCLASS: u64 = 1 << 29;
    pub const Py_TPFLAGS_BASE_EXC_SUBCLASS: u64 = 1 << 30;
    pub const Py_TPFLAGS_TYPE_SUBCLASS: u64 = 1 << 31;
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_py_buffer_new() {
        let buf = Py_buffer::new();
        assert!(!buf.is_valid());
        assert_eq!(buf.len, 0);
        assert_eq!(buf.ndim, 0);
    }

    #[test]
    fn test_py_buffer_as_slice() {
        let data: Vec<i32> = vec![1, 2, 3, 4, 5];
        let mut buf = Py_buffer::new();
        buf.buf = data.as_ptr() as *mut c_void;
        buf.len = (data.len() * std::mem::size_of::<i32>()) as isize;
        buf.itemsize = std::mem::size_of::<i32>() as isize;
        buf.readonly = 1;

        unsafe {
            let slice: &[i32] = buf.as_slice().unwrap();
            assert_eq!(slice, &[1, 2, 3, 4, 5]);
        }
    }

    #[test]
    fn test_gil_state() {
        // Ensure GIL
        let state = GilState::ensure();
        assert!(GilGuard::is_held());

        // Release GIL
        state.release();
        assert!(!GilGuard::is_held());
    }

    #[test]
    fn test_gil_guard() {
        {
            let _guard = GilGuard::acquire();
            assert!(GilGuard::is_held());
        }
        // GIL should be released when guard is dropped
        assert!(!GilGuard::is_held());
    }

    #[test]
    fn test_gil_reentrant() {
        let state1 = GilState::ensure();
        assert_eq!(state1.prev_state(), PyGILState_STATE::PyGILState_UNLOCKED);

        // Second ensure should see we already hold it
        let state2 = GilState::ensure();
        assert_eq!(state2.prev_state(), PyGILState_STATE::PyGILState_LOCKED);

        // Release in reverse order
        state2.release(); // Should not actually release
        assert!(GilGuard::is_held());

        state1.release(); // Should actually release
        assert!(!GilGuard::is_held());
    }

    #[test]
    fn test_py_object_refcount() {
        let mut type_obj = PyTypeObject {
            ob_base: PyObject::new(ptr::null_mut()),
            tp_name: ptr::null(),
            tp_basicsize: 0,
            tp_itemsize: 0,
            tp_dealloc: None,
            tp_getattr: None,
            tp_setattr: None,
            tp_repr: None,
            tp_hash: None,
            tp_call: None,
            tp_str: None,
            tp_getattro: None,
            tp_setattro: None,
            tp_as_buffer: ptr::null_mut(),
            tp_flags: 0,
            tp_doc: ptr::null(),
            tp_traverse: None,
            tp_clear: None,
            tp_richcompare: None,
            tp_iter: None,
            tp_iternext: None,
            tp_methods: ptr::null_mut(),
            tp_members: ptr::null_mut(),
            tp_getset: ptr::null_mut(),
            tp_base: ptr::null_mut(),
            tp_dict: ptr::null_mut(),
            tp_descr_get: None,
            tp_descr_set: None,
            tp_dictoffset: 0,
            tp_init: None,
            tp_alloc: None,
            tp_new: None,
            tp_free: None,
        };

        let mut obj = PyObject::new(&mut type_obj);

        unsafe {
            assert_eq!(Py_REFCNT(&obj), 1);

            Py_IncRef(&mut obj);
            assert_eq!(Py_REFCNT(&obj), 2);

            Py_DecRef(&mut obj);
            assert_eq!(Py_REFCNT(&obj), 1);
        }
    }

    #[test]
    fn test_buffer_contiguous_1d() {
        let buf = Py_buffer {
            buf: ptr::null_mut(),
            len: 100,
            itemsize: 4,
            readonly: 0,
            ndim: 1,
            format: ptr::null_mut(),
            shape: ptr::null_mut(),
            strides: ptr::null_mut(),
            suboffsets: ptr::null_mut(),
            internal: ptr::null_mut(),
            obj: ptr::null_mut(),
        };

        unsafe {
            assert_eq!(PyBuffer_IsContiguous(&buf, b'C' as c_char), 1);
            assert_eq!(PyBuffer_IsContiguous(&buf, b'F' as c_char), 1);
            assert_eq!(PyBuffer_IsContiguous(&buf, b'A' as c_char), 1);
        }
    }
}
