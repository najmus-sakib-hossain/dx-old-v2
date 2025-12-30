//! Object cleanup and finalization
//!
//! This module implements the cleanup mechanism that calls __del__ when objects
//! are deallocated due to reference count reaching zero.

use crate::pylist::PyValue;
use crate::types::{PyInstance, PyType};
use std::sync::Arc;

/// Cleanup manager for handling object finalization
pub struct CleanupManager;

impl CleanupManager {
    /// Call __del__ on an object if it has one
    pub fn finalize_object(obj: &PyValue) -> Result<(), String> {
        match obj {
            PyValue::Instance(instance) => {
                Self::finalize_instance(instance)
            }
            PyValue::Type(type_obj) => {
                Self::finalize_type(type_obj)
            }
            _ => {
                // Other types don't have __del__ methods
                Ok(())
            }
        }
    }

    /// Finalize a class instance by calling its __del__ method
    fn finalize_instance(instance: &Arc<PyInstance>) -> Result<(), String> {
        // Check if the instance's class has a __del__ method
        if let Some(_del_method) = instance.class.get_del() {
            // In a full implementation, we would:
            // 1. Call the __del__ method with the instance as self
            // 2. Handle any exceptions raised by __del__ (they should be ignored/logged)
            // 3. Ensure __del__ is only called once per object
            
            // For now, we'll just log that __del__ would be called
            println!("DEBUG: Would call __del__ on instance of {}", instance.class.name);
            
            // TODO: Implement actual method calling when we have full callable support
            // This would involve:
            // - Creating a bound method with the instance
            // - Calling the method with no arguments
            // - Catching and logging any exceptions (don't propagate them)
        }
        Ok(())
    }

    /// Finalize a type object (rarely has __del__, but possible)
    fn finalize_type(type_obj: &Arc<PyType>) -> Result<(), String> {
        // Types can have __del__ methods too (though rare)
        if let Some(_del_method) = type_obj.get_del() {
            println!("DEBUG: Would call __del__ on type {}", type_obj.name);
            // TODO: Implement actual method calling
        }
        Ok(())
    }

    /// Check if an object has a __del__ method
    pub fn has_finalizer(obj: &PyValue) -> bool {
        match obj {
            PyValue::Instance(instance) => {
                instance.class.get_del().is_some()
            }
            PyValue::Type(type_obj) => {
                type_obj.get_del().is_some()
            }
            _ => false,
        }
    }

    /// Mark an object as finalized to prevent double finalization
    pub fn mark_finalized(_obj: &PyValue) {
        // TODO: Implement finalization tracking
        // This would involve setting a flag in the object header
        // to ensure __del__ is only called once
    }

    /// Check if an object has already been finalized
    pub fn is_finalized(_obj: &PyValue) -> bool {
        // TODO: Implement finalization tracking
        false
    }
}

/// Trait for objects that can be finalized
pub trait Finalizable {
    /// Finalize this object (call __del__ if present)
    fn finalize(&self) -> Result<(), String>;
    
    /// Check if this object has a finalizer
    fn has_finalizer(&self) -> bool;
}

impl Finalizable for PyValue {
    fn finalize(&self) -> Result<(), String> {
        CleanupManager::finalize_object(self)
    }
    
    fn has_finalizer(&self) -> bool {
        CleanupManager::has_finalizer(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{PyInstance, PyType};
    use std::sync::Arc;

    #[test]
    fn test_finalize_instance_without_del() {
        let class = Arc::new(PyType::new("TestClass"));
        let instance = Arc::new(PyInstance::new(class));
        let obj = PyValue::Instance(instance);
        
        // Should succeed without calling anything
        assert!(CleanupManager::finalize_object(&obj).is_ok());
        assert!(!CleanupManager::has_finalizer(&obj));
    }

    #[test]
    fn test_finalize_instance_with_del() {
        let class = PyType::new("TestClassWithDel");
        
        // Add a __del__ method (placeholder)
        class.set_attr("__del__", PyValue::Str(Arc::from("__del__ method")));
        let class = Arc::new(class);
        
        let instance = Arc::new(PyInstance::new(class));
        let obj = PyValue::Instance(instance);
        
        // Should detect the __del__ method
        assert!(CleanupManager::has_finalizer(&obj));
        assert!(CleanupManager::finalize_object(&obj).is_ok());
    }

    #[test]
    fn test_finalize_non_instance() {
        let obj = PyValue::Int(42);
        
        // Should succeed without doing anything
        assert!(CleanupManager::finalize_object(&obj).is_ok());
        assert!(!CleanupManager::has_finalizer(&obj));
    }

    #[test]
    fn test_finalizable_trait() {
        let class = Arc::new(PyType::new("TestClass"));
        let instance = Arc::new(PyInstance::new(class));
        let obj = PyValue::Instance(instance);
        
        assert!(!obj.has_finalizer());
        assert!(obj.finalize().is_ok());
    }
}