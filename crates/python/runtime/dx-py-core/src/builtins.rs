//! Built-in functions for DX-Py runtime

use crate::pyfunction::PyBuiltinFunction;
use crate::pylist::PyValue;
use crate::{RuntimeError, RuntimeResult};
use std::sync::Arc;

/// Create the print builtin
pub fn builtin_print() -> PyBuiltinFunction {
    PyBuiltinFunction::new("print", |args| {
        let output: Vec<String> = args.iter().map(format_value).collect();
        println!("{}", output.join(" "));
        Ok(PyValue::None)
    })
}

/// Create the len builtin
pub fn builtin_len() -> PyBuiltinFunction {
    PyBuiltinFunction::new("len", |args| match args.first() {
        Some(PyValue::Str(s)) => Ok(PyValue::Int(s.chars().count() as i64)),
        Some(PyValue::List(l)) => Ok(PyValue::Int(l.len() as i64)),
        Some(PyValue::Tuple(t)) => Ok(PyValue::Int(t.len() as i64)),
        Some(PyValue::Dict(d)) => Ok(PyValue::Int(d.len() as i64)),
        Some(v) => Err(RuntimeError::type_error("sized", v.type_name())),
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the type builtin
pub fn builtin_type() -> PyBuiltinFunction {
    PyBuiltinFunction::new("type", |args| match args.first() {
        Some(v) => Ok(PyValue::Str(Arc::from(v.type_name()))),
        None => Err(RuntimeError::type_error("1 or 3 arguments", "0 arguments")),
    })
}

/// Create the int builtin
pub fn builtin_int() -> PyBuiltinFunction {
    PyBuiltinFunction::new("int", |args| match args.first() {
        Some(PyValue::Int(i)) => Ok(PyValue::Int(*i)),
        Some(PyValue::Float(f)) => Ok(PyValue::Int(*f as i64)),
        Some(PyValue::Bool(b)) => Ok(PyValue::Int(*b as i64)),
        Some(PyValue::Str(s)) => s
            .parse::<i64>()
            .map(PyValue::Int)
            .map_err(|_| RuntimeError::value_error(format!("invalid literal for int(): '{}'", s))),
        Some(v) => Err(RuntimeError::type_error("string or number", v.type_name())),
        None => Ok(PyValue::Int(0)),
    })
}

/// Create the float builtin
pub fn builtin_float() -> PyBuiltinFunction {
    PyBuiltinFunction::new("float", |args| match args.first() {
        Some(PyValue::Float(f)) => Ok(PyValue::Float(*f)),
        Some(PyValue::Int(i)) => Ok(PyValue::Float(*i as f64)),
        Some(PyValue::Bool(b)) => Ok(PyValue::Float(*b as i64 as f64)),
        Some(PyValue::Str(s)) => s.parse::<f64>().map(PyValue::Float).map_err(|_| {
            RuntimeError::value_error(format!("could not convert string to float: '{}'", s))
        }),
        Some(v) => Err(RuntimeError::type_error("string or number", v.type_name())),
        None => Ok(PyValue::Float(0.0)),
    })
}

/// Create the str builtin
pub fn builtin_str() -> PyBuiltinFunction {
    PyBuiltinFunction::new("str", |args| match args.first() {
        Some(v) => Ok(PyValue::Str(Arc::from(format_value(v)))),
        None => Ok(PyValue::Str(Arc::from(""))),
    })
}

/// Create the bool builtin
pub fn builtin_bool() -> PyBuiltinFunction {
    PyBuiltinFunction::new("bool", |args| match args.first() {
        Some(v) => Ok(PyValue::Bool(v.to_bool())),
        None => Ok(PyValue::Bool(false)),
    })
}

/// Create the abs builtin
pub fn builtin_abs() -> PyBuiltinFunction {
    PyBuiltinFunction::new("abs", |args| match args.first() {
        Some(PyValue::Int(i)) => Ok(PyValue::Int(i.abs())),
        Some(PyValue::Float(f)) => Ok(PyValue::Float(f.abs())),
        Some(v) => Err(RuntimeError::type_error("number", v.type_name())),
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the min builtin
pub fn builtin_min() -> PyBuiltinFunction {
    PyBuiltinFunction::new("min", |args| {
        if args.is_empty() {
            return Err(RuntimeError::type_error("at least 1 argument", "0 arguments"));
        }

        let mut min_val = args[0].clone();
        for arg in &args[1..] {
            if compare_values(arg, &min_val)? < 0 {
                min_val = arg.clone();
            }
        }
        Ok(min_val)
    })
}

/// Create the max builtin
pub fn builtin_max() -> PyBuiltinFunction {
    PyBuiltinFunction::new("max", |args| {
        if args.is_empty() {
            return Err(RuntimeError::type_error("at least 1 argument", "0 arguments"));
        }

        let mut max_val = args[0].clone();
        for arg in &args[1..] {
            if compare_values(arg, &max_val)? > 0 {
                max_val = arg.clone();
            }
        }
        Ok(max_val)
    })
}

/// Create the sum builtin
pub fn builtin_sum() -> PyBuiltinFunction {
    PyBuiltinFunction::new("sum", |args| match args.first() {
        Some(PyValue::List(list)) => {
            let mut total: i64 = 0;
            for item in list.to_vec() {
                match item {
                    PyValue::Int(i) => total += i,
                    _ => return Err(RuntimeError::type_error("number", item.type_name())),
                }
            }
            Ok(PyValue::Int(total))
        }
        _ => Err(RuntimeError::type_error("iterable", "non-iterable")),
    })
}

/// Create the range builtin (returns a list for simplicity)
pub fn builtin_range() -> PyBuiltinFunction {
    PyBuiltinFunction::new("range", |args| {
        let (start, stop, step) = match args.len() {
            1 => match &args[0] {
                PyValue::Int(stop) => (0, *stop, 1),
                _ => return Err(RuntimeError::type_error("int", args[0].type_name())),
            },
            2 => match (&args[0], &args[1]) {
                (PyValue::Int(start), PyValue::Int(stop)) => (*start, *stop, 1),
                _ => return Err(RuntimeError::type_error("int", "non-int")),
            },
            3 => match (&args[0], &args[1], &args[2]) {
                (PyValue::Int(start), PyValue::Int(stop), PyValue::Int(step)) => {
                    if *step == 0 {
                        return Err(RuntimeError::value_error("range() step cannot be zero"));
                    }
                    (*start, *stop, *step)
                }
                _ => return Err(RuntimeError::type_error("int", "non-int")),
            },
            _ => {
                return Err(RuntimeError::type_error(
                    "at most 3 arguments",
                    format!("{} arguments", args.len()),
                ))
            }
        };

        let mut result = Vec::new();
        let mut i = start;
        if step > 0 {
            while i < stop {
                result.push(PyValue::Int(i));
                i += step;
            }
        } else {
            while i > stop {
                result.push(PyValue::Int(i));
                i += step;
            }
        }

        Ok(PyValue::List(Arc::new(crate::PyList::from_values(result))))
    })
}

/// Format a value for display
fn format_value(value: &PyValue) -> String {
    match value {
        PyValue::None => "None".to_string(),
        PyValue::Bool(b) => if *b { "True" } else { "False" }.to_string(),
        PyValue::Int(i) => i.to_string(),
        PyValue::Float(f) => format!("{}", f),
        PyValue::Str(s) => s.to_string(),
        PyValue::List(l) => {
            let items: Vec<String> = l.to_vec().iter().map(repr_value).collect();
            format!("[{}]", items.join(", "))
        }
        PyValue::Tuple(t) => {
            let items: Vec<String> = t.to_vec().iter().map(repr_value).collect();
            if items.len() == 1 {
                format!("({},)", items[0])
            } else {
                format!("({})", items.join(", "))
            }
        }
        PyValue::Dict(d) => {
            let items: Vec<String> = d
                .items()
                .iter()
                .map(|(k, v)| format!("{}: {}", format!("{:?}", k), repr_value(v)))
                .collect();
            format!("{{{}}}", items.join(", "))
        }
        PyValue::Exception(e) => format!("{}: {}", e.exc_type, e.message),
    }
}

/// Repr a value (with quotes for strings)
fn repr_value(value: &PyValue) -> String {
    match value {
        PyValue::Str(s) => format!("'{}'", s),
        _ => format_value(value),
    }
}

/// Compare two values, returns -1, 0, or 1
fn compare_values(a: &PyValue, b: &PyValue) -> RuntimeResult<i32> {
    match (a, b) {
        (PyValue::Int(x), PyValue::Int(y)) => Ok(x.cmp(y) as i32),
        (PyValue::Float(x), PyValue::Float(y)) => {
            Ok(x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal) as i32)
        }
        (PyValue::Int(x), PyValue::Float(y)) => {
            Ok((*x as f64).partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal) as i32)
        }
        (PyValue::Float(x), PyValue::Int(y)) => {
            Ok(x.partial_cmp(&(*y as f64)).unwrap_or(std::cmp::Ordering::Equal) as i32)
        }
        (PyValue::Str(x), PyValue::Str(y)) => Ok(x.cmp(y) as i32),
        _ => Err(RuntimeError::type_error(a.type_name(), b.type_name())),
    }
}

// ===== Type Constructors (Task 7.1) =====

/// Create the list builtin
pub fn builtin_list() -> PyBuiltinFunction {
    PyBuiltinFunction::new("list", |args| match args.first() {
        Some(PyValue::List(l)) => Ok(PyValue::List(Arc::clone(l))),
        Some(PyValue::Tuple(t)) => Ok(PyValue::List(Arc::new(crate::PyList::from_values(t.to_vec())))),
        Some(PyValue::Str(s)) => {
            let chars: Vec<PyValue> = s.chars().map(|c| PyValue::Str(Arc::from(c.to_string()))).collect();
            Ok(PyValue::List(Arc::new(crate::PyList::from_values(chars))))
        }
        Some(v) => Err(RuntimeError::type_error("iterable", v.type_name())),
        None => Ok(PyValue::List(Arc::new(crate::PyList::new()))),
    })
}

/// Create the dict builtin
pub fn builtin_dict() -> PyBuiltinFunction {
    PyBuiltinFunction::new("dict", |args| match args.first() {
        Some(PyValue::Dict(d)) => Ok(PyValue::Dict(Arc::clone(d))),
        Some(v) => Err(RuntimeError::type_error("mapping or iterable", v.type_name())),
        None => Ok(PyValue::Dict(Arc::new(crate::PyDict::new()))),
    })
}

/// Create the set builtin (returns a list for now since we don't have PySet)
pub fn builtin_set() -> PyBuiltinFunction {
    PyBuiltinFunction::new("set", |args| match args.first() {
        Some(PyValue::List(l)) => {
            // Deduplicate - simplified version
            let mut seen = std::collections::HashSet::new();
            let mut result = Vec::new();
            for item in l.to_vec() {
                let key = format!("{:?}", item);
                if !seen.contains(&key) {
                    seen.insert(key);
                    result.push(item);
                }
            }
            Ok(PyValue::List(Arc::new(crate::PyList::from_values(result))))
        }
        Some(PyValue::Str(s)) => {
            let mut seen = std::collections::HashSet::new();
            let mut result = Vec::new();
            for c in s.chars() {
                if !seen.contains(&c) {
                    seen.insert(c);
                    result.push(PyValue::Str(Arc::from(c.to_string())));
                }
            }
            Ok(PyValue::List(Arc::new(crate::PyList::from_values(result))))
        }
        Some(v) => Err(RuntimeError::type_error("iterable", v.type_name())),
        None => Ok(PyValue::List(Arc::new(crate::PyList::new()))),
    })
}

/// Create the tuple builtin
pub fn builtin_tuple() -> PyBuiltinFunction {
    PyBuiltinFunction::new("tuple", |args| match args.first() {
        Some(PyValue::Tuple(t)) => Ok(PyValue::Tuple(Arc::clone(t))),
        Some(PyValue::List(l)) => Ok(PyValue::Tuple(Arc::new(crate::PyTuple::from_values(l.to_vec())))),
        Some(PyValue::Str(s)) => {
            let chars: Vec<PyValue> = s.chars().map(|c| PyValue::Str(Arc::from(c.to_string()))).collect();
            Ok(PyValue::Tuple(Arc::new(crate::PyTuple::from_values(chars))))
        }
        Some(v) => Err(RuntimeError::type_error("iterable", v.type_name())),
        None => Ok(PyValue::Tuple(Arc::new(crate::PyTuple::empty()))),
    })
}

/// Create the bytes builtin
pub fn builtin_bytes() -> PyBuiltinFunction {
    PyBuiltinFunction::new("bytes", |args| match args.first() {
        Some(PyValue::Str(s)) => {
            // Convert string to list of byte values
            let bytes: Vec<PyValue> = s.as_bytes().iter().map(|b| PyValue::Int(*b as i64)).collect();
            Ok(PyValue::List(Arc::new(crate::PyList::from_values(bytes))))
        }
        Some(PyValue::Int(n)) => {
            // Create n zero bytes
            let bytes: Vec<PyValue> = (0..*n).map(|_| PyValue::Int(0)).collect();
            Ok(PyValue::List(Arc::new(crate::PyList::from_values(bytes))))
        }
        Some(PyValue::List(l)) => {
            // Validate all items are bytes (0-255)
            for item in l.to_vec() {
                match item {
                    PyValue::Int(i) if (0..=255).contains(&i) => {}
                    _ => return Err(RuntimeError::value_error("bytes must be in range(0, 256)")),
                }
            }
            Ok(PyValue::List(Arc::clone(l)))
        }
        Some(v) => Err(RuntimeError::type_error("string, int, or iterable", v.type_name())),
        None => Ok(PyValue::List(Arc::new(crate::PyList::new()))),
    })
}

/// Create the object builtin
pub fn builtin_object() -> PyBuiltinFunction {
    PyBuiltinFunction::new("object", |_args| {
        // Return a simple object representation
        Ok(PyValue::None) // Placeholder - real implementation would create an object
    })
}

// ===== Iteration Functions (Task 7.2) =====

/// Create the enumerate builtin
pub fn builtin_enumerate() -> PyBuiltinFunction {
    PyBuiltinFunction::new("enumerate", |args| {
        let iterable = match args.first() {
            Some(PyValue::List(l)) => l.to_vec(),
            Some(PyValue::Tuple(t)) => t.to_vec(),
            Some(PyValue::Str(s)) => s.chars().map(|c| PyValue::Str(Arc::from(c.to_string()))).collect(),
            Some(v) => return Err(RuntimeError::type_error("iterable", v.type_name())),
            None => return Err(RuntimeError::type_error("1 argument", "0 arguments")),
        };

        let start = match args.get(1) {
            Some(PyValue::Int(i)) => *i,
            Some(v) => return Err(RuntimeError::type_error("int", v.type_name())),
            None => 0,
        };

        let result: Vec<PyValue> = iterable
            .into_iter()
            .enumerate()
            .map(|(i, v)| {
                PyValue::Tuple(Arc::new(crate::PyTuple::from_values(vec![
                    PyValue::Int(start + i as i64),
                    v,
                ])))
            })
            .collect();

        Ok(PyValue::List(Arc::new(crate::PyList::from_values(result))))
    })
}

/// Create the zip builtin
pub fn builtin_zip() -> PyBuiltinFunction {
    PyBuiltinFunction::new("zip", |args| {
        if args.is_empty() {
            return Ok(PyValue::List(Arc::new(crate::PyList::new())));
        }

        // Convert all arguments to vectors
        let iterables: RuntimeResult<Vec<Vec<PyValue>>> = args
            .iter()
            .map(|arg| match arg {
                PyValue::List(l) => Ok(l.to_vec()),
                PyValue::Tuple(t) => Ok(t.to_vec()),
                PyValue::Str(s) => Ok(s.chars().map(|c| PyValue::Str(Arc::from(c.to_string()))).collect()),
                v => Err(RuntimeError::type_error("iterable", v.type_name())),
            })
            .collect();
        let iterables = iterables?;

        // Find minimum length
        let min_len = iterables.iter().map(|v| v.len()).min().unwrap_or(0);

        // Create tuples
        let result: Vec<PyValue> = (0..min_len)
            .map(|i| {
                let tuple_items: Vec<PyValue> = iterables.iter().map(|v| v[i].clone()).collect();
                PyValue::Tuple(Arc::new(crate::PyTuple::from_values(tuple_items)))
            })
            .collect();

        Ok(PyValue::List(Arc::new(crate::PyList::from_values(result))))
    })
}

/// Create the map builtin (simplified - returns list)
pub fn builtin_map() -> PyBuiltinFunction {
    PyBuiltinFunction::new("map", |_args| {
        // Map requires callable support - return placeholder
        Err(RuntimeError::type_error("callable", "map requires callable support"))
    })
}

/// Create the filter builtin (simplified - returns list)
pub fn builtin_filter() -> PyBuiltinFunction {
    PyBuiltinFunction::new("filter", |_args| {
        // Filter requires callable support - return placeholder
        Err(RuntimeError::type_error("callable", "filter requires callable support"))
    })
}

/// Create the sorted builtin
pub fn builtin_sorted() -> PyBuiltinFunction {
    PyBuiltinFunction::new("sorted", |args| {
        let iterable = match args.first() {
            Some(PyValue::List(l)) => l.to_vec(),
            Some(PyValue::Tuple(t)) => t.to_vec(),
            Some(v) => return Err(RuntimeError::type_error("iterable", v.type_name())),
            None => return Err(RuntimeError::type_error("1 argument", "0 arguments")),
        };

        let mut result = iterable;
        result.sort_by(|a, b| {
            match compare_values(a, b) {
                Ok(c) if c < 0 => std::cmp::Ordering::Less,
                Ok(c) if c > 0 => std::cmp::Ordering::Greater,
                _ => std::cmp::Ordering::Equal,
            }
        });

        Ok(PyValue::List(Arc::new(crate::PyList::from_values(result))))
    })
}

/// Create the reversed builtin
pub fn builtin_reversed() -> PyBuiltinFunction {
    PyBuiltinFunction::new("reversed", |args| {
        let iterable = match args.first() {
            Some(PyValue::List(l)) => l.to_vec(),
            Some(PyValue::Tuple(t)) => t.to_vec(),
            Some(PyValue::Str(s)) => s.chars().map(|c| PyValue::Str(Arc::from(c.to_string()))).collect(),
            Some(v) => return Err(RuntimeError::type_error("sequence", v.type_name())),
            None => return Err(RuntimeError::type_error("1 argument", "0 arguments")),
        };

        let mut result = iterable;
        result.reverse();

        Ok(PyValue::List(Arc::new(crate::PyList::from_values(result))))
    })
}

/// Create the iter builtin
pub fn builtin_iter() -> PyBuiltinFunction {
    PyBuiltinFunction::new("iter", |args| match args.first() {
        Some(PyValue::List(l)) => Ok(PyValue::List(Arc::clone(l))),
        Some(PyValue::Tuple(t)) => Ok(PyValue::List(Arc::new(crate::PyList::from_values(t.to_vec())))),
        Some(PyValue::Str(s)) => {
            let chars: Vec<PyValue> = s.chars().map(|c| PyValue::Str(Arc::from(c.to_string()))).collect();
            Ok(PyValue::List(Arc::new(crate::PyList::from_values(chars))))
        }
        Some(v) => Err(RuntimeError::type_error("iterable", v.type_name())),
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the next builtin
pub fn builtin_next() -> PyBuiltinFunction {
    PyBuiltinFunction::new("next", |args| {
        // Simplified - just returns first element or default
        match args.first() {
            Some(PyValue::List(l)) => {
                let items = l.to_vec();
                if !items.is_empty() {
                    Ok(items[0].clone())
                } else {
                    match args.get(1) {
                        Some(default) => Ok(default.clone()),
                        None => Err(RuntimeError::internal_error("StopIteration")),
                    }
                }
            }
            Some(v) => Err(RuntimeError::type_error("iterator", v.type_name())),
            None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
        }
    })
}

/// Create the all builtin
pub fn builtin_all() -> PyBuiltinFunction {
    PyBuiltinFunction::new("all", |args| {
        let iterable = match args.first() {
            Some(PyValue::List(l)) => l.to_vec(),
            Some(PyValue::Tuple(t)) => t.to_vec(),
            Some(v) => return Err(RuntimeError::type_error("iterable", v.type_name())),
            None => return Err(RuntimeError::type_error("1 argument", "0 arguments")),
        };

        for item in iterable {
            if !item.to_bool() {
                return Ok(PyValue::Bool(false));
            }
        }
        Ok(PyValue::Bool(true))
    })
}

/// Create the any builtin
pub fn builtin_any() -> PyBuiltinFunction {
    PyBuiltinFunction::new("any", |args| {
        let iterable = match args.first() {
            Some(PyValue::List(l)) => l.to_vec(),
            Some(PyValue::Tuple(t)) => t.to_vec(),
            Some(v) => return Err(RuntimeError::type_error("iterable", v.type_name())),
            None => return Err(RuntimeError::type_error("1 argument", "0 arguments")),
        };

        for item in iterable {
            if item.to_bool() {
                return Ok(PyValue::Bool(true));
            }
        }
        Ok(PyValue::Bool(false))
    })
}

// ===== Introspection Functions (Task 7.4) =====

/// Create the isinstance builtin
pub fn builtin_isinstance() -> PyBuiltinFunction {
    PyBuiltinFunction::new("isinstance", |args| {
        if args.len() < 2 {
            return Err(RuntimeError::type_error("2 arguments", format!("{} arguments", args.len())));
        }

        let obj = &args[0];
        let type_name = match &args[1] {
            PyValue::Str(s) => s.as_ref(),
            _ => return Err(RuntimeError::type_error("type", args[1].type_name())),
        };

        let is_instance = obj.type_name() == type_name;
        Ok(PyValue::Bool(is_instance))
    })
}

/// Create the hasattr builtin
pub fn builtin_hasattr() -> PyBuiltinFunction {
    PyBuiltinFunction::new("hasattr", |args| {
        if args.len() < 2 {
            return Err(RuntimeError::type_error("2 arguments", format!("{} arguments", args.len())));
        }
        // Simplified - always returns False for now
        Ok(PyValue::Bool(false))
    })
}

/// Create the getattr builtin
pub fn builtin_getattr() -> PyBuiltinFunction {
    PyBuiltinFunction::new("getattr", |args| {
        if args.len() < 2 {
            return Err(RuntimeError::type_error("2-3 arguments", format!("{} arguments", args.len())));
        }
        // Return default if provided, otherwise error
        match args.get(2) {
            Some(default) => Ok(default.clone()),
            None => Err(RuntimeError::attribute_error("object", "attribute")),
        }
    })
}

/// Create the callable builtin
pub fn builtin_callable() -> PyBuiltinFunction {
    PyBuiltinFunction::new("callable", |args| match args.first() {
        Some(_) => Ok(PyValue::Bool(false)), // Simplified - would check for __call__
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the id builtin
pub fn builtin_id() -> PyBuiltinFunction {
    PyBuiltinFunction::new("id", |args| match args.first() {
        Some(v) => {
            // Return a hash-like value based on the value
            let id = match v {
                PyValue::Int(i) => *i as u64,
                PyValue::Float(f) => f.to_bits(),
                PyValue::Str(s) => {
                    use std::hash::{Hash, Hasher};
                    let mut hasher = std::collections::hash_map::DefaultHasher::new();
                    s.hash(&mut hasher);
                    hasher.finish()
                }
                _ => 0,
            };
            Ok(PyValue::Int(id as i64))
        }
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the hash builtin
pub fn builtin_hash() -> PyBuiltinFunction {
    PyBuiltinFunction::new("hash", |args| match args.first() {
        Some(PyValue::Int(i)) => Ok(PyValue::Int(*i)),
        Some(PyValue::Str(s)) => {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            s.hash(&mut hasher);
            Ok(PyValue::Int(hasher.finish() as i64))
        }
        Some(PyValue::Bool(b)) => Ok(PyValue::Int(*b as i64)),
        Some(PyValue::None) => Ok(PyValue::Int(0)),
        Some(v) => Err(RuntimeError::type_error("hashable", v.type_name())),
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the repr builtin
pub fn builtin_repr() -> PyBuiltinFunction {
    PyBuiltinFunction::new("repr", |args| match args.first() {
        Some(v) => Ok(PyValue::Str(Arc::from(repr_value(v)))),
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the ord builtin
pub fn builtin_ord() -> PyBuiltinFunction {
    PyBuiltinFunction::new("ord", |args| match args.first() {
        Some(PyValue::Str(s)) => {
            let chars: Vec<char> = s.chars().collect();
            if chars.len() != 1 {
                return Err(RuntimeError::type_error("string of length 1", format!("string of length {}", chars.len())));
            }
            Ok(PyValue::Int(chars[0] as i64))
        }
        Some(v) => Err(RuntimeError::type_error("string", v.type_name())),
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the chr builtin
pub fn builtin_chr() -> PyBuiltinFunction {
    PyBuiltinFunction::new("chr", |args| match args.first() {
        Some(PyValue::Int(i)) => {
            if *i < 0 || *i > 0x10FFFF {
                return Err(RuntimeError::value_error(format!("chr() arg not in range(0x110000)")));
            }
            match char::from_u32(*i as u32) {
                Some(c) => Ok(PyValue::Str(Arc::from(c.to_string()))),
                None => Err(RuntimeError::value_error("invalid Unicode code point")),
            }
        }
        Some(v) => Err(RuntimeError::type_error("int", v.type_name())),
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the hex builtin
pub fn builtin_hex() -> PyBuiltinFunction {
    PyBuiltinFunction::new("hex", |args| match args.first() {
        Some(PyValue::Int(i)) => {
            if *i < 0 {
                Ok(PyValue::Str(Arc::from(format!("-0x{:x}", -i))))
            } else {
                Ok(PyValue::Str(Arc::from(format!("0x{:x}", i))))
            }
        }
        Some(v) => Err(RuntimeError::type_error("int", v.type_name())),
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the bin builtin
pub fn builtin_bin() -> PyBuiltinFunction {
    PyBuiltinFunction::new("bin", |args| match args.first() {
        Some(PyValue::Int(i)) => {
            if *i < 0 {
                Ok(PyValue::Str(Arc::from(format!("-0b{:b}", -i))))
            } else {
                Ok(PyValue::Str(Arc::from(format!("0b{:b}", i))))
            }
        }
        Some(v) => Err(RuntimeError::type_error("int", v.type_name())),
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the oct builtin
pub fn builtin_oct() -> PyBuiltinFunction {
    PyBuiltinFunction::new("oct", |args| match args.first() {
        Some(PyValue::Int(i)) => {
            if *i < 0 {
                Ok(PyValue::Str(Arc::from(format!("-0o{:o}", -i))))
            } else {
                Ok(PyValue::Str(Arc::from(format!("0o{:o}", i))))
            }
        }
        Some(v) => Err(RuntimeError::type_error("int", v.type_name())),
        None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
    })
}

/// Create the pow builtin
pub fn builtin_pow() -> PyBuiltinFunction {
    PyBuiltinFunction::new("pow", |args| {
        if args.len() < 2 {
            return Err(RuntimeError::type_error("2-3 arguments", format!("{} arguments", args.len())));
        }

        let (base, exp) = match (&args[0], &args[1]) {
            (PyValue::Int(b), PyValue::Int(e)) => (*b, *e),
            (PyValue::Float(b), PyValue::Int(e)) => {
                return Ok(PyValue::Float(b.powi(*e as i32)));
            }
            (PyValue::Int(b), PyValue::Float(e)) => {
                return Ok(PyValue::Float((*b as f64).powf(*e)));
            }
            (PyValue::Float(b), PyValue::Float(e)) => {
                return Ok(PyValue::Float(b.powf(*e)));
            }
            _ => return Err(RuntimeError::type_error("number", "non-number")),
        };

        // Handle modulo if provided
        if let Some(PyValue::Int(m)) = args.get(2) {
            if *m == 0 {
                return Err(RuntimeError::value_error("pow() 3rd argument cannot be 0"));
            }
            // Modular exponentiation
            let mut result = 1i64;
            let mut base = base % m;
            let mut exp = exp;
            while exp > 0 {
                if exp % 2 == 1 {
                    result = (result * base) % m;
                }
                exp /= 2;
                base = (base * base) % m;
            }
            return Ok(PyValue::Int(result));
        }

        if exp < 0 {
            Ok(PyValue::Float((base as f64).powi(exp as i32)))
        } else {
            Ok(PyValue::Int(base.pow(exp as u32)))
        }
    })
}

/// Create the round builtin
pub fn builtin_round() -> PyBuiltinFunction {
    PyBuiltinFunction::new("round", |args| {
        let number = match args.first() {
            Some(PyValue::Int(i)) => return Ok(PyValue::Int(*i)),
            Some(PyValue::Float(f)) => *f,
            Some(v) => return Err(RuntimeError::type_error("number", v.type_name())),
            None => return Err(RuntimeError::type_error("1-2 arguments", "0 arguments")),
        };

        let ndigits = match args.get(1) {
            Some(PyValue::Int(n)) => Some(*n),
            Some(PyValue::None) | None => None,
            Some(v) => return Err(RuntimeError::type_error("int or None", v.type_name())),
        };

        match ndigits {
            Some(n) => {
                let multiplier = 10f64.powi(n as i32);
                Ok(PyValue::Float((number * multiplier).round() / multiplier))
            }
            None => Ok(PyValue::Int(number.round() as i64)),
        }
    })
}

/// Create the divmod builtin
pub fn builtin_divmod() -> PyBuiltinFunction {
    PyBuiltinFunction::new("divmod", |args| {
        if args.len() != 2 {
            return Err(RuntimeError::type_error("2 arguments", format!("{} arguments", args.len())));
        }

        match (&args[0], &args[1]) {
            (PyValue::Int(a), PyValue::Int(b)) => {
                if *b == 0 {
                    return Err(RuntimeError::value_error("integer division or modulo by zero"));
                }
                Ok(PyValue::Tuple(Arc::new(crate::PyTuple::from_values(vec![
                    PyValue::Int(a / b),
                    PyValue::Int(a % b),
                ]))))
            }
            (PyValue::Float(a), PyValue::Float(b)) => {
                if *b == 0.0 {
                    return Err(RuntimeError::value_error("float division by zero"));
                }
                Ok(PyValue::Tuple(Arc::new(crate::PyTuple::from_values(vec![
                    PyValue::Float((a / b).floor()),
                    PyValue::Float(a % b),
                ]))))
            }
            _ => Err(RuntimeError::type_error("numbers", "non-numbers")),
        }
    })
}

/// Create the input builtin
pub fn builtin_input() -> PyBuiltinFunction {
    PyBuiltinFunction::new("input", |args| {
        // Print prompt if provided
        if let Some(PyValue::Str(prompt)) = args.first() {
            print!("{}", prompt);
            use std::io::Write;
            std::io::stdout().flush().ok();
        }

        // Read line from stdin
        let mut input = String::new();
        std::io::stdin()
            .read_line(&mut input)
            .map_err(|e| RuntimeError::OsError { message: e.to_string() })?;

        // Remove trailing newline
        if input.ends_with('\n') {
            input.pop();
            if input.ends_with('\r') {
                input.pop();
            }
        }

        Ok(PyValue::Str(Arc::from(input)))
    })
}

/// Get all builtin functions
pub fn get_builtins() -> Vec<PyBuiltinFunction> {
    vec![
        builtin_print(),
        builtin_len(),
        builtin_type(),
        builtin_int(),
        builtin_float(),
        builtin_str(),
        builtin_bool(),
        builtin_abs(),
        builtin_min(),
        builtin_max(),
        builtin_sum(),
        builtin_range(),
        // Type constructors (Task 7.1)
        builtin_list(),
        builtin_dict(),
        builtin_set(),
        builtin_tuple(),
        builtin_bytes(),
        builtin_object(),
        // Iteration functions (Task 7.2)
        builtin_enumerate(),
        builtin_zip(),
        builtin_map(),
        builtin_filter(),
        builtin_sorted(),
        builtin_reversed(),
        builtin_iter(),
        builtin_next(),
        builtin_all(),
        builtin_any(),
        // Introspection functions (Task 7.4)
        builtin_isinstance(),
        builtin_hasattr(),
        builtin_getattr(),
        builtin_callable(),
        builtin_id(),
        builtin_hash(),
        builtin_repr(),
        builtin_ord(),
        builtin_chr(),
        builtin_hex(),
        builtin_bin(),
        builtin_oct(),
        builtin_pow(),
        builtin_round(),
        builtin_divmod(),
        builtin_input(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_len() {
        let len_fn = builtin_len();

        let result = len_fn.call(&[PyValue::Str(Arc::from("hello"))]).unwrap();
        assert!(matches!(result, PyValue::Int(5)));
    }

    #[test]
    fn test_builtin_int() {
        let int_fn = builtin_int();

        let result = int_fn.call(&[PyValue::Str(Arc::from("42"))]).unwrap();
        assert!(matches!(result, PyValue::Int(42)));

        let result = int_fn.call(&[PyValue::Float(3.125)]).unwrap();
        assert!(matches!(result, PyValue::Int(3)));
    }

    #[test]
    fn test_builtin_abs() {
        let abs_fn = builtin_abs();

        let result = abs_fn.call(&[PyValue::Int(-42)]).unwrap();
        assert!(matches!(result, PyValue::Int(42)));
    }

    #[test]
    fn test_builtin_range() {
        let range_fn = builtin_range();

        let result = range_fn.call(&[PyValue::Int(5)]).unwrap();
        if let PyValue::List(list) = result {
            assert_eq!(list.len(), 5);
        } else {
            panic!("Expected list");
        }
    }
}
