//! PyType - Type object and type system

use crate::header::{PyObjectHeader, TypeTag, ObjectFlags};
use crate::pylist::PyValue;
use std::sync::Arc;
use dashmap::DashMap;

/// Type object representing a Python type
pub struct PyType {
    /// Object header
    pub header: PyObjectHeader,
    /// Type name
    pub name: String,
    /// Qualified name
    pub qualname: String,
    /// Module name
    pub module: Option<String>,
    /// Base types (for MRO)
    pub bases: Vec<Arc<PyType>>,
    /// Method resolution order
    pub mro: Vec<Arc<PyType>>,
    /// Type attributes/methods
    pub dict: DashMap<String, PyValue>,
    /// Type flags
    pub type_flags: TypeFlags,
    /// __slots__ if defined
    pub slots: Option<Vec<String>>,
    /// Metaclass
    pub metaclass: Option<Arc<PyType>>,
}

/// Type-specific flags
#[derive(Debug, Clone, Copy, Default)]
pub struct TypeFlags {
    pub is_abstract: bool,
    pub is_final: bool,
    pub has_gc: bool,
    pub has_dict: bool,
    pub has_slots: bool,
    pub is_basetype: bool,
    pub is_heaptype: bool,
}

/// Slot in a type's dictionary (legacy, kept for compatibility)
#[derive(Clone)]
pub enum PyTypeSlot {
    /// A method (function)
    Method(Arc<dyn Fn() + Send + Sync>),
    /// A class method
    ClassMethod(Arc<dyn Fn() + Send + Sync>),
    /// A static method
    StaticMethod(Arc<dyn Fn() + Send + Sync>),
    /// A property
    Property {
        getter: Option<Arc<dyn Fn() + Send + Sync>>,
        setter: Option<Arc<dyn Fn() + Send + Sync>>,
        deleter: Option<Arc<dyn Fn() + Send + Sync>>,
    },
    /// A data descriptor
    Data(Arc<dyn std::any::Any + Send + Sync>),
}

/// Python class instance
pub struct PyInstance {
    /// Object header
    pub header: PyObjectHeader,
    /// The class/type of this instance
    pub class: Arc<PyType>,
    /// Instance attributes (__dict__)
    pub dict: DashMap<String, PyValue>,
}

impl PyInstance {
    /// Create a new instance of a class
    pub fn new(class: Arc<PyType>) -> Self {
        Self {
            header: PyObjectHeader::new(TypeTag::Object, ObjectFlags::NONE),
            class,
            dict: DashMap::new(),
        }
    }
    
    /// Get an attribute from the instance
    pub fn get_attr(&self, name: &str) -> Option<PyValue> {
        // First check instance dict
        if let Some(value) = self.dict.get(name) {
            return Some(value.clone());
        }
        
        // Then check class and MRO
        self.class.get_attr_from_mro(name)
    }
    
    /// Set an attribute on the instance
    pub fn set_attr(&self, name: impl Into<String>, value: PyValue) {
        self.dict.insert(name.into(), value);
    }
    
    /// Delete an attribute from the instance
    pub fn del_attr(&self, name: &str) -> bool {
        self.dict.remove(name).is_some()
    }
    
    /// Check if instance has an attribute
    pub fn has_attr(&self, name: &str) -> bool {
        self.dict.contains_key(name) || self.class.get_attr_from_mro(name).is_some()
    }
    
    /// Get the class name
    pub fn class_name(&self) -> &str {
        &self.class.name
    }
}

impl PyType {
    /// Create a new type
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            header: PyObjectHeader::new(TypeTag::Type, ObjectFlags::NONE),
            qualname: name.clone(),
            name,
            module: None,
            bases: Vec::new(),
            mro: Vec::new(),
            dict: DashMap::new(),
            type_flags: TypeFlags::default(),
            slots: None,
            metaclass: None,
        }
    }
    
    /// Create a new type with bases
    pub fn with_bases(name: impl Into<String>, bases: Vec<Arc<PyType>>) -> Self {
        let mut ty = Self::new(name);
        ty.bases = bases.clone();
        ty.compute_mro();
        ty
    }
    
    /// Set the module name
    pub fn with_module(mut self, module: impl Into<String>) -> Self {
        self.module = Some(module.into());
        self
    }
    
    /// Set __slots__
    pub fn with_slots(mut self, slots: Vec<String>) -> Self {
        self.slots = Some(slots);
        self.type_flags.has_slots = true;
        self
    }
    
    /// Compute method resolution order using C3 linearization
    pub fn compute_mro(&mut self) {
        // C3 linearization algorithm
        // MRO = [C] + merge(MRO(B1), MRO(B2), ..., [B1, B2, ...])
        
        if self.bases.is_empty() {
            // No bases, MRO is just self (represented by empty vec since we don't have Arc<Self>)
            self.mro.clear();
            return;
        }
        
        // Collect base MROs
        let mut to_merge: Vec<Vec<Arc<PyType>>> = Vec::new();
        for base in &self.bases {
            let mut base_mro = vec![Arc::clone(base)];
            base_mro.extend(base.mro.iter().cloned());
            to_merge.push(base_mro);
        }
        
        // Add the list of bases
        to_merge.push(self.bases.clone());
        
        // Merge using C3
        self.mro = Self::c3_merge(to_merge);
    }
    
    /// C3 merge algorithm
    fn c3_merge(mut lists: Vec<Vec<Arc<PyType>>>) -> Vec<Arc<PyType>> {
        let mut result = Vec::new();
        
        loop {
            // Remove empty lists
            lists.retain(|l| !l.is_empty());
            
            if lists.is_empty() {
                break;
            }
            
            // Find a good head (not in tail of any list)
            let mut found = None;
            for list in &lists {
                let head = &list[0];
                let in_tail = lists.iter().any(|l| {
                    l.len() > 1 && l[1..].iter().any(|t| Arc::ptr_eq(t, head))
                });
                
                if !in_tail {
                    found = Some(Arc::clone(head));
                    break;
                }
            }
            
            match found {
                Some(head) => {
                    result.push(Arc::clone(&head));
                    // Remove head from all lists
                    for list in &mut lists {
                        if !list.is_empty() && Arc::ptr_eq(&list[0], &head) {
                            list.remove(0);
                        }
                    }
                }
                None => {
                    // Inconsistent MRO - this shouldn't happen with valid Python classes
                    break;
                }
            }
        }
        
        result
    }
    
    /// Check if this type is a subtype of another
    pub fn is_subtype(&self, other: &PyType) -> bool {
        if std::ptr::eq(self, other) {
            return true;
        }
        self.mro.iter().any(|t| std::ptr::eq(t.as_ref(), other))
    }
    
    /// Get an attribute from the type's MRO
    pub fn get_attr_from_mro(&self, name: &str) -> Option<PyValue> {
        // Check own dict first
        if let Some(value) = self.dict.get(name) {
            return Some(value.clone());
        }
        
        // Check MRO
        for base in &self.mro {
            if let Some(value) = base.dict.get(name) {
                return Some(value.clone());
            }
        }
        
        None
    }
    
    /// Get an attribute from the type (legacy method)
    pub fn get_attr(&self, name: &str) -> Option<PyTypeSlot> {
        // This is kept for backward compatibility
        None
    }
    
    /// Set an attribute on the type
    pub fn set_attr(&self, name: impl Into<String>, value: PyValue) {
        self.dict.insert(name.into(), value);
    }
    
    /// Create an instance of this type
    pub fn create_instance(self: &Arc<Self>) -> PyInstance {
        PyInstance::new(Arc::clone(self))
    }
}

/// Super object for super() calls
pub struct PySuper {
    /// The type to start searching from
    pub type_: Arc<PyType>,
    /// The object (instance) to bind to
    pub obj: Option<Arc<PyInstance>>,
    /// The type of the object
    pub obj_type: Option<Arc<PyType>>,
}

impl PySuper {
    /// Create a new super object
    pub fn new(type_: Arc<PyType>, obj: Option<Arc<PyInstance>>) -> Self {
        let obj_type = obj.as_ref().map(|o| Arc::clone(&o.class));
        Self { type_, obj, obj_type }
    }
    
    /// Get an attribute via super
    /// super(type_, obj) searches the MRO of obj's type, starting AFTER type_
    pub fn get_attr(&self, name: &str) -> Option<PyValue> {
        let obj_type = self.obj_type.as_ref()?;
        
        // The MRO of obj_type doesn't include obj_type itself in our implementation
        // So we need to handle this specially
        
        // If type_ is the same as obj_type, search in the MRO (which are the bases)
        if Arc::ptr_eq(&self.type_, obj_type) {
            // Search in the MRO (bases)
            for base in &obj_type.mro {
                if let Some(value) = base.dict.get(name) {
                    return Some(value.clone());
                }
            }
            return None;
        }
        
        // Otherwise, find type_ in the MRO and search after it
        let mut found = false;
        for base in &obj_type.mro {
            if found {
                if let Some(value) = base.dict.get(name) {
                    return Some(value.clone());
                }
            }
            if Arc::ptr_eq(base, &self.type_) {
                found = true;
            }
        }
        
        None
    }
}

/// Built-in type singletons
pub mod builtin_types {
    use super::*;
    use std::sync::OnceLock;
    
    static TYPE_NONE: OnceLock<Arc<PyType>> = OnceLock::new();
    static TYPE_BOOL: OnceLock<Arc<PyType>> = OnceLock::new();
    static TYPE_INT: OnceLock<Arc<PyType>> = OnceLock::new();
    static TYPE_FLOAT: OnceLock<Arc<PyType>> = OnceLock::new();
    static TYPE_STR: OnceLock<Arc<PyType>> = OnceLock::new();
    static TYPE_LIST: OnceLock<Arc<PyType>> = OnceLock::new();
    static TYPE_TUPLE: OnceLock<Arc<PyType>> = OnceLock::new();
    static TYPE_DICT: OnceLock<Arc<PyType>> = OnceLock::new();
    
    pub fn none_type() -> Arc<PyType> {
        TYPE_NONE.get_or_init(|| Arc::new(PyType::new("NoneType"))).clone()
    }
    
    pub fn bool_type() -> Arc<PyType> {
        TYPE_BOOL.get_or_init(|| Arc::new(PyType::new("bool"))).clone()
    }
    
    pub fn int_type() -> Arc<PyType> {
        TYPE_INT.get_or_init(|| Arc::new(PyType::new("int"))).clone()
    }
    
    pub fn float_type() -> Arc<PyType> {
        TYPE_FLOAT.get_or_init(|| Arc::new(PyType::new("float"))).clone()
    }
    
    pub fn str_type() -> Arc<PyType> {
        TYPE_STR.get_or_init(|| Arc::new(PyType::new("str"))).clone()
    }
    
    pub fn list_type() -> Arc<PyType> {
        TYPE_LIST.get_or_init(|| Arc::new(PyType::new("list"))).clone()
    }
    
    pub fn tuple_type() -> Arc<PyType> {
        TYPE_TUPLE.get_or_init(|| Arc::new(PyType::new("tuple"))).clone()
    }
    
    pub fn dict_type() -> Arc<PyType> {
        TYPE_DICT.get_or_init(|| Arc::new(PyType::new("dict"))).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_type_creation() {
        let ty = PyType::new("MyClass");
        assert_eq!(ty.name, "MyClass");
        assert_eq!(ty.header.type_tag(), TypeTag::Type);
    }
    
    #[test]
    fn test_builtin_types() {
        let int_type = builtin_types::int_type();
        assert_eq!(int_type.name, "int");
        
        let str_type = builtin_types::str_type();
        assert_eq!(str_type.name, "str");
    }
    
    #[test]
    fn test_instance_creation() {
        let class = Arc::new(PyType::new("MyClass"));
        let instance = class.create_instance();
        
        assert_eq!(instance.class_name(), "MyClass");
    }
    
    #[test]
    fn test_instance_attributes() {
        let class = Arc::new(PyType::new("MyClass"));
        let instance = PyInstance::new(Arc::clone(&class));
        
        instance.set_attr("x", PyValue::Int(42));
        
        let value = instance.get_attr("x").unwrap();
        if let PyValue::Int(v) = value {
            assert_eq!(v, 42);
        } else {
            panic!("Expected Int");
        }
    }
    
    #[test]
    fn test_class_attribute_inheritance() {
        let class = Arc::new(PyType::new("MyClass"));
        class.set_attr("class_var", PyValue::Int(100));
        
        let instance = PyInstance::new(Arc::clone(&class));
        
        // Instance should see class attribute
        let value = instance.get_attr("class_var").unwrap();
        if let PyValue::Int(v) = value {
            assert_eq!(v, 100);
        } else {
            panic!("Expected Int");
        }
    }
    
    #[test]
    fn test_mro_simple() {
        let base = Arc::new(PyType::new("Base"));
        let derived = PyType::with_bases("Derived", vec![Arc::clone(&base)]);
        
        assert_eq!(derived.mro.len(), 1);
        assert!(Arc::ptr_eq(&derived.mro[0], &base));
    }
    
    #[test]
    fn test_mro_diamond() {
        // Diamond inheritance: D -> B, C -> A
        let a = Arc::new(PyType::new("A"));
        let b = Arc::new(PyType::with_bases("B", vec![Arc::clone(&a)]));
        let c = Arc::new(PyType::with_bases("C", vec![Arc::clone(&a)]));
        let d = PyType::with_bases("D", vec![Arc::clone(&b), Arc::clone(&c)]);
        
        // MRO should be: D, B, C, A (C3 linearization)
        assert_eq!(d.mro.len(), 3); // B, C, A (D is implicit)
        assert!(Arc::ptr_eq(&d.mro[0], &b));
        assert!(Arc::ptr_eq(&d.mro[1], &c));
        assert!(Arc::ptr_eq(&d.mro[2], &a));
    }
    
    #[test]
    fn test_is_subtype() {
        let base = Arc::new(PyType::new("Base"));
        let derived = Arc::new(PyType::with_bases("Derived", vec![Arc::clone(&base)]));
        
        assert!(derived.is_subtype(&base));
        assert!(!base.is_subtype(&derived));
    }
    
    #[test]
    fn test_super_resolution() {
        let base = Arc::new(PyType::new("Base"));
        base.set_attr("method", PyValue::Str(Arc::from("base_method")));
        
        let derived = Arc::new(PyType::with_bases("Derived", vec![Arc::clone(&base)]));
        derived.set_attr("method", PyValue::Str(Arc::from("derived_method")));
        
        let instance = Arc::new(PyInstance::new(Arc::clone(&derived)));
        
        // super(Derived, instance) should find base's method
        // because it searches AFTER Derived in the MRO
        let super_obj = PySuper::new(Arc::clone(&derived), Some(Arc::clone(&instance)));
        let value = super_obj.get_attr("method").unwrap();
        
        if let PyValue::Str(s) = value {
            assert_eq!(&*s, "base_method");
        } else {
            panic!("Expected Str");
        }
    }
}
