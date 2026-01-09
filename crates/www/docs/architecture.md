# dx-www Architecture

This document describes the architecture of the dx-www framework, a high-performance web runtime that compiles TSX/JSX to optimized binary artifacts.

## Overview

dx-www transforms React-like components into a binary streaming format (HTIP) that enables:
- **Zero-parse rendering** - Binary format requires no parsing on the client
- **Delta patching** - Incremental updates send only changed bytes
- **Automatic runtime selection** - Micro (338B) or Macro (7.5KB) based on complexity

## System Architecture

```mermaid
flowchart TB
    subgraph Development
        TSX[TSX/JSX Source]
        Config[dx.config.json]
    end

    subgraph Compiler["dx-compiler"]
        Parser[Parser<br/>OXC/Regex]
        Analyzer[Analyzer<br/>Complexity Metrics]
        TreeShaker[Tree Shaker]
        Splitter[Splitter<br/>Templates + Bindings]
        Codegen[Code Generator<br/>HTIP Binary]
    end

    subgraph Artifacts
        HTIP[.htip Binary]
        DXB[.dxb Package]
        Templates[templates.json]
        WASM[app.wasm]
    end

    subgraph Server["dx-server"]
        Router[Axum Router]
        SSR[SSR Engine]
        Delta[Delta Patcher]
        Cache[Binary Cache]
    end

    subgraph Client["Browser"]
        Runtime[WASM Runtime]
        Morph[dx-morph]
        DOM[DOM]
    end

    TSX --> Parser
    Config --> Parser
    Parser --> Analyzer
    Analyzer --> TreeShaker
    TreeShaker --> Splitter
    Splitter --> Codegen
    Codegen --> HTIP
    Codegen --> DXB
    Codegen --> Templates
    Codegen --> WASM

    HTIP --> Cache
    Templates --> SSR
    WASM --> Cache

    Cache --> Router
    SSR --> Router
    Delta --> Router

    Router -->|HTTP/2| Runtime
    Runtime --> Morph
    Morph --> DOM
```

## Compilation Pipeline

The compilation pipeline transforms TSX source through multiple stages:

```mermaid
sequenceDiagram
    participant Source as TSX Source
    participant Parser
    participant Analyzer
    participant Shaker as Tree Shaker
    participant Splitter
    participant Codegen
    participant Output as Binary Output

    Source->>Parser: Parse TSX
    Parser->>Parser: Extract Components
    Parser->>Parser: Extract Imports/Exports
    Parser->>Analyzer: AST

    Analyzer->>Analyzer: Calculate Complexity
    Analyzer->>Analyzer: Select Runtime
    Analyzer->>Shaker: Metrics + Variant

    Shaker->>Shaker: Remove Dead Code
    Shaker->>Splitter: Shaken AST

    Splitter->>Splitter: Extract Templates
    Splitter->>Splitter: Generate Bindings
    Splitter->>Codegen: Templates + Bindings

    Codegen->>Codegen: Build String Table
    Codegen->>Codegen: Generate Opcodes
    Codegen->>Codegen: Sign with Ed25519
    Codegen->>Output: .htip + .dxb
```

## HTIP Binary Format

The Hyper Text Interchange Protocol (HTIP) is a compact binary format:

```mermaid
block-beta
    columns 1
    
    block:header["HEADER (77 bytes)"]
        columns 4
        magic["Magic<br/>DXB1<br/>4 bytes"]
        version["Version<br/>1<br/>1 byte"]
        signature["Ed25519 Signature<br/>64 bytes"]
        counts["Counts<br/>8 bytes"]
    end
    
    block:strings["STRING TABLE (variable)"]
        columns 1
        st["Length-prefixed UTF-8 strings"]
    end
    
    block:templates["TEMPLATE DICTIONARY (variable)"]
        columns 1
        td["Bincode-encoded template definitions"]
    end
    
    block:opcodes["OPCODE STREAM (variable)"]
        columns 1
        os["u8 opcode + bincode payload"]
    end
```

## Request Flow

How a browser request flows through the system:

```mermaid
sequenceDiagram
    participant Browser
    participant Server as dx-server
    participant Cache as Binary Cache
    participant SSR as SSR Engine
    participant Delta as Delta Patcher

    Browser->>Server: GET / (User-Agent)
    
    alt Bot Detected
        Server->>SSR: Render HTML
        SSR->>Server: Full HTML
        Server->>Browser: 200 OK (text/html)
    else Human User
        Server->>Browser: 200 OK (SPA shell)
    end

    Browser->>Server: GET /stream/app
    
    alt Has ETag (returning user)
        Server->>Delta: Generate Patch
        Delta->>Cache: Get versions
        Cache->>Delta: Base + Target
        Delta->>Server: Delta patch
        Server->>Browser: 200 OK (delta)
    else No ETag (new user)
        Server->>Cache: Get binary
        Cache->>Server: Full binary
        Server->>Browser: 200 OK (full)
    end

    Browser->>Browser: WASM Runtime
    Browser->>Browser: Apply to DOM
```

## State Update Flow

How state changes propagate to the DOM:

```mermaid
flowchart LR
    subgraph Component
        State[Component State]
        Dirty[Dirty Bits]
    end

    subgraph Morph["dx-morph"]
        BindingMap[Binding Map]
        Patch[patch()]
        RenderOps[RenderOps]
    end

    subgraph DOM
        Text[Text Nodes]
        Attrs[Attributes]
        Classes[Classes]
        Styles[Styles]
    end

    State -->|Change| Dirty
    Dirty --> BindingMap
    BindingMap --> Patch
    Patch --> RenderOps
    RenderOps -->|OP_TEXT| Text
    RenderOps -->|OP_ATTR| Attrs
    RenderOps -->|OP_CLASS| Classes
    RenderOps -->|OP_STYLE| Styles
```

## Crate Dependencies

```mermaid
graph TD
    subgraph Core["Core Crates"]
        compiler[dx-www-compiler]
        binary[dx-www-binary]
        server[dx-www-server]
        client[dx-www-client]
    end

    subgraph Support["Support Crates"]
        packet[dx-www-packet]
        morph[dx-www-morph]
        cache[dx-www-cache]
        error[dx-www-error]
    end

    subgraph Ecosystem["Ecosystem"]
        auth[dx-www-auth]
        query[dx-www-query]
        sync[dx-www-sync]
        db[dx-www-db]
    end

    compiler --> binary
    compiler --> packet
    server --> binary
    server --> packet
    server --> morph
    client --> binary
    client --> morph
    client --> cache

    server -.->|optional| auth
    server -.->|optional| query
    server -.->|optional| sync
```

## Security Model

```mermaid
flowchart TB
    subgraph Build["Build Time"]
        Sign[Ed25519 Signing]
        Key[Private Key]
    end

    subgraph Transport["Transport"]
        Binary[Signed Binary]
        TLS[HTTPS/TLS]
    end

    subgraph Runtime["Runtime"]
        Verify[Signature Verification]
        PubKey[Public Key<br/>in WASM]
        Reject[Reject Invalid]
    end

    Key --> Sign
    Sign --> Binary
    Binary --> TLS
    TLS --> Verify
    PubKey --> Verify
    Verify -->|Invalid| Reject
    Verify -->|Valid| DOM[Apply to DOM]
```

## Performance Characteristics

| Metric | Value | Notes |
|--------|-------|-------|
| Full payload | ~10 KB | Typical dashboard |
| Delta patch | ~300 bytes | Navigation update |
| First paint | ~40ms | On 4G network |
| Parse time | 0ms | Zero-copy bincode |
| WASM init | ~5ms | One-time cost |

## Directory Structure

```
dx-www/
├── core/           # Compiler library
├── binary/         # HTIP format & delta
├── server/         # Axum-based server
├── client/         # WASM runtime
├── client-tiny/    # Minimal runtime
├── morph/          # DOM diffing
├── cache/          # Browser caching
├── packet/         # Shared types
├── auth/           # Authentication
├── query/          # Data fetching
├── sync/           # Real-time sync
└── examples/       # Example apps
```
