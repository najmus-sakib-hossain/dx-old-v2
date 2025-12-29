# Node.js Compatibility Matrix

> ⚠️ **Early Development Notice (v0.0.1)**
> 
> DX-JS is in early development. Many APIs listed below are stubs or have limited functionality.
> The status indicators reflect our implementation goals, but actual behavior may vary.
> Please test thoroughly before using in production environments.

This document lists the implementation status of Node.js APIs in DX-JS.

## Status Legend

| Status | Description |
|--------|-------------|
| ✅ Full | Fully implemented and tested |
| 🟡 Partial | Partially implemented (see notes) |
| ❌ Not Implemented | Not yet implemented |
| 🚫 Not Planned | Will not be implemented |
| ⚠️ Known Issues | Has known bugs being fixed |

> **JIT Compilation Note**: The JIT compiler currently has known issues with while loops and
> function return values. These are being actively fixed. Code using these features may not
> execute correctly until the fixes are complete.

---

## Core Modules

### fs (File System)

| API | Status | Notes |
|-----|--------|-------|
| `fs.readFile()` | ✅ Full | Supports encoding option |
| `fs.readFileSync()` | ✅ Full | |
| `fs.writeFile()` | ✅ Full | |
| `fs.writeFileSync()` | ✅ Full | |
| `fs.appendFile()` | ✅ Full | |
| `fs.appendFileSync()` | ✅ Full | |
| `fs.unlink()` | ✅ Full | |
| `fs.unlinkSync()` | ✅ Full | |
| `fs.mkdir()` | ✅ Full | Supports recursive option |
| `fs.mkdirSync()` | ✅ Full | |
| `fs.rmdir()` | ✅ Full | |
| `fs.rmdirSync()` | ✅ Full | |
| `fs.readdir()` | ✅ Full | |
| `fs.readdirSync()` | ✅ Full | |
| `fs.stat()` | ✅ Full | |
| `fs.statSync()` | ✅ Full | |
| `fs.lstat()` | ✅ Full | |
| `fs.lstatSync()` | ✅ Full | |
| `fs.exists()` | ✅ Full | Deprecated in Node.js |
| `fs.existsSync()` | ✅ Full | |
| `fs.rename()` | ✅ Full | |
| `fs.renameSync()` | ✅ Full | |
| `fs.copyFile()` | ✅ Full | |
| `fs.copyFileSync()` | ✅ Full | |
| `fs.chmod()` | 🟡 Partial | Unix only |
| `fs.chmodSync()` | 🟡 Partial | Unix only |
| `fs.chown()` | 🟡 Partial | Unix only |
| `fs.chownSync()` | 🟡 Partial | Unix only |
| `fs.watch()` | ❌ Not Implemented | |
| `fs.watchFile()` | ❌ Not Implemented | |
| `fs.createReadStream()` | 🟡 Partial | Basic support |
| `fs.createWriteStream()` | 🟡 Partial | Basic support |
| `fs.promises.*` | ✅ Full | Promise-based API |

### path

| API | Status | Notes |
|-----|--------|-------|
| `path.join()` | ✅ Full | |
| `path.resolve()` | ✅ Full | |
| `path.normalize()` | ✅ Full | |
| `path.dirname()` | ✅ Full | |
| `path.basename()` | ✅ Full | |
| `path.extname()` | ✅ Full | |
| `path.parse()` | ✅ Full | |
| `path.format()` | ✅ Full | |
| `path.isAbsolute()` | ✅ Full | |
| `path.relative()` | ✅ Full | |
| `path.sep` | ✅ Full | Platform-specific |
| `path.delimiter` | ✅ Full | Platform-specific |
| `path.posix` | ✅ Full | |
| `path.win32` | ✅ Full | |

### http / https

| API | Status | Notes |
|-----|--------|-------|
| `http.createServer()` | 🟡 Partial | Basic routing |
| `http.request()` | 🟡 Partial | GET/POST only |
| `http.get()` | ✅ Full | |
| `https.createServer()` | ❌ Not Implemented | |
| `https.request()` | 🟡 Partial | |
| `https.get()` | ✅ Full | |
| `http.Server` | 🟡 Partial | |
| `http.IncomingMessage` | 🟡 Partial | |
| `http.ServerResponse` | 🟡 Partial | |

### crypto

| API | Status | Notes |
|-----|--------|-------|
| `crypto.createHash()` | ✅ Full | md5, sha1, sha256, sha512 |
| `crypto.createHmac()` | ✅ Full | |
| `crypto.randomBytes()` | ✅ Full | |
| `crypto.randomUUID()` | ✅ Full | |
| `crypto.timingSafeEqual()` | ✅ Full | |
| `crypto.createCipheriv()` | 🟡 Partial | AES only |
| `crypto.createDecipheriv()` | 🟡 Partial | AES only |
| `crypto.pbkdf2()` | ❌ Not Implemented | |
| `crypto.scrypt()` | ❌ Not Implemented | |
| `crypto.generateKeyPair()` | ❌ Not Implemented | |
| `crypto.sign()` | ❌ Not Implemented | |
| `crypto.verify()` | ❌ Not Implemented | |

### buffer

| API | Status | Notes |
|-----|--------|-------|
| `Buffer.alloc()` | ✅ Full | |
| `Buffer.allocUnsafe()` | ✅ Full | |
| `Buffer.from()` | ✅ Full | |
| `Buffer.concat()` | ✅ Full | |
| `Buffer.isBuffer()` | ✅ Full | |
| `Buffer.byteLength()` | ✅ Full | |
| `buffer.toString()` | ✅ Full | utf8, hex, base64 |
| `buffer.slice()` | ✅ Full | |
| `buffer.copy()` | ✅ Full | |
| `buffer.write()` | ✅ Full | |
| `buffer.readInt*()` | ✅ Full | |
| `buffer.writeInt*()` | ✅ Full | |

### stream

| API | Status | Notes |
|-----|--------|-------|
| `stream.Readable` | 🟡 Partial | Basic implementation |
| `stream.Writable` | 🟡 Partial | Basic implementation |
| `stream.Duplex` | ❌ Not Implemented | |
| `stream.Transform` | ❌ Not Implemented | |
| `stream.pipeline()` | ❌ Not Implemented | |
| `stream.finished()` | ❌ Not Implemented | |

### events

| API | Status | Notes |
|-----|--------|-------|
| `EventEmitter` | ✅ Full | |
| `emitter.on()` | ✅ Full | |
| `emitter.once()` | ✅ Full | |
| `emitter.off()` | ✅ Full | |
| `emitter.emit()` | ✅ Full | |
| `emitter.removeListener()` | ✅ Full | |
| `emitter.removeAllListeners()` | ✅ Full | |
| `emitter.listeners()` | ✅ Full | |
| `emitter.listenerCount()` | ✅ Full | |
| `emitter.setMaxListeners()` | ✅ Full | |

### util

| API | Status | Notes |
|-----|--------|-------|
| `util.promisify()` | ✅ Full | |
| `util.callbackify()` | ✅ Full | |
| `util.format()` | ✅ Full | |
| `util.inspect()` | 🟡 Partial | Basic formatting |
| `util.types.*` | 🟡 Partial | Common types only |
| `util.deprecate()` | ✅ Full | |
| `util.inherits()` | ✅ Full | |
| `util.isDeepStrictEqual()` | ✅ Full | |

### url

| API | Status | Notes |
|-----|--------|-------|
| `URL` | ✅ Full | WHATWG URL API |
| `URLSearchParams` | ✅ Full | |
| `url.parse()` | ✅ Full | Legacy API |
| `url.format()` | ✅ Full | |
| `url.resolve()` | ✅ Full | |
| `url.pathToFileURL()` | ✅ Full | |
| `url.fileURLToPath()` | ✅ Full | |

### querystring

| API | Status | Notes |
|-----|--------|-------|
| `querystring.parse()` | ✅ Full | |
| `querystring.stringify()` | ✅ Full | |
| `querystring.escape()` | ✅ Full | |
| `querystring.unescape()` | ✅ Full | |

### process

| API | Status | Notes |
|-----|--------|-------|
| `process.argv` | ✅ Full | |
| `process.env` | ✅ Full | |
| `process.cwd()` | ✅ Full | |
| `process.chdir()` | ✅ Full | |
| `process.exit()` | ✅ Full | |
| `process.pid` | ✅ Full | |
| `process.platform` | ✅ Full | |
| `process.arch` | ✅ Full | |
| `process.version` | ✅ Full | Returns DX version |
| `process.versions` | 🟡 Partial | |
| `process.memoryUsage()` | ✅ Full | Node.js compatible format |
| `process.hrtime()` | ✅ Full | |
| `process.hrtime.bigint()` | ✅ Full | |
| `process.nextTick()` | ✅ Full | |
| `process.stdout` | ✅ Full | |
| `process.stderr` | ✅ Full | |
| `process.stdin` | 🟡 Partial | |

### child_process

| API | Status | Notes |
|-----|--------|-------|
| `child_process.exec()` | ✅ Full | |
| `child_process.execSync()` | ✅ Full | |
| `child_process.spawn()` | 🟡 Partial | |
| `child_process.spawnSync()` | 🟡 Partial | |
| `child_process.fork()` | ❌ Not Implemented | |
| `child_process.execFile()` | 🟡 Partial | |

### os

| API | Status | Notes |
|-----|--------|-------|
| `os.platform()` | ✅ Full | |
| `os.arch()` | ✅ Full | |
| `os.type()` | ✅ Full | |
| `os.release()` | ✅ Full | |
| `os.hostname()` | ✅ Full | |
| `os.homedir()` | ✅ Full | |
| `os.tmpdir()` | ✅ Full | |
| `os.cpus()` | ✅ Full | |
| `os.totalmem()` | ✅ Full | |
| `os.freemem()` | ✅ Full | |
| `os.uptime()` | ✅ Full | |
| `os.EOL` | ✅ Full | |

### console

| API | Status | Notes |
|-----|--------|-------|
| `console.log()` | ✅ Full | |
| `console.error()` | ✅ Full | |
| `console.warn()` | ✅ Full | |
| `console.info()` | ✅ Full | |
| `console.debug()` | ✅ Full | |
| `console.trace()` | ✅ Full | |
| `console.dir()` | ✅ Full | |
| `console.time()` | ✅ Full | |
| `console.timeEnd()` | ✅ Full | |
| `console.timeLog()` | ✅ Full | |
| `console.count()` | ✅ Full | |
| `console.countReset()` | ✅ Full | |
| `console.group()` | ✅ Full | |
| `console.groupEnd()` | ✅ Full | |
| `console.table()` | 🟡 Partial | Basic support |
| `console.assert()` | ✅ Full | |
| `console.clear()` | ✅ Full | |

### timers

| API | Status | Notes |
|-----|--------|-------|
| `setTimeout()` | ✅ Full | |
| `clearTimeout()` | ✅ Full | |
| `setInterval()` | ✅ Full | |
| `clearInterval()` | ✅ Full | |
| `setImmediate()` | ✅ Full | |
| `clearImmediate()` | ✅ Full | |
| `queueMicrotask()` | ✅ Full | |

---

## Global Objects

| Object | Status | Notes |
|--------|--------|-------|
| `globalThis` | ✅ Full | |
| `global` | ✅ Full | Alias for globalThis |
| `__dirname` | ✅ Full | CommonJS only |
| `__filename` | ✅ Full | CommonJS only |
| `require()` | ✅ Full | CommonJS |
| `module` | ✅ Full | CommonJS |
| `exports` | ✅ Full | CommonJS |
| `import.meta` | ✅ Full | ESM only |

---

## ECMAScript Built-ins

### Objects

| Object | Status | Notes |
|--------|--------|-------|
| `Object` | ✅ Full | |
| `Array` | ✅ Full | |
| `String` | ✅ Full | |
| `Number` | ✅ Full | |
| `Boolean` | ✅ Full | |
| `Symbol` | ✅ Full | |
| `BigInt` | ❌ Not Implemented | Coming soon |
| `Function` | ✅ Full | |
| `Date` | ✅ Full | |
| `RegExp` | 🟡 Partial | Basic patterns |
| `Error` | ✅ Full | |
| `Map` | ✅ Full | |
| `Set` | ✅ Full | |
| `WeakMap` | ✅ Full | |
| `WeakSet` | ✅ Full | |
| `Promise` | ✅ Full | |
| `Proxy` | 🟡 Partial | |
| `Reflect` | 🟡 Partial | |
| `JSON` | ✅ Full | |
| `Math` | ✅ Full | |
| `ArrayBuffer` | ✅ Full | |
| `DataView` | ✅ Full | |
| `TypedArrays` | ✅ Full | All types |

### Async/Await

| Feature | Status | Notes |
|---------|--------|-------|
| `async function` | ✅ Full | |
| `await` | ✅ Full | |
| Top-level await | ✅ Full | ESM only |
| `for await...of` | ✅ Full | |

---

## Module Systems

### CommonJS

| Feature | Status | Notes |
|---------|--------|-------|
| `require()` | ✅ Full | |
| `module.exports` | ✅ Full | |
| `exports` | ✅ Full | |
| Circular dependencies | ✅ Full | |
| `require.resolve()` | ✅ Full | |
| `require.cache` | ✅ Full | |
| JSON imports | ✅ Full | |

### ES Modules

| Feature | Status | Notes |
|---------|--------|-------|
| `import` | ✅ Full | |
| `export` | ✅ Full | |
| `export default` | ✅ Full | |
| Named exports | ✅ Full | |
| Re-exports | ✅ Full | |
| `import()` dynamic | ❌ Not Implemented | Coming soon |
| `import.meta.url` | ✅ Full | |
| `import.meta.resolve()` | ✅ Full | |
| JSON imports | ✅ Full | With assertion |
| package.json exports | ✅ Full | |
| Conditional exports | ✅ Full | |

---

## Not Planned

The following Node.js features are not planned for implementation:

- **worker_threads** - Different concurrency model planned
- **cluster** - Different scaling approach
- **vm** - Security concerns
- **v8** - V8-specific APIs
- **perf_hooks** - Different profiling approach
- **async_hooks** - Different async tracking
- **inspector** - Different debugging protocol
- **trace_events** - Different tracing approach

---

## Version Information

- **DX-JS Version**: 0.0.1 (Early Development)
- **Target Node.js Compatibility**: 18.x LTS
- **Last Updated**: December 2025

> **Note**: This compatibility matrix represents our implementation targets. Due to early development
> status, some APIs marked as "Full" may have edge cases that don't work correctly. JIT compilation
> for while loops and function returns is currently being fixed. Please report any issues you encounter.

## Reporting Issues

If you find a compatibility issue not listed here, please report it on GitHub with:
1. The Node.js API being used
2. Expected behavior
3. Actual behavior in DX-JS
4. Minimal reproduction code
