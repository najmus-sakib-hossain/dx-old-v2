# Remote Style Imports

## Overview

dx-style supports importing styles from remote sources using `@` syntax. This enables sharing and reusing styles across projects and teams.

## Import Syntax

### DX Registry Imports

Import styles from the DX style registry:

```html
<!-- Basic import -->
<div class="@username:stylename">
  Content with shared styles
</div>

<!-- Multiple imports -->
<div class="@alice:card-hover @bob:button-primary @charlie:typography">
  Multiple shared styles
</div>
```

### GitHub Imports

Import styles directly from GitHub repositories:

```html
<!-- Basic GitHub import -->
<div class="@github:owner/repo:path/to/style.dxs">
  GitHub styles
</div>

<!-- Nested paths -->
<div class="@github:myorg/design-system:styles/components/button.dxs">
  Component styles
</div>
```

### Version Pinning

Pin imports to specific versions for reproducibility:

```html
<!-- DX Registry with version -->
<div class="@alice:card-hover@1.0.0">
  Pinned to version 1.0.0
</div>

<!-- Semantic versioning -->
<div class="@alice:button@2.1.3">
  Specific version
</div>

<!-- GitHub with git ref -->
<div class="@github:owner/repo:styles/button.dxs@v2.0">
  Pinned to tag v2.0
</div>

<!-- GitHub with branch -->
<div class="@github:owner/repo:styles/button.dxs@main">
  Pinned to main branch
</div>

<!-- GitHub with commit -->
<div class="@github:owner/repo:styles/button.dxs@abc123">
  Pinned to specific commit
</div>
```

## Style Definition Format

Remote styles are defined in DX Serializer format:

```
name=card-hover
version=1.0.0
author=alice
classes=bg-white rounded-lg shadow-md hover:shadow-lg transition-shadow
css[
.card-hover {
  background-color: white;
  border-radius: 0.5rem;
  box-shadow: 0 4px 6px -1px rgba(0,0,0,0.1);
  transition: box-shadow 0.2s ease;
}
.card-hover:hover {
  box-shadow: 0 10px 15px -3px rgba(0,0,0,0.1);
}
]
```

### Required Fields

| Field | Description |
|-------|-------------|
| `name` | Style name (must match import reference) |
| `css` or `classes` | Either raw CSS or utility class list |

### Optional Fields

| Field | Description |
|-------|-------------|
| `version` | Semantic version string |
| `author` | Author username |
| `description` | Style description |
| `tags` | Comma-separated tags for discovery |

## Caching

### Local Cache

Fetched styles are cached locally in `.dx/style/cache/`:

```
.dx/style/cache/
├── dx_alice_card-hover_latest.dxs
├── dx_alice_card-hover_v1.0.0.dxs
├── dx_bob_button_latest.dxs
└── gh_owner_repo_styles_button.dxs_main.dxs
```

### Cache Behavior

1. **Memory cache** - In-memory cache for current session
2. **Disk cache** - Persistent cache in `.dx/style/cache/`
3. **TTL** - Default 1 hour for latest versions
4. **Versioned** - Pinned versions cached indefinitely

### Cache Keys

| Import Type | Cache Key Format |
|-------------|------------------|
| DX Registry (latest) | `dx_{username}_{stylename}_latest` |
| DX Registry (versioned) | `dx_{username}_{stylename}_v{version}` |
| GitHub (default) | `gh_{owner}_{repo}_{path}_main` |
| GitHub (with ref) | `gh_{owner}_{repo}_{path}_ref{ref}` |

## Offline Support

When remote styles are unavailable:

1. **Cache hit** - Use cached version
2. **Cache miss** - Emit error and skip the class
3. **Graceful degradation** - Other classes still work

```html
<!-- If @alice:card-hover is unavailable but cached -->
<div class="@alice:card-hover flex p-4">
  <!-- card-hover from cache, flex and p-4 always work -->
</div>
```

## Rate Limiting

The Remote Importer implements rate limiting:

- **Minimum interval**: 100ms between requests
- **Exponential backoff**: On rate limit errors
- **Batch fetching**: Multiple imports fetched efficiently

## API Usage

### Programmatic Import

```rust
use style::remote::{RemoteImporter, RemoteRef};

// Create importer
let mut importer = RemoteImporter::new(".dx/style/cache");

// Parse reference
let ref_ = RemoteImporter::parse_ref("@alice:card-hover@1.0.0");

// Fetch style
match importer.fetch(&ref_) {
    Ok(style) => {
        println!("Name: {}", style.name);
        println!("CSS: {}", style.css);
    }
    Err(e) => eprintln!("Error: {}", e),
}
```

### Manual Import

```rust
use style::remote::{RemoteImporter, RemoteRef};

let mut importer = RemoteImporter::new(".dx/style/cache");

let content = r#"
name=my-style
version=1.0.0
author=me
classes=flex items-center
css[
.my-style { display: flex; align-items: center; }
]
"#;

let ref_ = RemoteRef::DxRegistry {
    username: "me".to_string(),
    stylename: "my-style".to_string(),
    version: Some("1.0.0".to_string()),
};

importer.import_from_content(&ref_, content)?;
```

## Publishing Styles

### To DX Registry

1. Create a `.dxs` file with your style definition
2. Register at dx.style (coming soon)
3. Publish with `dx style publish`

### To GitHub

1. Create a `.dxs` file in your repository
2. Reference with `@github:owner/repo:path`
3. Tag releases for version pinning

## Best Practices

1. **Pin versions in production** - Use `@1.0.0` suffix for reproducibility
2. **Use semantic versioning** - Follow semver for style updates
3. **Document dependencies** - List remote imports in README
4. **Cache warming** - Pre-fetch styles in CI/CD
5. **Fallback styles** - Provide local fallbacks for critical styles

## Security Considerations

- **Validate sources** - Only import from trusted sources
- **Review CSS** - Check imported CSS for malicious content
- **Pin versions** - Avoid unexpected changes from `latest`
- **Audit cache** - Periodically review cached styles

## Troubleshooting

### Import Not Working

1. Check syntax: `@username:stylename` or `@github:owner/repo:path`
2. Verify network connectivity
3. Check cache: `.dx/style/cache/`
4. Review console for errors

### Cache Issues

```bash
# Clear cache
rm -rf .dx/style/cache/

# Or programmatically
importer.clear_cache();
```

### Version Conflicts

When multiple versions are needed:

```html
<!-- Use different versions in different components -->
<div class="@alice:button@1.0.0">Old button</div>
<div class="@alice:button@2.0.0">New button</div>
```

## Related Documentation

- [CSS Property Support](./CSS_PROPERTY_SUPPORT.md)
- [Theme Generation](./THEME_GENERATION.md)
- [DX Serializer Format](./DX_SERIALIZER.md)
