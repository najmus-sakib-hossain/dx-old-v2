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