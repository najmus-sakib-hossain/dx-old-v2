# dx-check Rules Documentation

This document describes all built-in lint rules available in dx-check.

## Rule Categories

- **Correctness**: Rules that catch potential runtime errors
- **Suspicious**: Rules that flag suspicious code patterns
- **Style**: Rules that enforce code style preferences
- **Performance**: Rules that identify performance issues
- **Security**: Rules that catch security vulnerabilities

## Correctness Rules

### no-empty

Disallows empty block statements.

**Severity**: Warning  
**Fixable**: No

Empty block statements are usually a sign of incomplete code or a mistake.

```javascript
// ❌ Bad
if (condition) {
}

// ✅ Good
if (condition) {
  doSomething();
}
```

**Options**:
- `allowEmptyCatch` (boolean, default: `false`): Allow empty catch blocks

### no-duplicate-keys

Disallows duplicate keys in object literals.

**Severity**: Error  
**Fixable**: No

Duplicate keys in object literals will cause the later value to overwrite the earlier one.

```javascript
// ❌ Bad
const obj = {
  foo: 1,
  foo: 2  // Duplicate key
};

// ✅ Good
const obj = {
  foo: 1,
  bar: 2
};
```

### no-unreachable

Disallows unreachable code after return, throw, break, or continue statements.

**Severity**: Error  
**Fixable**: No

Code after these statements will never be executed.

```javascript
// ❌ Bad
function foo() {
  return 1;
  console.log("unreachable");  // Never executed
}

// ✅ Good
function foo() {
  console.log("reachable");
  return 1;
}
```

### no-constant-condition

Disallows constant expressions in conditions.

**Severity**: Warning  
**Fixable**: No

Constant conditions are usually a sign of a programming error.

```javascript
// ❌ Bad
if (true) {
  doSomething();
}

while (1) {
  // infinite loop
}

// ✅ Good
if (condition) {
  doSomething();
}
```

### no-unsafe-finally

Disallows control flow statements in finally blocks.

**Severity**: Error  
**Fixable**: No

Control flow statements in finally blocks can cause unexpected behavior.

```javascript
// ❌ Bad
try {
  doSomething();
} finally {
  return;  // Overrides any thrown exception
}

// ✅ Good
try {
  doSomething();
} finally {
  cleanup();
}
```

### no-sparse-arrays

Disallows sparse arrays (arrays with empty slots).

**Severity**: Warning  
**Fixable**: No

Sparse arrays can lead to unexpected behavior.

```javascript
// ❌ Bad
const arr = [1, , 3];  // Empty slot at index 1

// ✅ Good
const arr = [1, undefined, 3];
```

## Style Rules

### no-var

Requires `let` or `const` instead of `var`.

**Severity**: Warning  
**Fixable**: Yes

`var` has function scope which can lead to bugs. Use `let` or `const` instead.

```javascript
// ❌ Bad
var x = 1;

// ✅ Good
let x = 1;
const y = 2;
```

### no-with

Disallows `with` statements.

**Severity**: Error  
**Fixable**: No

`with` statements make code harder to understand and can cause bugs.

```javascript
// ❌ Bad
with (obj) {
  foo = 1;
}

// ✅ Good
obj.foo = 1;
```

### prefer-const

Requires `const` for variables that are never reassigned.

**Severity**: Warning  
**Fixable**: Yes

Using `const` makes code more predictable and easier to understand.

```javascript
// ❌ Bad
let x = 1;  // x is never reassigned

// ✅ Good
const x = 1;
```

**Options**:
- `destructuring` (string, default: `"any"`): How to handle destructuring (`"any"` or `"all"`)
- `ignoreReadBeforeAssign` (boolean, default: `false`): Ignore read-before-assign

### eqeqeq

Requires the use of `===` and `!==` instead of `==` and `!=`.

**Severity**: Warning  
**Fixable**: Yes

Strict equality operators prevent type coercion bugs.

```javascript
// ❌ Bad
if (x == null) {}
if (x != 0) {}

// ✅ Good
if (x === null) {}
if (x !== 0) {}
```

## Performance Rules

### no-console

Disallows the use of `console` methods.

**Severity**: Warning  
**Fixable**: No

Console statements should be removed in production code.

```javascript
// ❌ Bad
console.log("debug");
console.error("error");

// ✅ Good
logger.log("debug");
logger.error("error");
```

### no-debugger

Disallows the use of `debugger` statements.

**Severity**: Error  
**Fixable**: Yes

Debugger statements should be removed before committing code.

```javascript
// ❌ Bad
function foo() {
  debugger;
  doSomething();
}

// ✅ Good
function foo() {
  doSomething();
}
```

## Security Rules

### no-eval

Disallows the use of `eval()`.

**Severity**: Error  
**Fixable**: No

`eval()` is dangerous and can execute arbitrary code.

```javascript
// ❌ Bad
eval("console.log('hello')");

// ✅ Good
console.log('hello');
```

### no-alert

Disallows the use of `alert`, `confirm`, and `prompt`.

**Severity**: Warning  
**Fixable**: No

These methods block the UI and should be replaced with better alternatives.

```javascript
// ❌ Bad
alert("Hello");
confirm("Are you sure?");
prompt("Enter name:");

// ✅ Good
showModal("Hello");
showConfirmDialog("Are you sure?");
showInputDialog("Enter name:");
```

## Configuration

Rules can be configured in `dx.toml`:

```toml
[rules]
# Enable recommended rules
recommended = true

# Configure individual rules
"no-console" = "warn"
"no-debugger" = "error"
"no-unused-vars" = { severity = "warn", ignorePattern = "^_" }
"prefer-const" = { severity = "warn", destructuring = "all" }
```

### Severity Levels

- `"off"` or `0`: Disable the rule
- `"warn"` or `1`: Report as warning
- `"error"` or `2`: Report as error

## Adding Custom Rules

See the [Plugin System Documentation](plugins.md) for information on creating custom rules.
