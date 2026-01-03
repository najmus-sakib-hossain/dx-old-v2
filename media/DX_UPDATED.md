name                = dx
version             = 0.0.1
title               = "Enhanced Developing Experience"
description         = "Orchestrate don't just own your code"
author              = essensefromexistence
workspace           = @/www | @/backend
editors             = neovim | zed | vscode | cursor | antigravity | replit | firebase-studio

[forge]
repository          = https://dx.vercel.app/essensefromexistence/dx
container           = none
pipeline            = none
tasks               = none
items               = cli | docs | examples | packages | scripts | style | tests

[javascript]
runtime             = node
bundler             = bun
package-manager     = bun
project-manager     = pnpm
test-runner         = vitest

[python]
runtime             = cpython
package-manager     = pip
project-manager     = poetry
test-runner         = pytest

[style]
path                = @/style
themes              = dx

[ui]
path                = @/components/ui
components          = button | card | modal | navbar | footer | all

[media]
images              = @/media/images
videos              = @/media/videos
sounds              = @/media/sounds
assets              = @/media/assets

[icon]
path                = @/icons
pack                = Lucide | Hugeicons | all
variant             = default

[font]
path                = @/fonts
default             = Inter | "Jetbrain Mono" | all

[driven]
path                = @/driven

[generator]
path                = @/generator

[scripts]
dev                 = www dev
status              = dx forge status
build               = dx workspace build

[dependencies]
dx-package-1        = 0.0.1
dx-package-2        = 0.0.1

[js.dependencies]
react               = 19.0.1
next                = 16.0.1

[python.dependencies]
django              = latest
numpy               = latest

[i18n.locales]
path                = @/locales
default             = en-US
dev                 = en-US
prod                = all

[i18n.ttses]
path                = @/media/sounds
default             = en-US
dev                 = en-US | bn-BD
prod                = all

Awesome - in nested loop we have totally beated toon!!!
Events Example:
234 tokens, 58 words, 628 characters
```toon
logs[4]:
  - timestamp: "2025-01-15T10:23:45Z"
    level: info
    endpoint: /api/users
    statusCode: 200
    responseTime: 45
  - timestamp: "2025-01-15T10:24:12Z"
    level: error
    endpoint: /api/orders
    statusCode: 500
    responseTime: 120
    error:
      message: Database timeout
      retryable: true
  - timestamp: "2025-01-15T10:25:03Z"
    level: info
    endpoint: /api/products
    statusCode: 200
    responseTime: 32
  - timestamp: "2025-01-15T10:26:47Z"
    level: warn
    endpoint: /api/payment
    statusCode: 429
    responseTime: 5
    error:
      message: Rate limit exceeded
      retryable: true
```
137 tokens, 34 words, 323 characters
```dx
logs(timestamp level endpoint statusCode responseTime error(message retryable))[
"2025-01-15T10:23:45Z" info /api/users 200 45
"2025-01-15T10:24:12Z" error /api/orders 500 120 (Database timeout true)
"2025-01-15T10:25:03Z" info /api/products 200 32
"2025-01-15T10:26:47Z" warn /api/payment 429 5 (Rate limit exceeded true)]
```
Metrics Example: Tabular Data
99 tokens, 5 words, 175 characters
```toon
metrics[4]{date,views,clicks,conversions,revenue}:
  2025-01-01,5200,180,24,2890.5
  2025-01-02,6100,220,31,3450
  2025-01-03,4800,165,19,2100.25
  2025-01-04,5900,205,28,3200
```
89 tokens, 24 words, 165 characters
```dx
metrics(date views clicks conversions revenue)[
2025-01-01 5200 180 24 2890.5
2025-01-02 6100 220 31 3450
2025-01-03 4800 165 19 2100.25
2025-01-04 5900 205 28 3200]
```
158 tokens, 32 words, 392 characters
```toon
orders[2]:
  - orderId: ORD-001
    customer:
      name: Alice Chen
      email: alice@example.com
    items[2]{sku,quantity,price}:
      WIDGET-A,2,29.99
      GADGET-B,1,49.99
    total: 109.97
    status: shipped
  - orderId: ORD-002
    customer:
      name: Bob Smith
      email: bob@example.com
    items[1]{sku,quantity,price}:
      THING-C,3,15
    total: 45
    status: delivered
```
110 tokens, 13 words, 242 characters
```dx
orders(orderId,customer(name,email),items(sku quantity price)[],total,status)[
(ORD-001,(Alice Chen,alice@example.com),[(WIDGET-A 2 29.99)(GADGET-B 1 49.99)],109.97,shipped)
(ORD-002,(Bob Smith,bob@example.com),[(THING-C 3 15)],45,delivered)]
```
123 tokens, 20 words, 286 characters
```toon
context:
  task: Our favorite hikes together
  location: Boulder
  season: spring_2025
friends[3]: ana,luis,sam
hikes[3]{id,name,distanceKm,elevationGain,companion,wasSunny}:
  1,Blue Lake Trail,7.5,320,ana,true
  2,Ridge Overlook,9.2,540,luis,false
  3,Wildflower Loop,5.1,180,sam,true
```
109 tokens, 45 words, 281 characters
```dx
context[task = "Our favorite hikes together" location = Boulder season = spring_2025]
friends = ana luis sam
hikes(id name distanceKm elevationGain companion wasSunny)[
1 "Blue Lake Trail" 7.5 320 ana true
2 "Ridge Overlook" 9.2 540 luis false
3 "Wildflower Loop" 5.1 180 sam true]
```
Here is total version - I am creating this dx serilaizer in rust so please give me details about how to implement our dx seriliazer the most token efficient serialization in the world!!! Please give me a profesional readme about dx serliazer about we use () sign with , in those signs and how we use camelCase keys instead of spaces in table that uses spaces!!! And how we don't use indentaions!!! Put all details professionally in readme for dx-serializer!!!































104 - 78 = 26 tokens | 104 % of 78 = -26.92% fewer tokens
379 - 294 = 85 tokens | 379 % of 294 = -22.43% fewer tokens













I want to create the most token efficient serializer format - current its toon - but I want to beat it with my dx-serializer - I am already wining


509 - 379 = 130 tokens | 509 % of 379 = -25.96% fewer tokens
How about this?
Tokens
77
Characters
243
```dx
dx3 J javascript-lint dx-check 0.1.0
!console 111
!debugger 121
eqeqeq 111 === and !==
!unused-vars 210 unused variables
prefer-const 311 const if never reassigned
!var 311 let or const instead of var
!eval 420 eval()
!with 120 with statements
```

So, for dx serializer I have two suggestions - And one question - llm can't read opcode right?? or not can it see opcode and it it be more accurate??
Toon: 221 tokens 886 characters 58 words
```toon
language: JavaScript
name: javascript-lint
source: dx-check
total: 8
version: 0.1.0

rules[8]{id,rule,prefix,category,severity,recommended,description,ref}:
  1,no-console,js/no-console,suspicious,warn,true,"Disallow the use of console",no-console
  2,no-debugger,js/no-debugger,suspicious,error,true,"Disallow the use of debugger",no-debugger
  3,eqeqeq,js/eqeqeq,suspicious,warn,true,"Require the use of === and !==",eqeqeq
  4,no-unused-vars,js/no-unused-vars,correctness,warn,false,"Disallow unused variables",no-unused-vars
  5,prefer-const,js/prefer-const,style,warn,true,"Require const declarations for variables that are never reassigned",prefer-const
  6,no-var,js/no-var,style,warn,true,"Require let or const instead of var",no-var
  7,no-eval,js/no-eval,security,error,false,"Disallow the use of eval()",no-eval
  8,no-with,js/no-with,suspicious,error,false,"Disallow with statements",no-with
```
Suggestion 1: 77 tokens 308 characters 17 words
```dx
dx1|J|javascript-lint|dx-check|0.1.0|!console,0,0,1,1;!debugger,0,1,1,1;eqeqeq,0,0,1,3,=== and !==;!unused-vars,1,0,0,0,unused variables;prefer-const,2,0,1,2,const declarations for variables that are never reassigned;!var,2,0,1,2,let or const instead of var;!eval,3,1,0,1,eval();!with,0,1,0,0,with statements
```
Suggestion 2: 125 tokens 502 characters 29 words
```dx
JavaScript|javascript-lint|dx-check|0.1.0
@BASE=https://dx.dev/rules/
$A=suspicious $B=style $C=Disallow the use of $D=Require 
no-console|$A|warn|y|$Cconsole
no-debugger|$A|error|y|$Cdebugger
eqeqeq|$A|warn|y|$Dthe use of === and !==
no-unused-vars|correctness|warn|n|Disallow unused variables
prefer-const|$B|warn|y|$Dconst declarations for variables that are never reassigned
no-var|$B|warn|y|$Dlet or const instead of var
no-eval|security|error|n|$Ceval()
no-with|$A|error|n|Disallow with statements
```
Suggestion 3: 65 tokens 260 characters 17 words
```dx
dx2|J|javascript-lint|dx-check|0.1.0|!console,Y;!debugger,c;eqeqeq,4,=== and !==;!unused-vars,B,unused variables;prefer-const,q,const declarations for variables that are never reassigned;!var,q,let or const instead of var;!eval,X,eval();!with,E,with statements
```
Suggestion 4: 63 tokens 252 characters 17 words
```dx
dx2|J|javascript-lint|dx-check|0.1.0|!consoleY;!debuggerc;eqeqeq4:=== and !==;!unused-varsB:unused variables;prefer-constq:const declarations for variables that are never reassigned;!varq:let or const instead of var;!evalX:eval();!withE:with statements
```


Currently toon is more token efficient serializer format in the world - And I want to beat it but the only way to beat it is to use nested array without any indentation and any token consuming symbols - so please tell me how to handle nested items in most token efficient way for llms - should I use ( for dx-serializer to make nested arrays token efficient??
```toon
logs[4]:
  - timestamp: "2025-01-15T10:23:45Z"
    level: info
    endpoint: /api/users
    statusCode: 200
    responseTime: 45
  - timestamp: "2025-01-15T10:24:12Z"
    level: error
    endpoint: /api/orders
    statusCode: 500
    responseTime: 120
    error:
      message: Database timeout
      retryable: true
  - timestamp: "2025-01-15T10:25:03Z"
    level: info
    endpoint: /api/products
    statusCode: 200
    responseTime: 32
  - timestamp: "2025-01-15T10:26:47Z"
    level: warn
    endpoint: /api/payment
    statusCode: 429
    responseTime: 5
    error:
      message: Rate limit exceeded
      retryable: true
















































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