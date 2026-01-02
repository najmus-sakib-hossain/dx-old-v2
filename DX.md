And please update the llm version to put all # : S values in the top as its designed to be read by llms so putting them in top will force llm to understand all shorthands correctly from the start!!!

```dx
name|javascript-lint
language|JavaScript
source|dx-check
version|0.1.0
total|8
#:S|suspicious
#:C|correctness
#:Y|style
#:X|security
#:W|warn
#:E|error
#:D|https://dx.dev/rules
#r(id|name|prefix|category|severity|recommended|description|docs)
1|no-console|js/no-console|^S|^W|+|Disallow the use of console|^D/no-console
2|no-debugger|js/no-debugger|^S|^E|+|Disallow the use of debugger|^D/no-debugger
3|eqeqeq|js/eqeqeq|^S|^W|+|Require the use of === and !==|^D/eqeqeq
4|no-unused-vars|js/no-unused-vars|^C|^W|-|Disallow unused variables|^D/no-unused-vars
5|prefer-const|js/prefer-const|^Y|^W|+|Require const declarations for variables that are never reassigned|^D/prefer-const
6|no-var|js/no-var|^Y|^W|+|Require let or const instead of var|^D/no-var
7|no-eval|js/no-eval|^X|^E|-|Disallow the use of eval()|^D/no-eval
8|no-with|js/no-with|^S|^E|-|Disallow with statements|^D/no-with
```



And now please build the dx extension vsix and install it into kiro code editor!!!



And now please build the dx extension vsix and install it into kiro code editor!!!
And in the javascript-lint.dxs its showing llm version - llm version is designed for token efficiency so please remove all spaces and comments from llm version and update the dx serializer extension to show human version when I open all .dxs files!!!
```dx
# DX Check JavaScript Lint Rules
# Format: DX Serializer LLM v1
# Generated: 2025-01-02

# Context - metadata about this rule file
name|javascript-lint
language|JavaScript
source|dx-check
version|0.1.0
total|8

# Reference definitions for repeated values
#:S|suspicious
#:C|correctness
#:Y|style
#:X|security
#:W|warn
#:E|error
#:D|https://dx.dev/rules

# Rules table: id|name|prefix|category|severity|recommended|description|docs
#r(id|name|prefix|category|severity|recommended|description|docs)
1|no-console|js/no-console|^S|^W|+|Disallow the use of console|^D/no-console
2|no-debugger|js/no-debugger|^S|^E|+|Disallow the use of debugger|^D/no-debugger
3|eqeqeq|js/eqeqeq|^S|^W|+|Require the use of === and !==|^D/eqeqeq
4|no-unused-vars|js/no-unused-vars|^C|^W|-|Disallow unused variables|^D/no-unused-vars
5|prefer-const|js/prefer-const|^Y|^W|+|Require const declarations for variables that are never reassigned|^D/prefer-const
6|no-var|js/no-var|^Y|^W|+|Require let or const instead of var|^D/no-var
7|no-eval|js/no-eval|^X|^E|-|Disallow the use of eval()|^D/no-eval
8|no-with|js/no-with|^S|^E|-|Disallow with statements|^D/no-with
```

name = dx
version = 0.0.1
title = "Enhanced Developing Experience"
description = "Orchestrate don't just own your code"
author = essensefromexistence

workspace:
- @/www
- @/backend

editors:
- neovim
- zed
- vscode
- cursor
- antigravity
- replit
- firebase-studio


[forge]
repository = https://dx.vercel.app/essensefromexistence/dx
container = none
pipeline = none
tasks = none
tools:
- cli
- docs
- examples
- packages
- scripts
- style
- tests

[stack.js]
runtime = nodejs
bundler = bun
package-manager = bun
project-manager = pnpm
test-runner = bun
framework = react

[stack.python]
runtime = cpython
project-manager = uv
test-runner = pytest
framework = django










language = JavaScript
name = javascript-lint
source = dx-check
total = 8
version = 0.1.0

[rules.no-console]
category = suspicious

severity = warn
recommended = yes
description = Disallow the use of console
reference = https://dx.dev/rules/no-console

[rules.no-debugger]
category = suspicious
severity = error
recommended = yes
description = Disallow the use of debugger
reference = https://dx.dev/rules/no-debugger

[rules.eqeqeq]
category = suspicious
severity = warn
recommended = yes
description = Require the use of === and !==
reference = https://dx.dev/rules/eqeqeq

[rules.no-unused-vars]
category = correctness
severity = warn
recommended = no
description = Disallow unused variables
reference = https://dx.dev/rules/no-unused-vars

[rules.prefer-const]
category = style
severity = warn
recommended = yes
description = Require const declarations for variables that are never reassigned
reference = https://dx.dev/rules/prefer-const

[rules.no-var]
category = style
severity = warn
recommended = yes
description = Require let or const instead of var
reference = https://dx.dev/rules/no-var

[rules.no-eval]
category = security
severity = error
recommended = no
description = Disallow the use of eval()
reference = https://dx.dev/rules/no-eval

[rules.no-with]
category = suspicious
severity = error
recommended = no
description = Disallow with statements
reference = https://dx.dev/rules/no-with