//! Standard library compatibility modules

use crate::pydict::PyKey;
use crate::pyfunction::PyBuiltinFunction;
use crate::pylist::PyValue;
use crate::{PyDict, PyList, PyTuple, RuntimeError, RuntimeResult};
use std::sync::Arc;

// ===== sys module (Task 7.6) =====

/// Get the sys module as a dict
pub fn sys_module() -> Arc<PyDict> {
    let dict = PyDict::new();
    
    // Version info
    dict.setitem(PyKey::Str(Arc::from("version")), PyValue::Str(Arc::from("3.12.0 (dx-py 0.1.0)")));
    dict.setitem(PyKey::Str(Arc::from("version_info")), PyValue::Tuple(Arc::new(PyTuple::from_values(vec![
        PyValue::Int(3),
        PyValue::Int(12),
        PyValue::Int(0),
        PyValue::Str(Arc::from("final")),
        PyValue::Int(0),
    ]))));
    
    // Platform info
    dict.setitem(PyKey::Str(Arc::from("platform")), PyValue::Str(Arc::from(get_platform())));
    dict.setitem(PyKey::Str(Arc::from("executable")), PyValue::Str(Arc::from(
        std::env::current_exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default()
    )));
    
    // Path and argv (will be populated at runtime)
    dict.setitem(PyKey::Str(Arc::from("path")), PyValue::List(Arc::new(PyList::from_values(vec![
        PyValue::Str(Arc::from(".")),
    ]))));
    dict.setitem(PyKey::Str(Arc::from("argv")), PyValue::List(Arc::new(PyList::new())));
    
    // Modules dict (will be populated at runtime)
    dict.setitem(PyKey::Str(Arc::from("modules")), PyValue::Dict(Arc::new(PyDict::new())));
    
    // Recursion limit
    dict.setitem(PyKey::Str(Arc::from("_recursion_limit")), PyValue::Int(1000));
    
    // Standard streams (simplified - just markers for now)
    dict.setitem(PyKey::Str(Arc::from("stdin")), PyValue::Str(Arc::from("<stdin>")));
    dict.setitem(PyKey::Str(Arc::from("stdout")), PyValue::Str(Arc::from("<stdout>")));
    dict.setitem(PyKey::Str(Arc::from("stderr")), PyValue::Str(Arc::from("<stderr>")));
    
    // Implementation info
    dict.setitem(PyKey::Str(Arc::from("implementation")), PyValue::Dict(Arc::new({
        let impl_dict = PyDict::new();
        impl_dict.setitem(PyKey::Str(Arc::from("name")), PyValue::Str(Arc::from("dx-py")));
        impl_dict.setitem(PyKey::Str(Arc::from("version")), PyValue::Tuple(Arc::new(PyTuple::from_values(vec![
            PyValue::Int(0),
            PyValue::Int(1),
            PyValue::Int(0),
            PyValue::Str(Arc::from("alpha")),
            PyValue::Int(0),
        ]))));
        impl_dict
    })));
    
    // Byte order
    dict.setitem(PyKey::Str(Arc::from("byteorder")), PyValue::Str(Arc::from(
        if cfg!(target_endian = "little") { "little" } else { "big" }
    )));
    
    // Max sizes
    dict.setitem(PyKey::Str(Arc::from("maxsize")), PyValue::Int(i64::MAX));
    dict.setitem(PyKey::Str(Arc::from("maxunicode")), PyValue::Int(0x10FFFF));
    
    // Float info (simplified)
    dict.setitem(PyKey::Str(Arc::from("float_info")), PyValue::Dict(Arc::new({
        let float_dict = PyDict::new();
        float_dict.setitem(PyKey::Str(Arc::from("max")), PyValue::Float(f64::MAX));
        float_dict.setitem(PyKey::Str(Arc::from("min")), PyValue::Float(f64::MIN_POSITIVE));
        float_dict.setitem(PyKey::Str(Arc::from("epsilon")), PyValue::Float(f64::EPSILON));
        float_dict
    })));
    
    // Int info (simplified)
    dict.setitem(PyKey::Str(Arc::from("int_info")), PyValue::Dict(Arc::new({
        let int_dict = PyDict::new();
        int_dict.setitem(PyKey::Str(Arc::from("bits_per_digit")), PyValue::Int(30));
        int_dict.setitem(PyKey::Str(Arc::from("sizeof_digit")), PyValue::Int(4));
        int_dict
    })));
    
    Arc::new(dict)
}

/// Get platform string
fn get_platform() -> &'static str {
    if cfg!(target_os = "windows") {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "unknown"
    }
}

/// Create sys module builtins
pub fn sys_builtins() -> Vec<PyBuiltinFunction> {
    vec![
        PyBuiltinFunction::new("exit", |args| {
            let code = match args.first() {
                Some(PyValue::Int(i)) => *i as i32,
                Some(PyValue::None) | None => 0,
                Some(PyValue::Str(s)) => {
                    eprintln!("{}", s);
                    1
                }
                _ => 1,
            };
            Err(RuntimeError::internal_error(format!("SystemExit: {}", code)))
        }),
        PyBuiltinFunction::new("exc_info", |_args| {
            // Return (None, None, None) when no exception is active
            Ok(PyValue::Tuple(Arc::new(PyTuple::from_values(vec![
                PyValue::None,
                PyValue::None,
                PyValue::None,
            ]))))
        }),
        PyBuiltinFunction::new("getrecursionlimit", |_args| {
            Ok(PyValue::Int(1000))
        }),
        PyBuiltinFunction::new("setrecursionlimit", |args| {
            match args.first() {
                Some(PyValue::Int(limit)) => {
                    if *limit < 1 {
                        return Err(RuntimeError::value_error("recursion limit must be positive"));
                    }
                    // In a real implementation, this would update a global
                    Ok(PyValue::None)
                }
                _ => Err(RuntimeError::type_error("int", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("getsizeof", |args| {
            // Return approximate size in bytes
            match args.first() {
                Some(PyValue::Int(_)) => Ok(PyValue::Int(28)),
                Some(PyValue::Float(_)) => Ok(PyValue::Int(24)),
                Some(PyValue::Bool(_)) => Ok(PyValue::Int(28)),
                Some(PyValue::Str(s)) => Ok(PyValue::Int(49 + s.len() as i64)),
                Some(PyValue::List(l)) => Ok(PyValue::Int(56 + 8 * l.len() as i64)),
                Some(PyValue::Dict(d)) => Ok(PyValue::Int(232 + 24 * d.len() as i64)),
                Some(PyValue::Tuple(t)) => Ok(PyValue::Int(40 + 8 * t.len() as i64)),
                Some(PyValue::None) => Ok(PyValue::Int(16)),
                _ => Ok(PyValue::Int(0)),
            }
        }),
        PyBuiltinFunction::new("getdefaultencoding", |_args| {
            Ok(PyValue::Str(Arc::from("utf-8")))
        }),
        PyBuiltinFunction::new("getfilesystemencoding", |_args| {
            Ok(PyValue::Str(Arc::from("utf-8")))
        }),
        PyBuiltinFunction::new("intern", |args| {
            // Return the string as-is (interning is an optimization)
            match args.first() {
                Some(PyValue::Str(s)) => Ok(PyValue::Str(Arc::clone(s))),
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
    ]
}

// ===== os module (Task 7.7) =====

/// Get the os module as a dict
pub fn os_module() -> Arc<PyDict> {
    let dict = PyDict::new();
    
    // OS name
    dict.setitem(PyKey::Str(Arc::from("name")), PyValue::Str(Arc::from(
        if cfg!(target_os = "windows") { "nt" } else { "posix" }
    )));
    
    // Path separator
    dict.setitem(PyKey::Str(Arc::from("sep")), PyValue::Str(Arc::from(
        std::path::MAIN_SEPARATOR.to_string()
    )));
    dict.setitem(PyKey::Str(Arc::from("altsep")), 
        if cfg!(target_os = "windows") { 
            PyValue::Str(Arc::from("/")) 
        } else { 
            PyValue::None 
        }
    );
    dict.setitem(PyKey::Str(Arc::from("extsep")), PyValue::Str(Arc::from(".")));
    dict.setitem(PyKey::Str(Arc::from("pathsep")), PyValue::Str(Arc::from(
        if cfg!(target_os = "windows") { ";" } else { ":" }
    )));
    dict.setitem(PyKey::Str(Arc::from("linesep")), PyValue::Str(Arc::from(
        if cfg!(target_os = "windows") { "\r\n" } else { "\n" }
    )));
    dict.setitem(PyKey::Str(Arc::from("devnull")), PyValue::Str(Arc::from(
        if cfg!(target_os = "windows") { "nul" } else { "/dev/null" }
    )));
    
    // Current directory
    dict.setitem(PyKey::Str(Arc::from("curdir")), PyValue::Str(Arc::from(".")));
    dict.setitem(PyKey::Str(Arc::from("pardir")), PyValue::Str(Arc::from("..")));
    
    // Environment variables
    let environ = PyDict::new();
    for (key, value) in std::env::vars() {
        environ.setitem(PyKey::Str(Arc::from(key)), PyValue::Str(Arc::from(value)));
    }
    dict.setitem(PyKey::Str(Arc::from("environ")), PyValue::Dict(Arc::new(environ)));
    
    Arc::new(dict)
}

/// Create os module builtins
pub fn os_builtins() -> Vec<PyBuiltinFunction> {
    vec![
        PyBuiltinFunction::new("getcwd", |_args| {
            std::env::current_dir()
                .map(|p| PyValue::Str(Arc::from(p.to_string_lossy().to_string())))
                .map_err(|e| RuntimeError::OsError {
                    message: e.to_string(),
                })
        }),
        PyBuiltinFunction::new("chdir", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => {
                    std::env::set_current_dir(path.as_ref())
                        .map(|_| PyValue::None)
                        .map_err(|e| RuntimeError::OsError {
                            message: format!("Cannot change directory to '{}': {}", path, e),
                        })
                }
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("listdir", |args| {
            let path = match args.first() {
                Some(PyValue::Str(p)) => p.to_string(),
                None => ".".to_string(),
                _ => return Err(RuntimeError::type_error("str", args[0].type_name())),
            };

            let entries: RuntimeResult<Vec<PyValue>> = std::fs::read_dir(&path)
                .map_err(|e| RuntimeError::OsError {
                    message: format!("Cannot list directory '{}': {}", path, e),
                })?
                .map(|entry| {
                    entry
                        .map(|e| {
                            PyValue::Str(Arc::from(e.file_name().to_string_lossy().to_string()))
                        })
                        .map_err(|e| RuntimeError::OsError {
                            message: e.to_string(),
                        })
                })
                .collect();

            Ok(PyValue::List(Arc::new(PyList::from_values(entries?))))
        }),
        PyBuiltinFunction::new("mkdir", |args| {
            let path = match args.first() {
                Some(PyValue::Str(p)) => p.to_string(),
                _ => return Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };

            std::fs::create_dir(&path)
                .map(|_| PyValue::None)
                .map_err(|e| RuntimeError::OsError {
                    message: format!("Cannot create directory '{}': {}", path, e),
                })
        }),
        PyBuiltinFunction::new("makedirs", |args| {
            let path = match args.first() {
                Some(PyValue::Str(p)) => p.to_string(),
                _ => return Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };

            let exist_ok = match args.get(1) {
                Some(PyValue::Bool(b)) => *b,
                _ => false,
            };

            if exist_ok && std::path::Path::new(&path).exists() {
                return Ok(PyValue::None);
            }

            std::fs::create_dir_all(&path)
                .map(|_| PyValue::None)
                .map_err(|e| RuntimeError::OsError {
                    message: format!("Cannot create directories '{}': {}", path, e),
                })
        }),
        PyBuiltinFunction::new("remove", |args| {
            let path = match args.first() {
                Some(PyValue::Str(p)) => p.to_string(),
                _ => return Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };

            std::fs::remove_file(&path)
                .map(|_| PyValue::None)
                .map_err(|e| RuntimeError::OsError {
                    message: format!("Cannot remove file '{}': {}", path, e),
                })
        }),
        PyBuiltinFunction::new("rmdir", |args| {
            let path = match args.first() {
                Some(PyValue::Str(p)) => p.to_string(),
                _ => return Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };

            std::fs::remove_dir(&path)
                .map(|_| PyValue::None)
                .map_err(|e| RuntimeError::OsError {
                    message: format!("Cannot remove directory '{}': {}", path, e),
                })
        }),
        PyBuiltinFunction::new("rename", |args| {
            let src = match args.first() {
                Some(PyValue::Str(p)) => p.to_string(),
                _ => return Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };
            let dst = match args.get(1) {
                Some(PyValue::Str(p)) => p.to_string(),
                _ => return Err(RuntimeError::type_error("str", args.get(1).map(|v| v.type_name()).unwrap_or("nothing"))),
            };

            std::fs::rename(&src, &dst)
                .map(|_| PyValue::None)
                .map_err(|e| RuntimeError::OsError {
                    message: format!("Cannot rename '{}' to '{}': {}", src, dst, e),
                })
        }),
        PyBuiltinFunction::new("stat", |args| {
            let path = match args.first() {
                Some(PyValue::Str(p)) => p.to_string(),
                _ => return Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };

            let metadata = std::fs::metadata(&path)
                .map_err(|e| RuntimeError::OsError {
                    message: format!("Cannot stat '{}': {}", path, e),
                })?;

            let stat_dict = PyDict::new();
            stat_dict.setitem(PyKey::Str(Arc::from("st_size")), PyValue::Int(metadata.len() as i64));
            stat_dict.setitem(PyKey::Str(Arc::from("st_mode")), PyValue::Int(
                if metadata.is_dir() { 0o40755 } else { 0o100644 }
            ));
            stat_dict.setitem(PyKey::Str(Arc::from("st_nlink")), PyValue::Int(1));
            stat_dict.setitem(PyKey::Str(Arc::from("st_uid")), PyValue::Int(0));
            stat_dict.setitem(PyKey::Str(Arc::from("st_gid")), PyValue::Int(0));
            
            // Time fields (simplified)
            let mtime = metadata.modified()
                .map(|t| t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64)
                .unwrap_or(0);
            stat_dict.setitem(PyKey::Str(Arc::from("st_mtime")), PyValue::Int(mtime));
            stat_dict.setitem(PyKey::Str(Arc::from("st_atime")), PyValue::Int(mtime));
            stat_dict.setitem(PyKey::Str(Arc::from("st_ctime")), PyValue::Int(mtime));

            Ok(PyValue::Dict(Arc::new(stat_dict)))
        }),
        PyBuiltinFunction::new("getenv", |args| {
            match args.first() {
                Some(PyValue::Str(name)) => {
                    match std::env::var(name.as_ref()) {
                        Ok(val) => Ok(PyValue::Str(Arc::from(val))),
                        Err(_) => {
                            // Return default if provided
                            match args.get(1) {
                                Some(default) => Ok(default.clone()),
                                None => Ok(PyValue::None),
                            }
                        }
                    }
                }
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("putenv", |args| {
            let name = match args.first() {
                Some(PyValue::Str(s)) => s.to_string(),
                _ => return Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };
            let value = match args.get(1) {
                Some(PyValue::Str(s)) => s.to_string(),
                _ => return Err(RuntimeError::type_error("str", args.get(1).map(|v| v.type_name()).unwrap_or("nothing"))),
            };

            std::env::set_var(&name, &value);
            Ok(PyValue::None)
        }),
        PyBuiltinFunction::new("unsetenv", |args| {
            let name = match args.first() {
                Some(PyValue::Str(s)) => s.to_string(),
                _ => return Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };

            std::env::remove_var(&name);
            Ok(PyValue::None)
        }),
        PyBuiltinFunction::new("getpid", |_args| {
            Ok(PyValue::Int(std::process::id() as i64))
        }),
        PyBuiltinFunction::new("cpu_count", |_args| {
            Ok(PyValue::Int(std::thread::available_parallelism()
                .map(|n| n.get() as i64)
                .unwrap_or(1)))
        }),
        PyBuiltinFunction::new("urandom", |args| {
            let n = match args.first() {
                Some(PyValue::Int(n)) if *n >= 0 => *n as usize,
                Some(PyValue::Int(_)) => return Err(RuntimeError::value_error("negative argument not allowed")),
                _ => return Err(RuntimeError::type_error("int", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };

            // Generate random bytes
            use std::collections::hash_map::RandomState;
            use std::hash::{BuildHasher, Hasher};
            
            let mut bytes = Vec::with_capacity(n);
            let state = RandomState::new();
            for i in 0..n {
                let mut hasher = state.build_hasher();
                hasher.write_usize(i);
                bytes.push(PyValue::Int((hasher.finish() % 256) as i64));
            }
            
            Ok(PyValue::List(Arc::new(PyList::from_values(bytes))))
        }),
    ]
}

/// Get the os.path module as a dict
pub fn os_path_module() -> Arc<PyDict> {
    let dict = PyDict::new();
    
    // Path separator
    dict.setitem(PyKey::Str(Arc::from("sep")), PyValue::Str(Arc::from(
        std::path::MAIN_SEPARATOR.to_string()
    )));
    
    Arc::new(dict)
}

/// Create os.path module builtins
pub fn os_path_builtins() -> Vec<PyBuiltinFunction> {
    vec![
        PyBuiltinFunction::new("join", |args| {
            if args.is_empty() {
                return Ok(PyValue::Str(Arc::from("")));
            }

            let mut path = std::path::PathBuf::new();
            for arg in args {
                match arg {
                    PyValue::Str(s) => {
                        if s.starts_with(std::path::MAIN_SEPARATOR) || 
                           (cfg!(target_os = "windows") && s.len() >= 2 && s.chars().nth(1) == Some(':')) {
                            // Absolute path - start fresh
                            path = std::path::PathBuf::from(s.as_ref());
                        } else {
                            path.push(s.as_ref());
                        }
                    }
                    _ => return Err(RuntimeError::type_error("str", arg.type_name())),
                }
            }

            Ok(PyValue::Str(Arc::from(path.to_string_lossy().to_string())))
        }),
        PyBuiltinFunction::new("exists", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => Ok(PyValue::Bool(std::path::Path::new(path.as_ref()).exists())),
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("isfile", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => Ok(PyValue::Bool(std::path::Path::new(path.as_ref()).is_file())),
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("isdir", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => Ok(PyValue::Bool(std::path::Path::new(path.as_ref()).is_dir())),
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("isabs", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => Ok(PyValue::Bool(std::path::Path::new(path.as_ref()).is_absolute())),
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("dirname", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => {
                    let p = std::path::Path::new(path.as_ref());
                    Ok(PyValue::Str(Arc::from(
                        p.parent()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_default()
                    )))
                }
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("basename", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => {
                    let p = std::path::Path::new(path.as_ref());
                    Ok(PyValue::Str(Arc::from(
                        p.file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default()
                    )))
                }
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("split", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => {
                    let p = std::path::Path::new(path.as_ref());
                    let dirname = p.parent()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let basename = p.file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    
                    Ok(PyValue::Tuple(Arc::new(PyTuple::from_values(vec![
                        PyValue::Str(Arc::from(dirname)),
                        PyValue::Str(Arc::from(basename)),
                    ]))))
                }
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("splitext", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => {
                    let p = std::path::Path::new(path.as_ref());
                    let stem = p.file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let ext = p.extension()
                        .map(|e| format!(".{}", e.to_string_lossy()))
                        .unwrap_or_default();
                    
                    // Reconstruct the path without extension
                    let parent = p.parent()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let root = if parent.is_empty() {
                        stem
                    } else {
                        format!("{}{}{}", parent, std::path::MAIN_SEPARATOR, stem)
                    };
                    
                    Ok(PyValue::Tuple(Arc::new(PyTuple::from_values(vec![
                        PyValue::Str(Arc::from(root)),
                        PyValue::Str(Arc::from(ext)),
                    ]))))
                }
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("abspath", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => {
                    let p = std::path::Path::new(path.as_ref());
                    let abs = if p.is_absolute() {
                        p.to_path_buf()
                    } else {
                        std::env::current_dir()
                            .unwrap_or_default()
                            .join(p)
                    };
                    Ok(PyValue::Str(Arc::from(abs.to_string_lossy().to_string())))
                }
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("normpath", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => {
                    let p = std::path::Path::new(path.as_ref());
                    // Simplified normpath - just convert separators
                    let normalized = p.to_string_lossy().to_string();
                    Ok(PyValue::Str(Arc::from(normalized)))
                }
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("expanduser", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => {
                    let path_str = path.as_ref();
                    if path_str.starts_with('~') {
                        // Try to get home directory from environment
                        let home = if cfg!(target_os = "windows") {
                            std::env::var("USERPROFILE").ok()
                        } else {
                            std::env::var("HOME").ok()
                        };
                        
                        if let Some(home_dir) = home {
                            let expanded = path_str.replacen('~', &home_dir, 1);
                            return Ok(PyValue::Str(Arc::from(expanded)));
                        }
                    }
                    Ok(PyValue::Str(Arc::clone(path)))
                }
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        PyBuiltinFunction::new("getsize", |args| {
            match args.first() {
                Some(PyValue::Str(path)) => {
                    let metadata = std::fs::metadata(path.as_ref())
                        .map_err(|e| RuntimeError::OsError {
                            message: format!("Cannot get size of '{}': {}", path, e),
                        })?;
                    Ok(PyValue::Int(metadata.len() as i64))
                }
                _ => Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
    ]
}

/// Create io module builtins
pub fn io_builtins() -> Vec<PyBuiltinFunction> {
    vec![
        PyBuiltinFunction::new("open", |args| {
            // Simplified open - just returns the filename for now
            match args.first() {
                Some(PyValue::Str(path)) => Ok(PyValue::Str(Arc::clone(path))),
                _ => Err(RuntimeError::type_error(
                    "str",
                    args.first().map(|v| v.type_name()).unwrap_or("nothing"),
                )),
            }
        }),
    ]
}

// ===== io module (Task 7.9) =====

/// Get the io module as a dict
pub fn io_module() -> Arc<PyDict> {
    let dict = PyDict::new();
    
    // Default buffer size
    dict.setitem(PyKey::Str(Arc::from("DEFAULT_BUFFER_SIZE")), PyValue::Int(8192));
    
    // IO base classes (represented as strings for now)
    dict.setitem(PyKey::Str(Arc::from("IOBase")), PyValue::Str(Arc::from("<class 'io.IOBase'>")));
    dict.setitem(PyKey::Str(Arc::from("RawIOBase")), PyValue::Str(Arc::from("<class 'io.RawIOBase'>")));
    dict.setitem(PyKey::Str(Arc::from("BufferedIOBase")), PyValue::Str(Arc::from("<class 'io.BufferedIOBase'>")));
    dict.setitem(PyKey::Str(Arc::from("TextIOBase")), PyValue::Str(Arc::from("<class 'io.TextIOBase'>")));
    
    Arc::new(dict)
}

/// Create io module builtins (expanded)
pub fn io_builtins_expanded() -> Vec<PyBuiltinFunction> {
    vec![
        // StringIO - in-memory text stream
        PyBuiltinFunction::new("StringIO", |args| {
            let initial = match args.first() {
                Some(PyValue::Str(s)) => s.to_string(),
                Some(v) => return Err(RuntimeError::type_error("str or None", v.type_name())),
                None => String::new(),
            };
            
            let io_dict = PyDict::new();
            io_dict.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("StringIO")));
            io_dict.setitem(PyKey::Str(Arc::from("_buffer")), PyValue::Str(Arc::from(initial)));
            io_dict.setitem(PyKey::Str(Arc::from("_pos")), PyValue::Int(0));
            io_dict.setitem(PyKey::Str(Arc::from("_closed")), PyValue::Bool(false));
            
            Ok(PyValue::Dict(Arc::new(io_dict)))
        }),
        
        // BytesIO - in-memory binary stream
        PyBuiltinFunction::new("BytesIO", |args| {
            let initial = match args.first() {
                Some(PyValue::List(l)) => l.to_vec(),
                Some(v) => return Err(RuntimeError::type_error("bytes or None", v.type_name())),
                None => Vec::new(),
            };
            
            let io_dict = PyDict::new();
            io_dict.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("BytesIO")));
            io_dict.setitem(PyKey::Str(Arc::from("_buffer")), PyValue::List(Arc::new(PyList::from_values(initial))));
            io_dict.setitem(PyKey::Str(Arc::from("_pos")), PyValue::Int(0));
            io_dict.setitem(PyKey::Str(Arc::from("_closed")), PyValue::Bool(false));
            
            Ok(PyValue::Dict(Arc::new(io_dict)))
        }),
        
        // StringIO.getvalue - get the entire contents
        PyBuiltinFunction::new("StringIO_getvalue", |args| {
            match args.first() {
                Some(PyValue::Dict(d)) => {
                    d.getitem(&PyKey::Str(Arc::from("_buffer")))
                        .map_err(|_| RuntimeError::attribute_error("StringIO", "_buffer"))
                }
                _ => Err(RuntimeError::type_error("StringIO", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        
        // StringIO.write - write string to buffer
        PyBuiltinFunction::new("StringIO_write", |args| {
            if args.len() < 2 {
                return Err(RuntimeError::type_error("2 arguments", format!("{} arguments", args.len())));
            }
            
            match (&args[0], &args[1]) {
                (PyValue::Dict(d), PyValue::Str(s)) => {
                    let current = d.getitem(&PyKey::Str(Arc::from("_buffer")))
                        .map_err(|_| RuntimeError::attribute_error("StringIO", "_buffer"))?;
                    
                    if let PyValue::Str(current_str) = current {
                        let new_buffer = format!("{}{}", current_str, s);
                        d.setitem(PyKey::Str(Arc::from("_buffer")), PyValue::Str(Arc::from(new_buffer)));
                        Ok(PyValue::Int(s.len() as i64))
                    } else {
                        Err(RuntimeError::internal_error("Invalid StringIO buffer"))
                    }
                }
                _ => Err(RuntimeError::type_error("StringIO and str", "other")),
            }
        }),
        
        // StringIO.read - read from buffer
        PyBuiltinFunction::new("StringIO_read", |args| {
            match args.first() {
                Some(PyValue::Dict(d)) => {
                    let buffer = d.getitem(&PyKey::Str(Arc::from("_buffer")))
                        .map_err(|_| RuntimeError::attribute_error("StringIO", "_buffer"))?;
                    let pos = d.getitem(&PyKey::Str(Arc::from("_pos")))
                        .map_err(|_| RuntimeError::attribute_error("StringIO", "_pos"))?;
                    
                    if let (PyValue::Str(buf), PyValue::Int(p)) = (buffer, pos) {
                        let size = match args.get(1) {
                            Some(PyValue::Int(n)) if *n >= 0 => Some(*n as usize),
                            Some(PyValue::Int(_)) | None => None, // Read all
                            Some(v) => return Err(RuntimeError::type_error("int or None", v.type_name())),
                        };
                        
                        let start = p as usize;
                        let content = &buf[start..];
                        let result = match size {
                            Some(n) => content.chars().take(n).collect::<String>(),
                            None => content.to_string(),
                        };
                        
                        let new_pos = start + result.len();
                        d.setitem(PyKey::Str(Arc::from("_pos")), PyValue::Int(new_pos as i64));
                        
                        Ok(PyValue::Str(Arc::from(result)))
                    } else {
                        Err(RuntimeError::internal_error("Invalid StringIO state"))
                    }
                }
                _ => Err(RuntimeError::type_error("StringIO", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        
        // StringIO.seek - move position
        PyBuiltinFunction::new("StringIO_seek", |args| {
            if args.len() < 2 {
                return Err(RuntimeError::type_error("2 arguments", format!("{} arguments", args.len())));
            }
            
            match (&args[0], &args[1]) {
                (PyValue::Dict(d), PyValue::Int(pos)) => {
                    let whence = match args.get(2) {
                        Some(PyValue::Int(w)) => *w,
                        None => 0,
                        Some(v) => return Err(RuntimeError::type_error("int", v.type_name())),
                    };
                    
                    let buffer = d.getitem(&PyKey::Str(Arc::from("_buffer")))
                        .map_err(|_| RuntimeError::attribute_error("StringIO", "_buffer"))?;
                    let current_pos = d.getitem(&PyKey::Str(Arc::from("_pos")))
                        .map_err(|_| RuntimeError::attribute_error("StringIO", "_pos"))?;
                    
                    if let (PyValue::Str(buf), PyValue::Int(cur)) = (buffer, current_pos) {
                        let new_pos = match whence {
                            0 => *pos, // SEEK_SET
                            1 => cur + pos, // SEEK_CUR
                            2 => buf.len() as i64 + pos, // SEEK_END
                            _ => return Err(RuntimeError::value_error("invalid whence value")),
                        };
                        
                        let clamped_pos = new_pos.max(0).min(buf.len() as i64);
                        d.setitem(PyKey::Str(Arc::from("_pos")), PyValue::Int(clamped_pos));
                        
                        Ok(PyValue::Int(clamped_pos))
                    } else {
                        Err(RuntimeError::internal_error("Invalid StringIO state"))
                    }
                }
                _ => Err(RuntimeError::type_error("StringIO and int", "other")),
            }
        }),
        
        // StringIO.tell - get current position
        PyBuiltinFunction::new("StringIO_tell", |args| {
            match args.first() {
                Some(PyValue::Dict(d)) => {
                    d.getitem(&PyKey::Str(Arc::from("_pos")))
                        .map_err(|_| RuntimeError::attribute_error("StringIO", "_pos"))
                }
                _ => Err(RuntimeError::type_error("StringIO", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        
        // StringIO.close - close the stream
        PyBuiltinFunction::new("StringIO_close", |args| {
            match args.first() {
                Some(PyValue::Dict(d)) => {
                    d.setitem(PyKey::Str(Arc::from("_closed")), PyValue::Bool(true));
                    Ok(PyValue::None)
                }
                _ => Err(RuntimeError::type_error("StringIO", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        
        // BytesIO.getvalue - get the entire contents
        PyBuiltinFunction::new("BytesIO_getvalue", |args| {
            match args.first() {
                Some(PyValue::Dict(d)) => {
                    d.getitem(&PyKey::Str(Arc::from("_buffer")))
                        .map_err(|_| RuntimeError::attribute_error("BytesIO", "_buffer"))
                }
                _ => Err(RuntimeError::type_error("BytesIO", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        
        // BytesIO.write - write bytes to buffer
        PyBuiltinFunction::new("BytesIO_write", |args| {
            if args.len() < 2 {
                return Err(RuntimeError::type_error("2 arguments", format!("{} arguments", args.len())));
            }
            
            match (&args[0], &args[1]) {
                (PyValue::Dict(d), PyValue::List(bytes)) => {
                    let current = d.getitem(&PyKey::Str(Arc::from("_buffer")))
                        .map_err(|_| RuntimeError::attribute_error("BytesIO", "_buffer"))?;
                    
                    if let PyValue::List(current_list) = current {
                        let mut new_buffer = current_list.to_vec();
                        new_buffer.extend(bytes.to_vec());
                        d.setitem(PyKey::Str(Arc::from("_buffer")), PyValue::List(Arc::new(PyList::from_values(new_buffer))));
                        Ok(PyValue::Int(bytes.len() as i64))
                    } else {
                        Err(RuntimeError::internal_error("Invalid BytesIO buffer"))
                    }
                }
                _ => Err(RuntimeError::type_error("BytesIO and bytes", "other")),
            }
        }),
        
        // BytesIO.read - read from buffer
        PyBuiltinFunction::new("BytesIO_read", |args| {
            match args.first() {
                Some(PyValue::Dict(d)) => {
                    let buffer = d.getitem(&PyKey::Str(Arc::from("_buffer")))
                        .map_err(|_| RuntimeError::attribute_error("BytesIO", "_buffer"))?;
                    let pos = d.getitem(&PyKey::Str(Arc::from("_pos")))
                        .map_err(|_| RuntimeError::attribute_error("BytesIO", "_pos"))?;
                    
                    if let (PyValue::List(buf), PyValue::Int(p)) = (buffer, pos) {
                        let size = match args.get(1) {
                            Some(PyValue::Int(n)) if *n >= 0 => Some(*n as usize),
                            Some(PyValue::Int(_)) | None => None, // Read all
                            Some(v) => return Err(RuntimeError::type_error("int or None", v.type_name())),
                        };
                        
                        let start = p as usize;
                        let content = buf.to_vec();
                        let remaining = &content[start.min(content.len())..];
                        let result: Vec<PyValue> = match size {
                            Some(n) => remaining.iter().take(n).cloned().collect(),
                            None => remaining.to_vec(),
                        };
                        
                        let new_pos = start + result.len();
                        d.setitem(PyKey::Str(Arc::from("_pos")), PyValue::Int(new_pos as i64));
                        
                        Ok(PyValue::List(Arc::new(PyList::from_values(result))))
                    } else {
                        Err(RuntimeError::internal_error("Invalid BytesIO state"))
                    }
                }
                _ => Err(RuntimeError::type_error("BytesIO", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            }
        }),
        
        // TextIOWrapper - wrap a binary stream with text encoding
        PyBuiltinFunction::new("TextIOWrapper", |args| {
            let buffer = match args.first() {
                Some(v) => v.clone(),
                None => return Err(RuntimeError::type_error("buffer", "nothing")),
            };
            
            let encoding = match args.get(1) {
                Some(PyValue::Str(s)) => s.to_string(),
                Some(PyValue::None) | None => "utf-8".to_string(),
                Some(v) => return Err(RuntimeError::type_error("str or None", v.type_name())),
            };
            
            let io_dict = PyDict::new();
            io_dict.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("TextIOWrapper")));
            io_dict.setitem(PyKey::Str(Arc::from("_buffer")), buffer);
            io_dict.setitem(PyKey::Str(Arc::from("_encoding")), PyValue::Str(Arc::from(encoding)));
            io_dict.setitem(PyKey::Str(Arc::from("_closed")), PyValue::Bool(false));
            
            Ok(PyValue::Dict(Arc::new(io_dict)))
        }),
        
        // BufferedReader - buffered binary reader
        PyBuiltinFunction::new("BufferedReader", |args| {
            let raw = match args.first() {
                Some(v) => v.clone(),
                None => return Err(RuntimeError::type_error("raw stream", "nothing")),
            };
            
            let buffer_size = match args.get(1) {
                Some(PyValue::Int(n)) => *n,
                None => 8192,
                Some(v) => return Err(RuntimeError::type_error("int", v.type_name())),
            };
            
            let io_dict = PyDict::new();
            io_dict.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("BufferedReader")));
            io_dict.setitem(PyKey::Str(Arc::from("_raw")), raw);
            io_dict.setitem(PyKey::Str(Arc::from("_buffer_size")), PyValue::Int(buffer_size));
            io_dict.setitem(PyKey::Str(Arc::from("_closed")), PyValue::Bool(false));
            
            Ok(PyValue::Dict(Arc::new(io_dict)))
        }),
        
        // BufferedWriter - buffered binary writer
        PyBuiltinFunction::new("BufferedWriter", |args| {
            let raw = match args.first() {
                Some(v) => v.clone(),
                None => return Err(RuntimeError::type_error("raw stream", "nothing")),
            };
            
            let buffer_size = match args.get(1) {
                Some(PyValue::Int(n)) => *n,
                None => 8192,
                Some(v) => return Err(RuntimeError::type_error("int", v.type_name())),
            };
            
            let io_dict = PyDict::new();
            io_dict.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("BufferedWriter")));
            io_dict.setitem(PyKey::Str(Arc::from("_raw")), raw);
            io_dict.setitem(PyKey::Str(Arc::from("_buffer_size")), PyValue::Int(buffer_size));
            io_dict.setitem(PyKey::Str(Arc::from("_buffer")), PyValue::List(Arc::new(PyList::new())));
            io_dict.setitem(PyKey::Str(Arc::from("_closed")), PyValue::Bool(false));
            
            Ok(PyValue::Dict(Arc::new(io_dict)))
        }),
    ]
}

/// Create json module builtins (using simd-json when available)
pub fn json_builtins() -> Vec<PyBuiltinFunction> {
    vec![
        PyBuiltinFunction::new("dumps", |args| match args.first() {
            Some(value) => {
                let json = value_to_json(value)?;
                Ok(PyValue::Str(Arc::from(json)))
            }
            None => Err(RuntimeError::type_error("1 argument", "0 arguments")),
        }),
        PyBuiltinFunction::new("loads", |args| match args.first() {
            Some(PyValue::Str(s)) => json_to_value(s),
            _ => Err(RuntimeError::type_error(
                "str",
                args.first().map(|v| v.type_name()).unwrap_or("nothing"),
            )),
        }),
    ]
}

/// Convert PyValue to JSON string
fn value_to_json(value: &PyValue) -> RuntimeResult<String> {
    match value {
        PyValue::None => Ok("null".to_string()),
        PyValue::Bool(b) => Ok(if *b { "true" } else { "false" }.to_string()),
        PyValue::Int(i) => Ok(i.to_string()),
        PyValue::Float(f) => Ok(f.to_string()),
        PyValue::Str(s) => Ok(format!("\"{}\"", escape_json_string(s))),
        PyValue::List(list) => {
            let items: RuntimeResult<Vec<String>> =
                list.to_vec().iter().map(value_to_json).collect();
            Ok(format!("[{}]", items?.join(",")))
        }
        PyValue::Dict(dict) => {
            let items: RuntimeResult<Vec<String>> = dict
                .items()
                .iter()
                .map(|(k, v)| {
                    let key_str = match k {
                        crate::pydict::PyKey::Str(s) => format!("\"{}\"", escape_json_string(s)),
                        crate::pydict::PyKey::Int(i) => format!("\"{}\"", i),
                        _ => return Err(RuntimeError::type_error("str key", "non-str key")),
                    };
                    let val_str = value_to_json(v)?;
                    Ok(format!("{}:{}", key_str, val_str))
                })
                .collect();
            Ok(format!("{{{}}}", items?.join(",")))
        }
        PyValue::Tuple(tuple) => {
            let items: RuntimeResult<Vec<String>> =
                tuple.to_vec().iter().map(value_to_json).collect();
            Ok(format!("[{}]", items?.join(",")))
        }
        PyValue::Exception(e) => {
            // Serialize exception as a dict with type and message
            Ok(format!(
                "{{\"type\":\"{}\",\"message\":\"{}\"}}",
                escape_json_string(&e.exc_type),
                escape_json_string(&e.message)
            ))
        }
    }
}

/// Escape special characters in JSON string
fn escape_json_string(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\r' => result.push_str("\\r"),
            '\t' => result.push_str("\\t"),
            c if c.is_control() => {
                result.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => result.push(c),
        }
    }
    result
}

/// Parse JSON string to PyValue (simplified parser)
fn json_to_value(s: &str) -> RuntimeResult<PyValue> {
    let s = s.trim();

    if s == "null" {
        return Ok(PyValue::None);
    }
    if s == "true" {
        return Ok(PyValue::Bool(true));
    }
    if s == "false" {
        return Ok(PyValue::Bool(false));
    }

    // Try parsing as number
    if let Ok(i) = s.parse::<i64>() {
        return Ok(PyValue::Int(i));
    }
    if let Ok(f) = s.parse::<f64>() {
        return Ok(PyValue::Float(f));
    }

    // String
    if s.starts_with('"') && s.ends_with('"') {
        let inner = &s[1..s.len() - 1];
        return Ok(PyValue::Str(Arc::from(unescape_json_string(inner))));
    }

    // Array (simplified - doesn't handle nested structures well)
    if s.starts_with('[') && s.ends_with(']') {
        let inner = &s[1..s.len() - 1];
        if inner.is_empty() {
            return Ok(PyValue::List(Arc::new(crate::PyList::new())));
        }
        // Very simplified parsing - won't work for nested arrays
        let items: RuntimeResult<Vec<PyValue>> =
            inner.split(',').map(|item| json_to_value(item.trim())).collect();
        return Ok(PyValue::List(Arc::new(crate::PyList::from_values(items?))));
    }

    Err(RuntimeError::value_error(format!("Invalid JSON: {}", s)))
}

/// Unescape JSON string
fn unescape_json_string(s: &str) -> String {
    let mut result = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('"') => result.push('"'),
                Some('\\') => result.push('\\'),
                Some('n') => result.push('\n'),
                Some('r') => result.push('\r'),
                Some('t') => result.push('\t'),
                Some(c) => {
                    result.push('\\');
                    result.push(c);
                }
                None => result.push('\\'),
            }
        } else {
            result.push(c);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_dumps_primitives() {
        assert_eq!(value_to_json(&PyValue::None).unwrap(), "null");
        assert_eq!(value_to_json(&PyValue::Bool(true)).unwrap(), "true");
        assert_eq!(value_to_json(&PyValue::Int(42)).unwrap(), "42");
        assert_eq!(value_to_json(&PyValue::Str(Arc::from("hello"))).unwrap(), "\"hello\"");
    }

    #[test]
    fn test_json_loads_primitives() {
        assert!(matches!(json_to_value("null").unwrap(), PyValue::None));
        assert!(matches!(json_to_value("true").unwrap(), PyValue::Bool(true)));
        assert!(matches!(json_to_value("42").unwrap(), PyValue::Int(42)));
    }

    #[test]
    fn test_json_roundtrip() {
        let original = PyValue::Int(123);
        let json = value_to_json(&original).unwrap();
        let parsed = json_to_value(&json).unwrap();

        if let (PyValue::Int(a), PyValue::Int(b)) = (&original, &parsed) {
            assert_eq!(a, b);
        }
    }

    #[test]
    fn test_os_getcwd() {
        let builtins = os_builtins();
        let getcwd = builtins.iter().find(|f| f.name == "getcwd").unwrap();

        let result = getcwd.call(&[]).unwrap();
        assert!(matches!(result, PyValue::Str(_)));
    }

    // ===== sys module tests (Task 7.6) =====

    #[test]
    fn test_sys_module_version() {
        let sys = sys_module();
        let version = sys.getitem(&PyKey::Str(Arc::from("version"))).unwrap();
        if let PyValue::Str(s) = version {
            assert!(s.contains("3.12"));
            assert!(s.contains("dx-py"));
        } else {
            panic!("Expected string for version");
        }
    }

    #[test]
    fn test_sys_module_version_info() {
        let sys = sys_module();
        let version_info = sys.getitem(&PyKey::Str(Arc::from("version_info"))).unwrap();
        if let PyValue::Tuple(t) = version_info {
            assert_eq!(t.len(), 5);
            if let PyValue::Int(major) = &t.to_vec()[0] {
                assert_eq!(*major, 3);
            }
        } else {
            panic!("Expected tuple for version_info");
        }
    }

    #[test]
    fn test_sys_module_platform() {
        let sys = sys_module();
        let platform = sys.getitem(&PyKey::Str(Arc::from("platform"))).unwrap();
        if let PyValue::Str(s) = platform {
            assert!(["win32", "darwin", "linux", "unknown"].contains(&s.as_ref()));
        } else {
            panic!("Expected string for platform");
        }
    }

    #[test]
    fn test_sys_module_path() {
        let sys = sys_module();
        let path = sys.getitem(&PyKey::Str(Arc::from("path"))).unwrap();
        assert!(matches!(path, PyValue::List(_)));
    }

    #[test]
    fn test_sys_module_maxsize() {
        let sys = sys_module();
        let maxsize = sys.getitem(&PyKey::Str(Arc::from("maxsize"))).unwrap();
        if let PyValue::Int(i) = maxsize {
            assert_eq!(i, i64::MAX);
        } else {
            panic!("Expected int for maxsize");
        }
    }

    #[test]
    fn test_sys_exit() {
        let builtins = sys_builtins();
        let exit = builtins.iter().find(|f| f.name == "exit").unwrap();

        // Exit with code 0
        let result = exit.call(&[PyValue::Int(0)]);
        assert!(result.is_err());

        // Exit with no args
        let result = exit.call(&[]);
        assert!(result.is_err());
    }

    #[test]
    fn test_sys_getrecursionlimit() {
        let builtins = sys_builtins();
        let getrecursionlimit = builtins.iter().find(|f| f.name == "getrecursionlimit").unwrap();

        let result = getrecursionlimit.call(&[]).unwrap();
        if let PyValue::Int(limit) = result {
            assert!(limit > 0);
        } else {
            panic!("Expected int");
        }
    }

    #[test]
    fn test_sys_getsizeof() {
        let builtins = sys_builtins();
        let getsizeof = builtins.iter().find(|f| f.name == "getsizeof").unwrap();

        let result = getsizeof.call(&[PyValue::Int(42)]).unwrap();
        if let PyValue::Int(size) = result {
            assert!(size > 0);
        } else {
            panic!("Expected int");
        }
    }

    #[test]
    fn test_sys_getdefaultencoding() {
        let builtins = sys_builtins();
        let getdefaultencoding = builtins.iter().find(|f| f.name == "getdefaultencoding").unwrap();

        let result = getdefaultencoding.call(&[]).unwrap();
        if let PyValue::Str(s) = result {
            assert_eq!(s.as_ref(), "utf-8");
        } else {
            panic!("Expected string");
        }
    }

    // ===== os module tests (Task 7.7) =====

    #[test]
    fn test_os_module_name() {
        let os = os_module();
        let name = os.getitem(&PyKey::Str(Arc::from("name"))).unwrap();
        if let PyValue::Str(s) = name {
            assert!(["nt", "posix"].contains(&s.as_ref()));
        } else {
            panic!("Expected string for name");
        }
    }

    #[test]
    fn test_os_module_sep() {
        let os = os_module();
        let sep = os.getitem(&PyKey::Str(Arc::from("sep"))).unwrap();
        if let PyValue::Str(s) = sep {
            assert!(s.len() == 1);
        } else {
            panic!("Expected string for sep");
        }
    }

    #[test]
    fn test_os_module_environ() {
        let os = os_module();
        let environ = os.getitem(&PyKey::Str(Arc::from("environ"))).unwrap();
        assert!(matches!(environ, PyValue::Dict(_)));
    }

    #[test]
    fn test_os_chdir_getcwd() {
        let builtins = os_builtins();
        let getcwd = builtins.iter().find(|f| f.name == "getcwd").unwrap();

        let result = getcwd.call(&[]).unwrap();
        assert!(matches!(result, PyValue::Str(_)));
    }

    #[test]
    fn test_os_getpid() {
        let builtins = os_builtins();
        let getpid = builtins.iter().find(|f| f.name == "getpid").unwrap();

        let result = getpid.call(&[]).unwrap();
        if let PyValue::Int(pid) = result {
            assert!(pid > 0);
        } else {
            panic!("Expected int");
        }
    }

    #[test]
    fn test_os_cpu_count() {
        let builtins = os_builtins();
        let cpu_count = builtins.iter().find(|f| f.name == "cpu_count").unwrap();

        let result = cpu_count.call(&[]).unwrap();
        if let PyValue::Int(count) = result {
            assert!(count >= 1);
        } else {
            panic!("Expected int");
        }
    }

    #[test]
    fn test_os_path_join() {
        let builtins = os_path_builtins();
        let join = builtins.iter().find(|f| f.name == "join").unwrap();

        let result = join.call(&[
            PyValue::Str(Arc::from("a")),
            PyValue::Str(Arc::from("b")),
            PyValue::Str(Arc::from("c")),
        ]).unwrap();
        
        if let PyValue::Str(s) = result {
            assert!(s.contains("a"));
            assert!(s.contains("b"));
            assert!(s.contains("c"));
        } else {
            panic!("Expected string");
        }
    }

    #[test]
    fn test_os_path_exists() {
        let builtins = os_path_builtins();
        let exists = builtins.iter().find(|f| f.name == "exists").unwrap();

        // Current directory should exist
        let result = exists.call(&[PyValue::Str(Arc::from("."))]).unwrap();
        assert!(matches!(result, PyValue::Bool(true)));

        // Non-existent path
        let result = exists.call(&[PyValue::Str(Arc::from("/nonexistent/path/12345"))]).unwrap();
        assert!(matches!(result, PyValue::Bool(false)));
    }

    #[test]
    fn test_os_path_isdir() {
        let builtins = os_path_builtins();
        let isdir = builtins.iter().find(|f| f.name == "isdir").unwrap();

        // Current directory should be a directory
        let result = isdir.call(&[PyValue::Str(Arc::from("."))]).unwrap();
        assert!(matches!(result, PyValue::Bool(true)));
    }

    #[test]
    fn test_os_path_dirname_basename() {
        let builtins = os_path_builtins();
        let dirname = builtins.iter().find(|f| f.name == "dirname").unwrap();
        let basename = builtins.iter().find(|f| f.name == "basename").unwrap();

        let path = if cfg!(target_os = "windows") {
            "C:\\foo\\bar\\baz.txt"
        } else {
            "/foo/bar/baz.txt"
        };

        let dir_result = dirname.call(&[PyValue::Str(Arc::from(path))]).unwrap();
        if let PyValue::Str(s) = dir_result {
            assert!(s.contains("bar"));
        }

        let base_result = basename.call(&[PyValue::Str(Arc::from(path))]).unwrap();
        if let PyValue::Str(s) = base_result {
            assert_eq!(s.as_ref(), "baz.txt");
        }
    }

    #[test]
    fn test_os_path_split() {
        let builtins = os_path_builtins();
        let split = builtins.iter().find(|f| f.name == "split").unwrap();

        let path = if cfg!(target_os = "windows") {
            "C:\\foo\\bar.txt"
        } else {
            "/foo/bar.txt"
        };

        let result = split.call(&[PyValue::Str(Arc::from(path))]).unwrap();
        if let PyValue::Tuple(t) = result {
            assert_eq!(t.len(), 2);
            if let PyValue::Str(basename) = &t.to_vec()[1] {
                assert_eq!(basename.as_ref(), "bar.txt");
            }
        } else {
            panic!("Expected tuple");
        }
    }

    #[test]
    fn test_os_path_splitext() {
        let builtins = os_path_builtins();
        let splitext = builtins.iter().find(|f| f.name == "splitext").unwrap();

        let result = splitext.call(&[PyValue::Str(Arc::from("file.txt"))]).unwrap();
        if let PyValue::Tuple(t) = result {
            assert_eq!(t.len(), 2);
            if let PyValue::Str(ext) = &t.to_vec()[1] {
                assert_eq!(ext.as_ref(), ".txt");
            }
        } else {
            panic!("Expected tuple");
        }
    }

    #[test]
    fn test_os_path_isabs() {
        let builtins = os_path_builtins();
        let isabs = builtins.iter().find(|f| f.name == "isabs").unwrap();

        // Relative path
        let result = isabs.call(&[PyValue::Str(Arc::from("relative/path"))]).unwrap();
        assert!(matches!(result, PyValue::Bool(false)));

        // Absolute path
        let abs_path = if cfg!(target_os = "windows") {
            "C:\\absolute\\path"
        } else {
            "/absolute/path"
        };
        let result = isabs.call(&[PyValue::Str(Arc::from(abs_path))]).unwrap();
        assert!(matches!(result, PyValue::Bool(true)));
    }

    // ===== io module tests (Task 7.9) =====

    #[test]
    fn test_io_module_attributes() {
        let io = io_module();
        
        let buffer_size = io.getitem(&PyKey::Str(Arc::from("DEFAULT_BUFFER_SIZE"))).unwrap();
        if let PyValue::Int(size) = buffer_size {
            assert_eq!(size, 8192);
        } else {
            panic!("Expected int for DEFAULT_BUFFER_SIZE");
        }
    }

    #[test]
    fn test_stringio_create() {
        let builtins = io_builtins_expanded();
        let stringio = builtins.iter().find(|f| f.name == "StringIO").unwrap();

        // Create empty StringIO
        let result = stringio.call(&[]).unwrap();
        assert!(matches!(result, PyValue::Dict(_)));

        // Create with initial value
        let result = stringio.call(&[PyValue::Str(Arc::from("hello"))]).unwrap();
        if let PyValue::Dict(d) = result {
            let buffer = d.getitem(&PyKey::Str(Arc::from("_buffer"))).unwrap();
            if let PyValue::Str(s) = buffer {
                assert_eq!(s.as_ref(), "hello");
            }
        }
    }

    #[test]
    fn test_stringio_write_getvalue() {
        let builtins = io_builtins_expanded();
        let stringio = builtins.iter().find(|f| f.name == "StringIO").unwrap();
        let write = builtins.iter().find(|f| f.name == "StringIO_write").unwrap();
        let getvalue = builtins.iter().find(|f| f.name == "StringIO_getvalue").unwrap();

        // Create StringIO
        let io = stringio.call(&[]).unwrap();

        // Write to it
        let written = write.call(&[io.clone(), PyValue::Str(Arc::from("hello"))]).unwrap();
        if let PyValue::Int(n) = written {
            assert_eq!(n, 5);
        }

        // Write more
        write.call(&[io.clone(), PyValue::Str(Arc::from(" world"))]).unwrap();

        // Get value
        let value = getvalue.call(&[io]).unwrap();
        if let PyValue::Str(s) = value {
            assert_eq!(s.as_ref(), "hello world");
        }
    }

    #[test]
    fn test_stringio_read() {
        let builtins = io_builtins_expanded();
        let stringio = builtins.iter().find(|f| f.name == "StringIO").unwrap();
        let read = builtins.iter().find(|f| f.name == "StringIO_read").unwrap();

        // Create StringIO with content
        let io = stringio.call(&[PyValue::Str(Arc::from("hello world"))]).unwrap();

        // Read all
        let result = read.call(&[io.clone()]).unwrap();
        if let PyValue::Str(s) = result {
            assert_eq!(s.as_ref(), "hello world");
        }
    }

    #[test]
    fn test_stringio_seek_tell() {
        let builtins = io_builtins_expanded();
        let stringio = builtins.iter().find(|f| f.name == "StringIO").unwrap();
        let seek = builtins.iter().find(|f| f.name == "StringIO_seek").unwrap();
        let tell = builtins.iter().find(|f| f.name == "StringIO_tell").unwrap();
        let read = builtins.iter().find(|f| f.name == "StringIO_read").unwrap();

        // Create StringIO with content
        let io = stringio.call(&[PyValue::Str(Arc::from("hello world"))]).unwrap();

        // Read to move position
        read.call(&[io.clone()]).unwrap();

        // Tell should be at end
        let pos = tell.call(&[io.clone()]).unwrap();
        if let PyValue::Int(p) = pos {
            assert_eq!(p, 11);
        }

        // Seek to beginning
        seek.call(&[io.clone(), PyValue::Int(0)]).unwrap();

        // Tell should be at beginning
        let pos = tell.call(&[io.clone()]).unwrap();
        if let PyValue::Int(p) = pos {
            assert_eq!(p, 0);
        }
    }

    #[test]
    fn test_bytesio_create() {
        let builtins = io_builtins_expanded();
        let bytesio = builtins.iter().find(|f| f.name == "BytesIO").unwrap();

        // Create empty BytesIO
        let result = bytesio.call(&[]).unwrap();
        assert!(matches!(result, PyValue::Dict(_)));
    }

    #[test]
    fn test_bytesio_write_getvalue() {
        let builtins = io_builtins_expanded();
        let bytesio = builtins.iter().find(|f| f.name == "BytesIO").unwrap();
        let write = builtins.iter().find(|f| f.name == "BytesIO_write").unwrap();
        let getvalue = builtins.iter().find(|f| f.name == "BytesIO_getvalue").unwrap();

        // Create BytesIO
        let io = bytesio.call(&[]).unwrap();

        // Write bytes
        let bytes = PyValue::List(Arc::new(PyList::from_values(vec![
            PyValue::Int(72),  // H
            PyValue::Int(105), // i
        ])));
        let written = write.call(&[io.clone(), bytes]).unwrap();
        if let PyValue::Int(n) = written {
            assert_eq!(n, 2);
        }

        // Get value
        let value = getvalue.call(&[io]).unwrap();
        if let PyValue::List(l) = value {
            assert_eq!(l.len(), 2);
        }
    }

    #[test]
    fn test_textiowrapper_create() {
        let builtins = io_builtins_expanded();
        let bytesio = builtins.iter().find(|f| f.name == "BytesIO").unwrap();
        let textiowrapper = builtins.iter().find(|f| f.name == "TextIOWrapper").unwrap();

        // Create BytesIO as buffer
        let buffer = bytesio.call(&[]).unwrap();

        // Wrap with TextIOWrapper
        let result = textiowrapper.call(&[buffer, PyValue::Str(Arc::from("utf-8"))]).unwrap();
        
        if let PyValue::Dict(d) = result {
            let class = d.getitem(&PyKey::Str(Arc::from("__class__"))).unwrap();
            if let PyValue::Str(s) = class {
                assert_eq!(s.as_ref(), "TextIOWrapper");
            }
        }
    }

    #[test]
    fn test_buffered_reader_create() {
        let builtins = io_builtins_expanded();
        let bytesio = builtins.iter().find(|f| f.name == "BytesIO").unwrap();
        let buffered_reader = builtins.iter().find(|f| f.name == "BufferedReader").unwrap();

        // Create BytesIO as raw stream
        let raw = bytesio.call(&[]).unwrap();

        // Create BufferedReader
        let result = buffered_reader.call(&[raw]).unwrap();
        
        if let PyValue::Dict(d) = result {
            let class = d.getitem(&PyKey::Str(Arc::from("__class__"))).unwrap();
            if let PyValue::Str(s) = class {
                assert_eq!(s.as_ref(), "BufferedReader");
            }
        }
    }

    #[test]
    fn test_buffered_writer_create() {
        let builtins = io_builtins_expanded();
        let bytesio = builtins.iter().find(|f| f.name == "BytesIO").unwrap();
        let buffered_writer = builtins.iter().find(|f| f.name == "BufferedWriter").unwrap();

        // Create BytesIO as raw stream
        let raw = bytesio.call(&[]).unwrap();

        // Create BufferedWriter with custom buffer size
        let result = buffered_writer.call(&[raw, PyValue::Int(4096)]).unwrap();
        
        if let PyValue::Dict(d) = result {
            let buffer_size = d.getitem(&PyKey::Str(Arc::from("_buffer_size"))).unwrap();
            if let PyValue::Int(size) = buffer_size {
                assert_eq!(size, 4096);
            }
        }
    }
}


// ===== collections module (Task 7.10) =====

/// Get the collections module as a dict
pub fn collections_module() -> Arc<PyDict> {
    let dict = PyDict::new();
    
    // Module info
    dict.setitem(PyKey::Str(Arc::from("__name__")), PyValue::Str(Arc::from("collections")));
    
    Arc::new(dict)
}

/// Create collections module builtins
pub fn collections_builtins() -> Vec<PyBuiltinFunction> {
    vec![
        // OrderedDict - dict that remembers insertion order
        // Note: In Python 3.7+, regular dicts maintain insertion order,
        // but OrderedDict has additional methods like move_to_end
        PyBuiltinFunction::new("OrderedDict", |args| {
            let dict = PyDict::new();
            dict.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("OrderedDict")));
            dict.setitem(PyKey::Str(Arc::from("_data")), PyValue::Dict(Arc::new(PyDict::new())));
            dict.setitem(PyKey::Str(Arc::from("_order")), PyValue::List(Arc::new(PyList::new())));
            
            // Initialize from iterable if provided
            if let Some(PyValue::Dict(init_dict)) = args.first() {
                for (k, v) in init_dict.items() {
                    if let PyValue::Dict(d) = dict.getitem(&PyKey::Str(Arc::from("_data"))).unwrap() {
                        d.setitem(k.clone(), v);
                    }
                    if let PyValue::List(order) = dict.getitem(&PyKey::Str(Arc::from("_order"))).unwrap() {
                        // Add key to order list
                        let mut items = order.to_vec();
                        items.push(k.to_value());
                        dict.setitem(PyKey::Str(Arc::from("_order")), PyValue::List(Arc::new(PyList::from_values(items))));
                    }
                }
            }
            
            Ok(PyValue::Dict(Arc::new(dict)))
        }),
        
        // defaultdict - dict with default factory
        PyBuiltinFunction::new("defaultdict", |args| {
            let default_factory = match args.first() {
                Some(v) => v.clone(),
                None => PyValue::None,
            };
            
            let dict = PyDict::new();
            dict.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("defaultdict")));
            dict.setitem(PyKey::Str(Arc::from("_data")), PyValue::Dict(Arc::new(PyDict::new())));
            dict.setitem(PyKey::Str(Arc::from("default_factory")), default_factory);
            
            Ok(PyValue::Dict(Arc::new(dict)))
        }),
        
        // Counter - dict subclass for counting hashable objects
        PyBuiltinFunction::new("Counter", |args| {
            let dict = PyDict::new();
            dict.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("Counter")));
            dict.setitem(PyKey::Str(Arc::from("_data")), PyValue::Dict(Arc::new(PyDict::new())));
            
            // Initialize from iterable if provided
            if let Some(iterable) = args.first() {
                let items = match iterable {
                    PyValue::List(l) => l.to_vec(),
                    PyValue::Tuple(t) => t.to_vec(),
                    PyValue::Str(s) => s.chars().map(|c| PyValue::Str(Arc::from(c.to_string()))).collect(),
                    PyValue::Dict(d) => {
                        // Copy counts from dict
                        if let PyValue::Dict(data) = dict.getitem(&PyKey::Str(Arc::from("_data"))).unwrap() {
                            for (k, v) in d.items() {
                                data.setitem(k, v);
                            }
                        }
                        return Ok(PyValue::Dict(Arc::new(dict)));
                    }
                    _ => return Err(RuntimeError::type_error("iterable", iterable.type_name())),
                };
                
                // Count items
                if let PyValue::Dict(data) = dict.getitem(&PyKey::Str(Arc::from("_data"))).unwrap() {
                    for item in items {
                        let key = PyKey::from_value(&item)?;
                        let current = data.get(&key, PyValue::Int(0));
                        if let PyValue::Int(count) = current {
                            data.setitem(key, PyValue::Int(count + 1));
                        }
                    }
                }
            }
            
            Ok(PyValue::Dict(Arc::new(dict)))
        }),
        
        // Counter.most_common - return list of (elem, count) pairs
        PyBuiltinFunction::new("Counter_most_common", |args| {
            let counter = match args.first() {
                Some(PyValue::Dict(d)) => d,
                _ => return Err(RuntimeError::type_error("Counter", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };
            
            let n = match args.get(1) {
                Some(PyValue::Int(n)) => Some(*n as usize),
                Some(PyValue::None) | None => None,
                Some(v) => return Err(RuntimeError::type_error("int or None", v.type_name())),
            };
            
            let data = counter.getitem(&PyKey::Str(Arc::from("_data")))
                .map_err(|_| RuntimeError::attribute_error("Counter", "_data"))?;
            
            if let PyValue::Dict(d) = data {
                let mut items: Vec<(PyKey, i64)> = d.items()
                    .into_iter()
                    .filter_map(|(k, v)| {
                        if let PyValue::Int(count) = v {
                            Some((k, count))
                        } else {
                            None
                        }
                    })
                    .collect();
                
                // Sort by count descending
                items.sort_by(|a, b| b.1.cmp(&a.1));
                
                // Take n items if specified
                let result_items: Vec<PyValue> = items
                    .into_iter()
                    .take(n.unwrap_or(usize::MAX))
                    .map(|(k, count)| {
                        PyValue::Tuple(Arc::new(PyTuple::from_values(vec![
                            k.to_value(),
                            PyValue::Int(count),
                        ])))
                    })
                    .collect();
                
                Ok(PyValue::List(Arc::new(PyList::from_values(result_items))))
            } else {
                Err(RuntimeError::internal_error("Invalid Counter data"))
            }
        }),
        
        // deque - double-ended queue
        PyBuiltinFunction::new("deque", |args| {
            let maxlen = match args.get(1) {
                Some(PyValue::Int(n)) if *n >= 0 => Some(*n as usize),
                Some(PyValue::Int(_)) => return Err(RuntimeError::value_error("maxlen must be non-negative")),
                Some(PyValue::None) | None => None,
                Some(v) => return Err(RuntimeError::type_error("int or None", v.type_name())),
            };
            
            let dict = PyDict::new();
            dict.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("deque")));
            dict.setitem(PyKey::Str(Arc::from("_data")), PyValue::List(Arc::new(PyList::new())));
            dict.setitem(PyKey::Str(Arc::from("maxlen")), match maxlen {
                Some(n) => PyValue::Int(n as i64),
                None => PyValue::None,
            });
            
            // Initialize from iterable if provided
            if let Some(iterable) = args.first() {
                let items = match iterable {
                    PyValue::List(l) => l.to_vec(),
                    PyValue::Tuple(t) => t.to_vec(),
                    PyValue::Str(s) => s.chars().map(|c| PyValue::Str(Arc::from(c.to_string()))).collect(),
                    _ => return Err(RuntimeError::type_error("iterable", iterable.type_name())),
                };
                
                // Apply maxlen if set
                let final_items = match maxlen {
                    Some(n) if items.len() > n => items[items.len() - n..].to_vec(),
                    _ => items,
                };
                
                dict.setitem(PyKey::Str(Arc::from("_data")), PyValue::List(Arc::new(PyList::from_values(final_items))));
            }
            
            Ok(PyValue::Dict(Arc::new(dict)))
        }),
        
        // deque.append - add to right end
        PyBuiltinFunction::new("deque_append", |args| {
            if args.len() < 2 {
                return Err(RuntimeError::type_error("2 arguments", format!("{} arguments", args.len())));
            }
            
            let deque = match &args[0] {
                PyValue::Dict(d) => d,
                _ => return Err(RuntimeError::type_error("deque", args[0].type_name())),
            };
            
            let item = args[1].clone();
            
            let data = deque.getitem(&PyKey::Str(Arc::from("_data")))
                .map_err(|_| RuntimeError::attribute_error("deque", "_data"))?;
            let maxlen = deque.getitem(&PyKey::Str(Arc::from("maxlen")))
                .map_err(|_| RuntimeError::attribute_error("deque", "maxlen"))?;
            
            if let PyValue::List(l) = data {
                let mut items = l.to_vec();
                items.push(item);
                
                // Enforce maxlen
                if let PyValue::Int(max) = maxlen {
                    while items.len() > max as usize {
                        items.remove(0);
                    }
                }
                
                deque.setitem(PyKey::Str(Arc::from("_data")), PyValue::List(Arc::new(PyList::from_values(items))));
            }
            
            Ok(PyValue::None)
        }),
        
        // deque.appendleft - add to left end
        PyBuiltinFunction::new("deque_appendleft", |args| {
            if args.len() < 2 {
                return Err(RuntimeError::type_error("2 arguments", format!("{} arguments", args.len())));
            }
            
            let deque = match &args[0] {
                PyValue::Dict(d) => d,
                _ => return Err(RuntimeError::type_error("deque", args[0].type_name())),
            };
            
            let item = args[1].clone();
            
            let data = deque.getitem(&PyKey::Str(Arc::from("_data")))
                .map_err(|_| RuntimeError::attribute_error("deque", "_data"))?;
            let maxlen = deque.getitem(&PyKey::Str(Arc::from("maxlen")))
                .map_err(|_| RuntimeError::attribute_error("deque", "maxlen"))?;
            
            if let PyValue::List(l) = data {
                let mut items = l.to_vec();
                items.insert(0, item);
                
                // Enforce maxlen
                if let PyValue::Int(max) = maxlen {
                    while items.len() > max as usize {
                        items.pop();
                    }
                }
                
                deque.setitem(PyKey::Str(Arc::from("_data")), PyValue::List(Arc::new(PyList::from_values(items))));
            }
            
            Ok(PyValue::None)
        }),
        
        // deque.pop - remove and return from right end
        PyBuiltinFunction::new("deque_pop", |args| {
            let deque = match args.first() {
                Some(PyValue::Dict(d)) => d,
                _ => return Err(RuntimeError::type_error("deque", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };
            
            let data = deque.getitem(&PyKey::Str(Arc::from("_data")))
                .map_err(|_| RuntimeError::attribute_error("deque", "_data"))?;
            
            if let PyValue::List(l) = data {
                let mut items = l.to_vec();
                if items.is_empty() {
                    return Err(RuntimeError::index_error("pop from an empty deque"));
                }
                let item = items.pop().unwrap();
                deque.setitem(PyKey::Str(Arc::from("_data")), PyValue::List(Arc::new(PyList::from_values(items))));
                Ok(item)
            } else {
                Err(RuntimeError::internal_error("Invalid deque data"))
            }
        }),
        
        // deque.popleft - remove and return from left end
        PyBuiltinFunction::new("deque_popleft", |args| {
            let deque = match args.first() {
                Some(PyValue::Dict(d)) => d,
                _ => return Err(RuntimeError::type_error("deque", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };
            
            let data = deque.getitem(&PyKey::Str(Arc::from("_data")))
                .map_err(|_| RuntimeError::attribute_error("deque", "_data"))?;
            
            if let PyValue::List(l) = data {
                let mut items = l.to_vec();
                if items.is_empty() {
                    return Err(RuntimeError::index_error("pop from an empty deque"));
                }
                let item = items.remove(0);
                deque.setitem(PyKey::Str(Arc::from("_data")), PyValue::List(Arc::new(PyList::from_values(items))));
                Ok(item)
            } else {
                Err(RuntimeError::internal_error("Invalid deque data"))
            }
        }),
        
        // namedtuple - factory function for creating tuple subclasses
        PyBuiltinFunction::new("namedtuple", |args| {
            let typename = match args.first() {
                Some(PyValue::Str(s)) => s.to_string(),
                _ => return Err(RuntimeError::type_error("str", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };
            
            let field_names: Vec<String> = match args.get(1) {
                Some(PyValue::List(l)) => {
                    l.to_vec().into_iter().filter_map(|v| {
                        if let PyValue::Str(s) = v {
                            Some(s.to_string())
                        } else {
                            None
                        }
                    }).collect()
                }
                Some(PyValue::Tuple(t)) => {
                    t.to_vec().into_iter().filter_map(|v| {
                        if let PyValue::Str(s) = v {
                            Some(s.to_string())
                        } else {
                            None
                        }
                    }).collect()
                }
                Some(PyValue::Str(s)) => {
                    // Split by comma or whitespace
                    s.split(|c: char| c == ',' || c.is_whitespace())
                        .filter(|s| !s.is_empty())
                        .map(|s| s.trim().to_string())
                        .collect()
                }
                _ => return Err(RuntimeError::type_error("sequence of field names", args.get(1).map(|v| v.type_name()).unwrap_or("nothing"))),
            };
            
            // Return a "type" dict that can be used to create instances
            let type_dict = PyDict::new();
            type_dict.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("namedtuple_type")));
            type_dict.setitem(PyKey::Str(Arc::from("__name__")), PyValue::Str(Arc::from(typename)));
            type_dict.setitem(PyKey::Str(Arc::from("_fields")), PyValue::Tuple(Arc::new(PyTuple::from_values(
                field_names.iter().map(|s| PyValue::Str(Arc::from(s.clone()))).collect()
            ))));
            
            Ok(PyValue::Dict(Arc::new(type_dict)))
        }),
        
        // ChainMap - dict-like class for creating a single view of multiple mappings
        PyBuiltinFunction::new("ChainMap", |args| {
            let maps: Vec<PyValue> = args.iter().cloned().collect();
            
            let dict = PyDict::new();
            dict.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("ChainMap")));
            dict.setitem(PyKey::Str(Arc::from("maps")), PyValue::List(Arc::new(PyList::from_values(
                if maps.is_empty() {
                    vec![PyValue::Dict(Arc::new(PyDict::new()))]
                } else {
                    maps
                }
            ))));
            
            Ok(PyValue::Dict(Arc::new(dict)))
        }),
        
        // ChainMap.new_child - create new ChainMap with new map followed by all previous maps
        PyBuiltinFunction::new("ChainMap_new_child", |args| {
            let chainmap = match args.first() {
                Some(PyValue::Dict(d)) => d,
                _ => return Err(RuntimeError::type_error("ChainMap", args.first().map(|v| v.type_name()).unwrap_or("nothing"))),
            };
            
            let new_map = match args.get(1) {
                Some(PyValue::Dict(d)) => PyValue::Dict(Arc::clone(d)),
                Some(PyValue::None) | None => PyValue::Dict(Arc::new(PyDict::new())),
                Some(v) => return Err(RuntimeError::type_error("dict or None", v.type_name())),
            };
            
            let maps = chainmap.getitem(&PyKey::Str(Arc::from("maps")))
                .map_err(|_| RuntimeError::attribute_error("ChainMap", "maps"))?;
            
            if let PyValue::List(l) = maps {
                let mut new_maps = vec![new_map];
                new_maps.extend(l.to_vec());
                
                let new_chainmap = PyDict::new();
                new_chainmap.setitem(PyKey::Str(Arc::from("__class__")), PyValue::Str(Arc::from("ChainMap")));
                new_chainmap.setitem(PyKey::Str(Arc::from("maps")), PyValue::List(Arc::new(PyList::from_values(new_maps))));
                
                Ok(PyValue::Dict(Arc::new(new_chainmap)))
            } else {
                Err(RuntimeError::internal_error("Invalid ChainMap maps"))
            }
        }),
    ]
}
