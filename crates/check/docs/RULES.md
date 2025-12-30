# dx-check Rule Reference

This document describes all built-in rules in dx-check.

## Rule Categories

- **correctness**: Rules that detect likely bugs or errors
- **suspicious**: Rules that detect code that is likely wrong
- **style**: Rules that enforce consistent code style
- **security**: Rules that detect potential security issues

## Rule Severity

- **off**: Rule is disabled
- **warn**: Rule violations are reported as warnings
- **error**: Rule violations are reported as errors

## Built-in Rules

### no-console

Disallow the use of `console` methods.

| Property | Value |
|----------|-------|
| Category | suspicious |
| Default Severity | warn |
| Fixable | ✅ Yes |
| Recommended | ✅ Yes |

**Rationale**: Console statements are typically used for debugging and should be removed before production.

**Examples**:

```javascript
// ❌ Bad
console.log('debug');
console.error('error');

// ✅ Good
logger.info('message');
```

**Configuration**:
```toml
[rules.rules."no-console"]
severity = "error"
```

---

### no-debugger

Disallow the use of `debugger` statements.

| Property | Value |
|----------|-------|
| Category | suspicious |
| Default Severity | warn |
| Fixable | ✅ Yes |
| Recommended | ✅ Yes |

**Rationale**: Debugger statements should never be committed to production code.

**Examples**:

```javascript
// ❌ Bad
function process() {
  debugger;
  return result;
}

// ✅ Good
function process() {
  return result;
}
```

**Configuration**:
```toml
[rules.rules."no-debugger"]
severity = "error"
```

---

### no-unused-vars

Disallow unused variables.

| Property | Value |
|----------|-------|
| Category | correctness |
| Default Severity | warn |
| Fixable | ❌ No |
| Recommended | ✅ Yes |

**Rationale**: Unused variables indicate dead code or incomplete refactoring.

**Examples**:

```javascript
// ❌ Bad
const unused = 'value';
function fn(unusedParam) {
  return 42;
}

// ✅ Good
const used = 'value';
console.log(used);
function fn(_ignoredParam) {
  return 42;
}
```

**Configuration**:
```toml
[rules.rules."no-unused-vars"]
severity = "error"
options = { ignore_pattern = "^_" }
```

---

### eqeqeq

Require the use of `===` and `!==` instead of `==` and `!=`.

| Property | Value |
|----------|-------|
| Category | suspicious |
| Default Severity | warn |
| Fixable | ✅ Yes |
| Recommended | ✅ Yes |

**Rationale**: Strict equality avoids type coercion bugs.

**Examples**:

```javascript
// ❌ Bad
if (x == null) {}
if (y != 0) {}

// ✅ Good
if (x === null) {}
if (y !== 0) {}
```

**Configuration**:
```toml
[rules.rules."eqeqeq"]
severity = "error"
options = { allow_null = true }
```

**Options**:
- `allow_null`: Allow `== null` for null/undefined checks (default: `false`)

---

### prefer-const

Require `const` declarations for variables that are never reassigned.

| Property | Value |
|----------|-------|
| Category | style |
| Default Severity | warn |
| Fixable | ✅ Yes |
| Recommended | ✅ Yes |

**Rationale**: Using `const` makes code intent clearer and prevents accidental reassignment.

**Examples**:

```javascript
// ❌ Bad
let x = 1;
console.log(x);

// ✅ Good
const x = 1;
console.log(x);

// ✅ Good (reassigned)
let y = 1;
y = 2;
```

**Configuration**:
```toml
[rules.rules."prefer-const"]
severity = "warn"
```

---

### no-var

Require `let` or `const` instead of `var`.

| Property | Value |
|----------|-------|
| Category | style |
| Default Severity | warn |
| Fixable | ✅ Yes |
| Recommended | ✅ Yes |

**Rationale**: `var` has confusing scoping rules. `let` and `const` are block-scoped.

**Examples**:

```javascript
// ❌ Bad
var x = 1;

// ✅ Good
let x = 1;
const y = 2;
```

**Configuration**:
```toml
[rules.rules."no-var"]
severity = "error"
```

---

### no-eval

Disallow the use of `eval()`.

| Property | Value |
|----------|-------|
| Category | security |
| Default Severity | error |
| Fixable | ❌ No |
| Recommended | ✅ Yes |

**Rationale**: `eval()` is a security risk and makes code harder to optimize.

**Examples**:

```javascript
// ❌ Bad
eval('console.log("hello")');
const fn = new Function('return 1');

// ✅ Good
console.log("hello");
const fn = () => 1;
```

**Configuration**:
```toml
[rules.rules."no-eval"]
severity = "error"
```

---

### no-with

Disallow `with` statements.

| Property | Value |
|----------|-------|
| Category | suspicious |
| Default Severity | error |
| Fixable | ❌ No |
| Recommended | ✅ Yes |

**Rationale**: `with` statements make code ambiguous and are forbidden in strict mode.

**Examples**:

```javascript
// ❌ Bad
with (obj) {
  console.log(prop);
}

// ✅ Good
console.log(obj.prop);
```

**Configuration**:
```toml
[rules.rules."no-with"]
severity = "error"
```

---

## Rule Summary Table

| Rule | Category | Severity | Fixable | Recommended |
|------|----------|----------|---------|-------------|
| no-console | suspicious | warn | ✅ | ✅ |
| no-debugger | suspicious | warn | ✅ | ✅ |
| no-unused-vars | correctness | warn | ❌ | ✅ |
| eqeqeq | suspicious | warn | ✅ | ✅ |
| prefer-const | style | warn | ✅ | ✅ |
| no-var | style | warn | ✅ | ✅ |
| no-eval | security | error | ❌ | ✅ |
| no-with | suspicious | error | ❌ | ✅ |

## CLI Commands

```bash
# List all rules
dx-check rule list

# List rules by category
dx-check rule list --category security

# List only enabled rules
dx-check rule list --enabled

# Show rule details
dx-check rule show no-console
```

## Disabling Rules

### In Configuration

```toml
[rules.rules."no-console"]
severity = "off"
```

### Inline Comments

```javascript
// dx-check-disable-next-line no-console
console.log('allowed');

/* dx-check-disable no-console */
console.log('allowed');
console.log('also allowed');
/* dx-check-enable no-console */
```

## Custom Rules

See [CONTRIBUTING.md](CONTRIBUTING.md) for information on adding custom rules.
