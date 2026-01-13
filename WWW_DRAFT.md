You did well, but as you can see in DX, we have some tools like style, markdown, serializer, check, icons, font, media, and UI. In DX WWW, we will internally use all of them. We will use DX styles as its like Tailwind CSS but way faster and way less small. About the icon, DX icon can be used to use any icon set free. And about the media and font by using that you can use any type of media available free online instantly, and that goes for the font too. About check, it's a linter and formatter for every language and the fastest linter and formatter. About the UI, it's like shadcn-ui but way faster and way more efficient and has versioning system with DX forge. As you can see, that DX WWW will internally use all DX tools to make it actually the best framework available in 2026. So, like my word, please use all the tools of DX WWW in around DX to make the best framework possible!!!

Now, like the Main DX, I want to make DX WWW framework as a game changer that introduces binary down for web development websites and beats all current best frameworks like Nextjs, Reactjs, Laravel, Django, Flask, etc. I want to make them DX WW to v out from all current frameworks and also v simple and beautiful enough to convince people to use our DX WW. Please use Nuxt like syntax for templating, but obviously put our DX binary don game changing features in them. And how will DX WW use other DX tools internally to make a great development experience. Please give me all sorts of game changing ideas about it. Here it is more about DX!

Dx WWW, will be the best web framework in the world!
It will have reactivity like svelt, simple like nuxtjs and production ready like nextjs!!!

Plan:
```markdown
# DX WWW: The Binary Dawn Web Framework

## 🌟 The Vision

> **"Take what they did right. Remove what they did wrong. Add what nobody imagined."**

| Framework | What They Did Right | What They Did Wrong | DX WWW Solution |
|-----------|--------------------|--------------------|-----------------|
| **Svelte** | Compile-time reactivity | Still has runtime, `$:` is confusing | Pure variable reactivity, zero runtime |
| **Nuxt** | File-based routing, auto-imports | Large bundle, slow hydration | Binary routing, zero hydration |
| **Next.js** | SSR, ISR, edge functions | Too complex, hydration mismatch | Binary streaming, SharedArrayBuffer |
| **React** | Component model | Hooks complexity, GC overhead | No hooks, stack-only allocation |
| **Vue** | SFC, reactivity system | `.value` everywhere, proxy overhead | No `.value`, compile-time tracking |

---

## 📄 The `.dx` File Format

A revolutionary single-file format that combines the best of all worlds:

```dx
// app/pages/index.dx
// ═══════════════════════════════════════════════════════════════════════════
// DX WWW: The Binary Dawn Web Framework
// Single-file format: Script + Template + Styles (all compile to binary)
// ═══════════════════════════════════════════════════════════════════════════

// ┌─────────────────────────────────────────────────────────────────────────┐
// │ SCRIPT SECTION                                                          │
// │ Just JavaScript/TypeScript. No special syntax. No hooks. No decorators. │
// └─────────────────────────────────────────────────────────────────────────┘

// Reactive State - Just variables. Compiled to 8-byte SharedArrayBuffer slots.
let count = 0;
let name = "World";
let items: string[] = [];

// Computed Values - Just expressions. Compiled to dependency-tracked getters.
const doubled = count * 2;
const greeting = `Hello, ${name}!`;
const itemCount = items.length;

// Effects - Just function calls. Compiled to binary reactive subscriptions.
effect(() => {
  console.log(`Count changed to: ${count}`);
});

// Server Functions - "use server" makes it a binary RPC endpoint
async function saveCount() {
  "use server";
  // This code NEVER ships to client. It's a binary endpoint.
  await db.counters.update({ id: 1, value: count });
  return { success: true };
}

async function loadItems() {
  "use server";
  return await db.items.findMany({ limit: 10 });
}

// Client Functions - Regular functions, compiled to binary handlers
function increment() {
  count++;
}

function addItem(text: string) {
  items = [...items, text];
}

// Lifecycle - Simple, obvious names
onMount(() => {
  items = await loadItems();
});

onDestroy(() => {
  // Cleanup
});

// Page Metadata - Compiled to binary manifest
meta({
  title: `${name}'s Counter`,
  description: "A simple counter app",
  layout: "default",
  middleware: ["auth"]
});

<page>
  <!-- ─────────────────────────────────────────────────────────────────────
       TEMPLATE SECTION
       HTML-like syntax with binary expressions. Compiles to HTIP opcodes.
       ───────────────────────────────────────────────────────────────────── -->
  
  <div class="container mx-auto p-8">
    <!-- Text Interpolation - Compiles to binary text node -->
    <h1 class="text-4xl font-bold text-gradient">{greeting}</h1>
    
    <!-- DX Icon - Auto-fetched binary SVG, zero import needed -->
    <icon name="ph:rocket-launch-duotone" class="w-12 h-12 text-primary" />
    
    <!-- DX UI Components - Namespaced, versioned via DX Forge -->
    <ui:card class="mt-8">
      <ui:card.header>
        <ui:card.title>Counter Demo</ui:card.title>
        <ui:card.description>Click to increment</ui:card.description>
      </ui:card.header>
      
      <ui:card.content>
        <!-- Reactive Display - Updates via binary patch, not re-render -->
        <p class="text-6xl font-mono">{count}</p>
        <p class="text-muted">Doubled: {doubled}</p>
        
        <!-- DX Media - Instant optimized image -->
        <img 
          src="dx:media/unsplash/random?query=technology" 
          class="w-full rounded-lg mt-4"
          alt="Random tech image"
        />
      </ui:card.content>
      
      <ui:card.footer class="flex gap-4">
        <!-- Event Binding - Compiles to 4-byte handler reference -->
        <ui:button @click={increment}>
          <icon name="lucide:plus" class="mr-2" />
          Increment
        </ui:button>
        
        <!-- Async Handler - Auto-loading state -->
        <ui:button variant="outline" @click={saveCount}>
          <icon name="lucide:save" class="mr-2" />
          Save to Server
        </ui:button>
      </ui:card.footer>
    </ui:card>
    
    <!-- Conditional Rendering - Compiles to bit-flag check -->
    {#if count > 10}
      <ui:alert variant="warning" class="mt-4">
        <icon name="lucide:alert-triangle" />
        Count is getting high!
      </ui:alert>
    {/if}
    
    <!-- List Rendering - Compiles to pre-allocated ArrayBuffer -->
    <ul class="mt-8 space-y-2">
      {#each items as item, index (item)}
        <li class="flex items-center gap-2">
          <span class="text-muted">{index + 1}.</span>
          <span>{item}</span>
        </li>
      {/each}
    </ul>
  </div>
</page>

<style>
  /* ─────────────────────────────────────────────────────────────────────
     STYLE SECTION
     Two-way CSS communication with DX Extension
     ───────────────────────────────────────────────────────────────────── */
  
  /* Custom class - write once, DX generates atomic equivalents */
  .text-gradient {
    @apply bg-gradient-to-r from-blue-500 to-purple-600;
    @apply bg-clip-text text-transparent;
  }
  
  /* Or use @ to transform custom CSS to atomic classes */
  .custom-card @ {
    /* This gets transformed to atomic classes by DX extension */
    padding: 2rem;
    border-radius: 1rem;
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
    /* DX extension suggests: class="p-8 rounded-2xl bg-gradient-to-br from-indigo-500 to-purple-600" */
  }
</style>
```

---

## 🏗️ Project Structure

```
my-dx-app/
├── dx.config.ts              # Framework configuration
├── app/
│   ├── root.dx               # Root layout (like Nuxt's app.vue)
│   │
│   ├── pages/                # File-based routing
│   │   ├── index.dx          # → /
│   │   ├── about.dx          # → /about
│   │   ├── blog/
│   │   │   ├── index.dx      # → /blog
│   │   │   └── [slug].dx     # → /blog/:slug
│   │   └── users/
│   │       ├── index.dx      # → /users
│   │       ├── [id].dx       # → /users/:id
│   │       └── [...all].dx   # → /users/* (catch-all)
│   │
│   ├── layouts/              # Reusable layouts
│   │   ├── default.dx
│   │   ├── auth.dx
│   │   └── dashboard.dx
│   │
│   ├── components/           # Shared components
│   │   ├── Header.dx
│   │   ├── Footer.dx
│   │   └── UserCard.dx
│   │
│   ├── composables/          # Shared logic (auto-imported)
│   │   ├── useAuth.ts
│   │   └── useTheme.ts
│   │
│   └── server/               # Server-only code
│       ├── api/              # API routes
│       │   ├── users.get.ts  # GET /api/users
│       │   ├── users.post.ts # POST /api/users
│       │   └── users/
│       │       └── [id].get.ts
│       ├── middleware/       # Server middleware
│       └── db.ts             # Database connection
│
├── public/                   # Static files
│   ├── favicon.ico
│   └── robots.txt
│
├── assets/                   # Processed assets
│   ├── styles/               # → dx-style
│   ├── icons/                # → dx-icon (custom icons)
│   └── fonts/                # → dx-font
│
├── content/                  # → dx-markdown (content collections)
│   ├── blog/
│   │   └── hello-world.md
│   └── docs/
│
└── .dx/                      # Binary cache (auto-generated)
    ├── cache/
    │   ├── routes.bin        # Binary trie
    │   ├── styles.bin        # B-CSS
    │   ├── icons.bin         # Binary sprites
    │   └── manifest.dx       # Binary manifest
    └── types/                # Auto-generated types
        └── dx.d.ts
```

---

## 🎨 DX Style: Two-Way CSS Communication

The revolutionary **two-way CSS system** that makes styling intuitive:

### Mode 1: Write Atomic → Get CSS

```dx
<page>
  <!-- Write atomic classes like Tailwind -->
  <div class="flex items-center gap-4 p-8 bg-blue-500 rounded-xl">
    <p>Hello</p>
  </div>
</page>

<style>
  /* DX automatically generates transparent CSS file: */
  /* .dx/generated/atomic.css */
  
  .flex { display: flex; }
  .items-center { align-items: center; }
  .gap-4 { gap: 1rem; }
  .p-8 { padding: 2rem; }
  .bg-blue-500 { background-color: #3b82f6; }
  .rounded-xl { border-radius: 0.75rem; }
  
  /* You can EDIT this file! Changes sync back to your component */
</style>
```

### Mode 2: Write Custom CSS → Get Atomic

```dx
<page>
  <!-- Use custom class -->
  <div class="my-hero-section">
    <p>Hello</p>
  </div>
</page>

<style>
  /* Write custom CSS with @ marker for atomic transformation */
  .my-hero-section @ {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-height: 100vh;
    padding: 4rem 2rem;
    background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  }
  
  /* DX Extension shows inline suggestion:
     💡 Transform to atomic classes?
     class="flex flex-col items-center justify-center min-h-screen py-16 px-8 bg-gradient-to-br from-indigo-500 to-purple-600"
     
     [Accept] [Ignore] [Configure]
  */
</style>
```

### Mode 3: Mixed Mode with Extraction

```dx
<page>
  <!-- Mix atomic and custom -->
  <div class="flex gap-4 my-custom-card">
    <p class="text-lg font-bold">Title</p>
  </div>
</page>

<style>
  /* Custom styles that CAN'T be atomic */
  .my-custom-card {
    /* Keep as custom - no atomic equivalent */
    background: conic-gradient(from 45deg, #f00, #0f0, #00f, #f00);
    clip-path: polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%);
  }
  
  /* Custom styles that CAN be atomic - marked with @ */
  .my-title @ {
    font-size: 1.5rem;      /* → text-2xl */
    font-weight: 700;       /* → font-bold */
    color: #1f2937;         /* → text-gray-800 */
  }
</style>
```

### The Magic: Transparent Generated Files

```
my-dx-app/
├── app/
│   └── pages/
│       └── index.dx              # Your source file
│
└── .dx/
    └── styles/
        ├── atomic.css            # Generated atomic classes (editable!)
        ├── custom.css            # Non-atomic custom styles
        └── index.dx.css.map      # Two-way sync map
```

**The `.dx/styles/atomic.css` file is EDITABLE:**

```css
/* .dx/styles/atomic.css */
/* 🔄 Two-way sync enabled - Edit this file and changes reflect in .dx files */

/* From: app/pages/index.dx */
.flex { display: flex; }
.gap-4 { gap: 1rem; }

/* You can add custom values! */
.gap-4 { 
  gap: 1rem;
  /* Added: gap: 1.25rem; ← This syncs back! */
}

/* You can add new utilities! */
.my-shadow-magic {
  box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.25);
}
/* ↑ Now available in all .dx files as class="my-shadow-magic" */
```

---

## 🔌 DX Tools Integration

### `<icon>` - DX Icon

```dx
// Zero imports. Zero configuration. Just use it.

<page>
  <!-- Heroicons -->
  <icon name="heroicons:rocket-launch" class="w-6 h-6" />
  <icon name="heroicons:rocket-launch-solid" class="w-6 h-6" />
  
  <!-- Phosphor Icons -->
  <icon name="ph:rocket-launch" class="w-6 h-6" />
  <icon name="ph:rocket-launch-duotone" class="w-6 h-6 text-primary" />
  
  <!-- Lucide -->
  <icon name="lucide:rocket" class="w-6 h-6" />
  
  <!-- Simple Icons (brands) -->
  <icon name="simple-icons:github" class="w-6 h-6" />
  <icon name="simple-icons:twitter" class="w-6 h-6" />
  
  <!-- Tabler -->
  <icon name="tabler:rocket" class="w-6 h-6" />
  
  <!-- Material Design -->
  <icon name="mdi:rocket-launch" class="w-6 h-6" />
  
  <!-- Custom icons (from assets/icons/) -->
  <icon name="custom:my-logo" class="w-8 h-8" />
  
  <!-- Dynamic icon name -->
  <icon name={iconName} class="w-6 h-6" />
  
  <!-- With animation -->
  <icon name="lucide:loader" class="w-6 h-6 animate-spin" />
</page>
```

**How it works:**
1. Build time: DX scans all `<icon>` usages
2. Fetches only used icons from CDN or local cache
3. Compiles to binary sprite (single request)
4. Runtime: O(1) lookup by binary ID

### `<ui:*>` - DX UI Components

```dx
// Namespaced components from DX UI library
// Versioned via DX Forge - never breaking changes

<page>
  <!-- Buttons -->
  <ui:button>Default</ui:button>
  <ui:button variant="primary">Primary</ui:button>
  <ui:button variant="secondary">Secondary</ui:button>
  <ui:button variant="outline">Outline</ui:button>
  <ui:button variant="ghost">Ghost</ui:button>
  <ui:button variant="destructive">Destructive</ui:button>
  <ui:button size="sm">Small</ui:button>
  <ui:button size="lg">Large</ui:button>
  <ui:button loading>Loading...</ui:button>
  <ui:button disabled>Disabled</ui:button>
  
  <!-- Cards -->
  <ui:card>
    <ui:card.header>
      <ui:card.title>Card Title</ui:card.title>
      <ui:card.description>Card description</ui:card.description>
    </ui:card.header>
    <ui:card.content>
      <p>Card content goes here</p>
    </ui:card.content>
    <ui:card.footer>
      <ui:button>Action</ui:button>
    </ui:card.footer>
  </ui:card>
  
  <!-- Forms -->
  <ui:form @submit={handleSubmit}>
    <ui:form.field name="email" label="Email" required>
      <ui:input type="email" placeholder="you@example.com" />
    </ui:form.field>
    
    <ui:form.field name="password" label="Password" required>
      <ui:input type="password" />
    </ui:form.field>
    
    <ui:form.field name="role" label="Role">
      <ui:select options={roles} />
    </ui:form.field>
    
    <ui:form.field name="bio" label="Bio">
      <ui:textarea rows={4} />
    </ui:form.field>
    
    <ui:form.field name="newsletter" label="Subscribe to newsletter">
      <ui:checkbox />
    </ui:form.field>
    
    <ui:button type="submit">Submit</ui:button>
  </ui:form>
  
  <!-- Modals -->
  <ui:modal bind:open={showModal}>
    <ui:modal.header>
      <ui:modal.title>Confirm Action</ui:modal.title>
    </ui:modal.header>
    <ui:modal.content>
      <p>Are you sure you want to proceed?</p>
    </ui:modal.content>
    <ui:modal.footer>
      <ui:button variant="ghost" @click={() => showModal = false}>Cancel</ui:button>
      <ui:button variant="destructive" @click={confirmAction}>Confirm</ui:button>
    </ui:modal.footer>
  </ui:modal>
  
  <!-- Dropdown -->
  <ui:dropdown>
    <ui:dropdown.trigger>
      <ui:button variant="outline">
        Options <icon name="lucide:chevron-down" class="ml-2" />
      </ui:button>
    </ui:dropdown.trigger>
    <ui:dropdown.content>
      <ui:dropdown.item @click={edit}>
        <icon name="lucide:edit" class="mr-2" /> Edit
      </ui:dropdown.item>
      <ui:dropdown.item @click={duplicate}>
        <icon name="lucide:copy" class="mr-2" /> Duplicate
      </ui:dropdown.item>
      <ui:dropdown.separator />
      <ui:dropdown.item variant="destructive" @click={deleteItem}>
        <icon name="lucide:trash" class="mr-2" /> Delete
      </ui:dropdown.item>
    </ui:dropdown.content>
  </ui:dropdown>
  
  <!-- Tabs -->
  <ui:tabs default="overview">
    <ui:tabs.list>
      <ui:tabs.trigger value="overview">Overview</ui:tabs.trigger>
      <ui:tabs.trigger value="analytics">Analytics</ui:tabs.trigger>
      <ui:tabs.trigger value="settings">Settings</ui:tabs.trigger>
    </ui:tabs.list>
    <ui:tabs.content value="overview">
      <p>Overview content</p>
    </ui:tabs.content>
    <ui:tabs.content value="analytics">
      <p>Analytics content</p>
    </ui:tabs.content>
    <ui:tabs.content value="settings">
      <p>Settings content</p>
    </ui:tabs.content>
  </ui:tabs>
  
  <!-- Table -->
  <ui:table data={users} columns={columns}>
    <ui:table.column key="name" header="Name" sortable />
    <ui:table.column key="email" header="Email" />
    <ui:table.column key="role" header="Role">
      {#snippet cell(row)}
        <ui:badge variant={row.role === 'admin' ? 'default' : 'secondary'}>
          {row.role}
        </ui:badge>
      {/snippet}
    </ui:table.column>
    <ui:table.column key="actions" header="">
      {#snippet cell(row)}
        <ui:button size="sm" variant="ghost" @click={() => editUser(row)}>
          <icon name="lucide:edit" />
        </ui:button>
      {/snippet}
    </ui:table.column>
  </ui:table>
  
  <!-- Toast (imperative) -->
  <ui:button @click={() => toast.success('Saved successfully!')}>
    Show Toast
  </ui:button>
  
  <!-- More components... -->
  <ui:avatar src={user.avatar} fallback={user.initials} />
  <ui:badge>New</ui:badge>
  <ui:badge variant="destructive">Error</ui:badge>
  <ui:progress value={75} />
  <ui:skeleton class="h-12 w-full" />
  <ui:switch bind:checked={darkMode} />
  <ui:slider bind:value={volume} min={0} max={100} />
  <ui:tooltip content="This is a tooltip">
    <ui:button>Hover me</ui:button>
  </ui:tooltip>
  <ui:popover>
    <ui:popover.trigger>
      <ui:button>Open Popover</ui:button>
    </ui:popover.trigger>
    <ui:popover.content>
      <p>Popover content</p>
    </ui:popover.content>
  </ui:popover>
</page>
```

### `dx:media/*` - DX Media

```dx
<page>
  <!-- Unsplash - Random or specific -->
  <img src="dx:media/unsplash/random?query=technology" alt="Tech" />
  <img src="dx:media/unsplash/photo/abc123" alt="Specific photo" />
  
  <!-- Pexels -->
  <img src="dx:media/pexels/random?query=nature" alt="Nature" />
  
  <!-- Placeholder -->
  <img src="dx:media/placeholder/400x300?text=No+Image" alt="Placeholder" />
  
  <!-- Avatar placeholder -->
  <img src="dx:media/avatar/john-doe" alt="John Doe" />
  <img src="dx:media/avatar?name=Jane+Smith&background=random" alt="Jane" />
  
  <!-- UI Faces -->
  <img src="dx:media/faces/random" alt="Random face" />
  
  <!-- Icons as images -->
  <img src="dx:media/icon/lucide/rocket?color=blue" alt="Rocket" />
  
  <!-- SVG patterns -->
  <div style="background-image: url('dx:media/pattern/topography?color=gray-100')">
    Content with pattern background
  </div>
  
  <!-- Video -->
  <video src="dx:media/video/pexels/nature" autoplay loop muted />
  
  <!-- With optimization options -->
  <img 
    src="dx:media/unsplash/photo/abc123"
    width={800}
    height={600} 
    quality={85}
    format="webp"
    placeholder="blur"
    alt="Optimized image"
  />
</page>
```

**Auto-optimization:**
- Format negotiation (WebP/AVIF)
- Responsive sizes
- Lazy loading
- Blur placeholder
- CDN caching

### DX Font

```dx
// dx.config.ts
export default defineConfig({
  fonts: {
    families: ['Inter', 'Geist', 'JetBrains Mono'],
    subset: true,  // Auto-subset to used characters
    display: 'swap'
  }
})
```

```dx
<page>
  <!-- Just use font-family, DX handles the rest -->
  <h1 class="font-display">Welcome</h1>
  <p class="font-sans">Body text</p>
  <code class="font-mono">const x = 1;</code>
</page>

<style>
  .font-display { font-family: 'Geist', sans-serif; }
  .font-sans { font-family: 'Inter', sans-serif; }
  .font-mono { font-family: 'JetBrains Mono', monospace; }
</style>
```

**Auto-optimization:**
- Character subset based on actual usage
- Variable font axes
- Preloading critical fonts
- Binary font format

### DX Serializer Integration

```dx
// All data is automatically serialized with dx-serializer
// 73% smaller than JSON, binary protocol

async function loadUsers() {
  "use server";
  const users = await db.users.findMany();
  return users;  // Automatically serialized with dx-serializer
}

// Client receives binary, automatically deserialized
let users = await loadUsers();
```

### DX Check Integration

```bash
# Runs automatically in dev mode
dx dev

# Manual check
dx check

# With auto-fix
dx check --fix
```

```dx
// DX Check validates your .dx files:
// ✓ TypeScript type checking
// ✓ Accessibility (a11y) rules
// ✓ Performance hints
// ✓ Best practices
// ✓ Security checks

<page>
  <!-- ⚠️ DX Check warning: Image missing alt text -->
  <img src="photo.jpg" />
  
  <!-- ✓ Fixed -->
  <img src="photo.jpg" alt="Description" />
  
  <!-- ⚠️ DX Check warning: onClick on non-interactive element -->
  <div @click={handleClick}>Click me</div>
  
  <!-- ✓ Fixed -->
  <button @click={handleClick}>Click me</button>
</page>
```

### DX Markdown / Content

```dx
// app/pages/blog/[slug].dx

// Content collection type-safe
import { getContent, getAllContent } from 'dx:content';

let { slug } = params;

// Load markdown as binary, auto-parsed
let post = await getContent('blog', slug);

// For SSG: generate all paths
export async function generateStaticParams() {
  const posts = await getAllContent('blog');
  return posts.map(p => ({ slug: p.slug }));
}

<page>
  <article class="prose">
    <h1>{post.title}</h1>
    <time>{post.date}</time>
    
    <!-- Render markdown content -->
    <content:render data={post} />
  </article>
</page>
```

---

## 🔥 Complete Syntax Reference

### Reactivity

```dx
// ═══════════════════════════════════════════════════════════════════════════
// REACTIVE STATE
// Just variables. No ref(), no useState(), no $state.
// ═══════════════════════════════════════════════════════════════════════════

// Primitives - compiled to 8-byte SharedArrayBuffer slots
let count = 0;
let name = "World";
let isActive = true;

// Objects - compiled to binary struct
let user = { name: "John", age: 30 };

// Arrays - compiled to pre-allocated ArrayBuffer
let items = ["a", "b", "c"];

// ═══════════════════════════════════════════════════════════════════════════
// COMPUTED VALUES
// Just expressions. Automatically tracked by compiler.
// ═══════════════════════════════════════════════════════════════════════════

// Simple computed
const doubled = count * 2;
const greeting = `Hello, ${name}!`;

// Complex computed
const filteredItems = items.filter(i => i.length > 2);
const userDisplay = `${user.name} (${user.age})`;

// ═══════════════════════════════════════════════════════════════════════════
// EFFECTS
// Side effects when dependencies change
// ═══════════════════════════════════════════════════════════════════════════

// Simple effect
effect(() => {
  console.log(`Count is now: ${count}`);
});

// Effect with cleanup
effect(() => {
  const interval = setInterval(() => count++, 1000);
  return () => clearInterval(interval);  // Cleanup function
});

// ═══════════════════════════════════════════════════════════════════════════
// DERIVED STATE
// State derived from async operations
// ═══════════════════════════════════════════════════════════════════════════

// Async derived (auto-suspense)
let users = await fetchUsers();

// With loading state
let { data: posts, loading, error } = await fetch('/api/posts');
```

### Template Syntax

```dx
<page>
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  <!-- TEXT INTERPOLATION -->
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  
  <p>{name}</p>
  <p>{count * 2}</p>
  <p>{greeting}</p>
  <p>{user.name}</p>
  
  <!-- HTML (be careful - XSS risk) -->
  <div>{@html rawHtml}</div>
  
  
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  <!-- ATTRIBUTE BINDING -->
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  
  <!-- Dynamic attribute -->
  <img src={imageUrl} alt={imageAlt} />
  
  <!-- Boolean attribute -->
  <button disabled={isDisabled}>Click</button>
  
  <!-- Class binding -->
  <div class="base {isActive ? 'active' : ''}">...</div>
  <div class={`base ${isActive ? 'active' : ''}`}>...</div>
  
  <!-- Class object syntax -->
  <div class:active={isActive} class:error={hasError}>...</div>
  
  <!-- Style binding -->
  <div style="color: {color}; font-size: {size}px">...</div>
  <div style:color={color} style:font-size="{size}px">...</div>
  
  <!-- Spread attributes -->
  <input {...inputProps} />
  
  
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  <!-- EVENT HANDLING -->
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  
  <!-- Click handler -->
  <button @click={handleClick}>Click</button>
  <button @click={() => count++}>Increment</button>
  
  <!-- With modifiers -->
  <button @click.prevent={handleClick}>Prevent default</button>
  <button @click.stop={handleClick}>Stop propagation</button>
  <button @click.once={handleClick}>Fire once</button>
  <button @click.self={handleClick}>Only if target is self</button>
  
  <!-- Keyboard -->
  <input @keydown.enter={submit} />
  <input @keydown.escape={cancel} />
  <input @keydown.ctrl.s={save} />
  
  <!-- Form -->
  <input @input={handleInput} />
  <input @change={handleChange} />
  <form @submit.prevent={handleSubmit}>...</form>
  
  
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  <!-- TWO-WAY BINDING -->
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  
  <!-- Input binding -->
  <input bind:value={name} />
  <input type="checkbox" bind:checked={isActive} />
  <input type="number" bind:value={count} />
  
  <!-- Select binding -->
  <select bind:value={selectedOption}>
    <option value="a">A</option>
    <option value="b">B</option>
  </select>
  
  <!-- Textarea -->
  <textarea bind:value={content} />
  
  <!-- Component binding -->
  <ui:modal bind:open={showModal} />
  
  
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  <!-- CONDITIONAL RENDERING -->
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  
  <!-- If -->
  {#if condition}
    <p>Condition is true</p>
  {/if}
  
  <!-- If-else -->
  {#if condition}
    <p>True</p>
  {:else}
    <p>False</p>
  {/if}
  
  <!-- If-else if-else -->
  {#if status === 'loading'}
    <ui:spinner />
  {:else if status === 'error'}
    <ui:alert variant="error">{error}</ui:alert>
  {:else if status === 'empty'}
    <p>No data</p>
  {:else}
    <DataDisplay data={data} />
  {/if}
  
  
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  <!-- LIST RENDERING -->
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  
  <!-- Basic list -->
  {#each items as item}
    <li>{item}</li>
  {/each}
  
  <!-- With index -->
  {#each items as item, index}
    <li>{index}: {item}</li>
  {/each}
  
  <!-- With key (for efficient updates) -->
  {#each items as item (item.id)}
    <li>{item.name}</li>
  {/each}
  
  <!-- With destructuring -->
  {#each users as { id, name, email } (id)}
    <li>{name} - {email}</li>
  {/each}
  
  <!-- Empty state -->
  {#each items as item}
    <li>{item}</li>
  {:else}
    <li>No items found</li>
  {/each}
  
  
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  <!-- ASYNC / SUSPENSE -->
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  
  <!-- Await block -->
  {#await fetchUsers()}
    <ui:skeleton />
  {:then users}
    {#each users as user}
      <UserCard {user} />
    {/each}
  {:catch error}
    <ui:alert variant="error">{error.message}</ui:alert>
  {/await}
  
  <!-- Simplified await (just loading + result) -->
  {#await fetchUsers() then users}
    <UserList {users} />
  {/await}
  
  
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  <!-- SLOTS / CHILDREN -->
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  
  <!-- Default slot -->
  <ui:card>
    <p>This goes into the default slot</p>
  </ui:card>
  
  <!-- Named slots -->
  <ui:card>
    {#slot header}
      <h2>Card Title</h2>
    {/slot}
    
    {#slot footer}
      <ui:button>Action</ui:button>
    {/slot}
    
    <p>Default slot content</p>
  </ui:card>
  
  
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  <!-- SNIPPETS (Reusable template blocks) -->
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  
  {#snippet userRow(user)}
    <tr>
      <td>{user.name}</td>
      <td>{user.email}</td>
    </tr>
  {/snippet}
  
  <table>
    {#each users as user}
      {@render userRow(user)}
    {/each}
  </table>
  
  
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  <!-- SPECIAL ELEMENTS -->
  <!-- ═══════════════════════════════════════════════════════════════════ -->
  
  <!-- Head management -->
  <head>
    <title>{pageTitle}</title>
    <meta name="description" content={pageDescription} />
  </head>
  
  <!-- Teleport / Portal -->
  <teleport to="#modal-root">
    <ui:modal>...</ui:modal>
  </teleport>
  
  <!-- Dynamic component -->
  <component is={currentComponent} {...props} />
  
  <!-- Keep-alive (preserve state) -->
  <keep-alive>
    <component is={activeTab} />
  </keep-alive>
</page>
```

### Server Functions

```dx
// ═══════════════════════════════════════════════════════════════════════════
// SERVER FUNCTIONS
// "use server" marks functions as server-only binary RPC endpoints
// ═══════════════════════════════════════════════════════════════════════════

// Database operations
async function getUsers() {
  "use server";
  return await db.users.findMany({
    orderBy: { createdAt: 'desc' }
  });
}

async function createUser(data: CreateUserInput) {
  "use server";
  return await db.users.create({ data });
}

async function updateUser(id: string, data: UpdateUserInput) {
  "use server";
  return await db.users.update({ where: { id }, data });
}

async function deleteUser(id: string) {
  "use server";
  await db.users.delete({ where: { id } });
  return { success: true };
}

// With validation
async function submitForm(formData: FormData) {
  "use server";
  
  const schema = z.object({
    email: z.string().email(),
    name: z.string().min(2),
  });
  
  const data = schema.parse(Object.fromEntries(formData));
  
  return await db.contacts.create({ data });
}

// With auth
async function getSecretData() {
  "use server";
  
  const session = await getSession();
  if (!session) {
    throw new Error('Unauthorized');
  }
  
  return await db.secrets.findMany({
    where: { userId: session.userId }
  });
}

// Server function with revalidation
async function updatePost(id: string, content: string) {
  "use server";
  
  await db.posts.update({
    where: { id },
    data: { content }
  });
  
  // Revalidate cache
  revalidatePath(`/posts/${id}`);
  
  return { success: true };
}
```

### Lifecycle & Hooks

```dx
// ═══════════════════════════════════════════════════════════════════════════
// LIFECYCLE
// Simple, obvious names
// ═══════════════════════════════════════════════════════════════════════════

// Component mounted
onMount(() => {
  console.log('Component mounted');
  
  // Return cleanup function
  return () => {
    console.log('Component unmounting');
  };
});

// Component destroyed
onDestroy(() => {
  console.log('Component destroyed');
});

// Before update
beforeUpdate(() => {
  console.log('About to update');
});

// After update
afterUpdate(() => {
  console.log('Just updated');
});

// ═══════════════════════════════════════════════════════════════════════════
// BUILT-IN COMPOSABLES
// ═══════════════════════════════════════════════════════════════════════════

// Router
const router = useRouter();
const route = useRoute();
const { id } = useParams();
const { q, page } = useSearchParams();

// Navigate
router.push('/users');
router.replace('/login');
router.back();

// Head/SEO
useHead({
  title: 'Page Title',
  meta: [
    { name: 'description', content: 'Page description' }
  ]
});

// Data fetching
const { data, pending, error, refresh } = await useFetch('/api/users');
const { data, execute } = useLazyFetch('/api/users');

// State persistence
const count = useLocalStorage('count', 0);
const session = useSessionStorage('session', null);

// Media queries
const isMobile = useMediaQuery('(max-width: 768px)');
const prefersDark = useMediaQuery('(prefers-color-scheme: dark)');

// Intersection observer
const { ref, isIntersecting } = useIntersectionObserver();

// Window size
const { width, height } = useWindowSize();

// Mouse position
const { x, y } = useMouse();

// Debounce
const debouncedSearch = useDebounce(searchTerm, 300);

// Interval
useInterval(() => fetchData(), 5000);

// Event listener
useEventListener('keydown', handleKeydown);
useEventListener(window, 'resize', handleResize);
```

### Page Configuration

```dx
// ═══════════════════════════════════════════════════════════════════════════
// PAGE METADATA
// Compiled to binary manifest
// ═══════════════════════════════════════════════════════════════════════════

// Basic metadata
meta({
  title: "Page Title",
  description: "Page description",
});

// Layout
meta({
  layout: "dashboard",  // Uses layouts/dashboard.dx
});

// Middleware
meta({
  middleware: ["auth", "admin"],  // Runs auth then admin middleware
});

// Route guards
meta({
  guard: () => {
    const { isAdmin } = useAuth();
    return isAdmin;  // Redirect to 403 if false
  },
  redirectTo: "/unauthorized",
});

// SSR mode
meta({
  ssr: true,         // Enable SSR
  // OR
  prerender: true,   // Static generation
  // OR
  spa: true,         // Client-only
  // OR
  liveview: true,    // LiveView mode (binary WebSocket)
});

// Caching
meta({
  cache: {
    maxAge: 3600,           // 1 hour
    staleWhileRevalidate: 86400,  // 1 day
  },
});

// Full example
meta({
  title: () => `${user.name}'s Profile`,  // Dynamic title
  description: "User profile page",
  layout: "dashboard",
  middleware: ["auth"],
  ssr: true,
  cache: { maxAge: 300 },
  guard: () => !!user,
  redirectTo: "/login",
});
```

---

## 🧩 Component Definition

```dx
// app/components/UserCard.dx
// ═══════════════════════════════════════════════════════════════════════════
// COMPONENT DEFINITION
// ═══════════════════════════════════════════════════════════════════════════

// Props with types and defaults
interface Props {
  user: User;
  variant?: 'default' | 'compact' | 'full';
  showActions?: boolean;
}

let { 
  user, 
  variant = 'default', 
  showActions = true 
}: Props = props;

// Events
const dispatch = createEventDispatcher<{
  edit: User;
  delete: string;
}>();

function handleEdit() {
  dispatch('edit', user);
}

function handleDelete() {
  dispatch('delete', user.id);
}

// Expose methods to parent
export function refresh() {
  // Refresh logic
}

<component>
  <ui:card class="user-card" class:compact={variant === 'compact'}>
    <div class="flex items-center gap-4">
      <ui:avatar src={user.avatar} fallback={user.initials} />
      
      <div class="flex-1">
        <h3 class="font-semibold">{user.name}</h3>
        <p class="text-muted text-sm">{user.email}</p>
      </div>
      
      {#if showActions}
        <div class="flex gap-2">
          <ui:button size="sm" variant="ghost" @click={handleEdit}>
            <icon name="lucide:edit" />
          </ui:button>
          <ui:button size="sm" variant="ghost" @click={handleDelete}>
            <icon name="lucide:trash" class="text-destructive" />
          </ui:button>
        </div>
      {/if}
    </div>
    
    {#if variant === 'full'}
      <ui:separator class="my-4" />
      <div class="grid grid-cols-2 gap-4 text-sm">
        <div>
          <span class="text-muted">Role</span>
          <p>{user.role}</p>
        </div>
        <div>
          <span class="text-muted">Joined</span>
          <p>{formatDate(user.createdAt)}</p>
        </div>
      </div>
    {/if}
    
    <!-- Slot for extra content -->
    <slot />
  </ui:card>
</component>

<style>
  .user-card {
    @apply transition-shadow hover:shadow-lg;
  }
  
  .user-card.compact {
    @apply p-2;
  }
</style>
```

**Usage:**

```dx
<page>
  <UserCard 
    {user} 
    variant="full" 
    @edit={handleEdit}
    @delete={handleDelete}
  >
    <p class="mt-4 text-muted">Extra content via slot</p>
  </UserCard>
</page>
```

---

## 📁 Layout System

```dx
// app/layouts/dashboard.dx
// ═══════════════════════════════════════════════════════════════════════════
// LAYOUT COMPONENT
// ═══════════════════════════════════════════════════════════════════════════

const { user } = useAuth();
const route = useRoute();

let sidebarOpen = true;

<layout>
  <div class="min-h-screen flex">
    <!-- Sidebar -->
    <aside class="w-64 bg-gray-900 text-white" class:hidden={!sidebarOpen}>
      <div class="p-4">
        <icon name="custom:logo" class="w-8 h-8" />
        <span class="ml-2 font-bold">DX App</span>
      </div>
      
      <nav class="mt-8">
        <a 
          href="/dashboard" 
          class="nav-link"
          class:active={route.path === '/dashboard'}
        >
          <icon name="lucide:home" class="mr-2" />
          Dashboard
        </a>
        <a 
          href="/dashboard/users" 
          class="nav-link"
          class:active={route.path.startsWith('/dashboard/users')}
        >
          <icon name="lucide:users" class="mr-2" />
          Users
        </a>
        <a 
          href="/dashboard/settings" 
          class="nav-link"
          class:active={route.path.startsWith('/dashboard/settings')}
        >
          <icon name="lucide:settings" class="mr-2" />
          Settings
        </a>
      </nav>
    </aside>
    
    <!-- Main content -->
    <div class="flex-1 flex flex-col">
      <!-- Header -->
      <header class="h-16 border-b flex items-center justify-between px-4">
        <ui:button variant="ghost" @click={() => sidebarOpen = !sidebarOpen}>
          <icon name="lucide:menu" />
        </ui:button>
        
        <ui:dropdown>
          <ui:dropdown.trigger>
            <ui:avatar src={user.avatar} class="cursor-pointer" />
          </ui:dropdown.trigger>
          <ui:dropdown.content>
            <ui:dropdown.item href="/profile">Profile</ui:dropdown.item>
            <ui:dropdown.item href="/settings">Settings</ui:dropdown.item>
            <ui:dropdown.separator />
            <ui:dropdown.item @click={logout}>Logout</ui:dropdown.item>
          </ui:dropdown.content>
        </ui:dropdown>
      </header>
      
      <!-- Page content (slot) -->
      <main class="flex-1 p-6 bg-gray-50">
        <slot />
      </main>
    </div>
  </div>
</layout>

<style>
  .nav-link {
    @apply flex items-center px-4 py-2 text-gray-300 hover:bg-gray-800 hover:text-white;
  }
  
  .nav-link.active {
    @apply bg-gray-800 text-white border-l-4 border-primary;
  }
</style>
```

---

## 🌐 API Routes

```typescript
// app/server/api/users.get.ts
// GET /api/users

import { defineHandler } from 'dx';

export default defineHandler(async (event) => {
  const query = getQuery(event);
  const { page = 1, limit = 10 } = query;
  
  const users = await db.users.findMany({
    skip: (page - 1) * limit,
    take: limit,
    orderBy: { createdAt: 'desc' }
  });
  
  return users;  // Serialized with dx-serializer
});
```

```typescript
// app/server/api/users.post.ts
// POST /api/users

import { defineHandler, readBody, createError } from 'dx';
import { z } from 'zod';

const CreateUserSchema = z.object({
  email: z.string().email(),
  name: z.string().min(2),
  role: z.enum(['user', 'admin']).default('user'),
});

export default defineHandler(async (event) => {
  const session = await requireAuth(event);  // Throws 401 if not authenticated
  
  const body = await readValidatedBody(event, CreateUserSchema);
  
  // Check if email exists
  const existing = await db.users.findUnique({ where: { email: body.email } });
  if (existing) {
    throw createError({
      statusCode: 400,
      message: 'Email already exists'
    });
  }
  
  const user = await db.users.create({ data: body });
  
  return user;
});
```

```typescript
// app/server/api/users/[id].get.ts
// GET /api/users/:id

import { defineHandler, getRouterParam, createError } from 'dx';

export default defineHandler(async (event) => {
  const id = getRouterParam(event, 'id');
  
  const user = await db.users.findUnique({ where: { id } });
  
  if (!user) {
    throw createError({
      statusCode: 404,
      message: 'User not found'
    });
  }
  
  return user;
});
```

```typescript
// app/server/api/users/[id].patch.ts
// PATCH /api/users/:id

import { defineHandler, getRouterParam, readBody } from 'dx';

export default defineHandler(async (event) => {
  const id = getRouterParam(event, 'id');
  const body = await readBody(event);
  
  const user = await db.users.update({
    where: { id },
    data: body
  });
  
  return user;
});
```

```typescript
// app/server/api/users/[id].delete.ts
// DELETE /api/users/:id

import { defineHandler, getRouterParam } from 'dx';

export default defineHandler(async (event) => {
  const id = getRouterParam(event, 'id');
  
  await db.users.delete({ where: { id } });
  
  return { success: true };
});
```

---

## 🔧 Configuration (dx.config.ts)

```typescript
import { defineConfig } from 'dx';

export default defineConfig({
  // ═══════════════════════════════════════════════════════════════════════
  // App Configuration
  // ═══════════════════════════════════════════════════════════════════════
  app: {
    name: 'My DX App',
    head: {
      title: 'My DX App',
      meta: [
        { charset: 'utf-8' },
        { name: 'viewport', content: 'width=device-width, initial-scale=1' }
      ]
    }
  },
  
  // ═══════════════════════════════════════════════════════════════════════
  // Binary Dawn Configuration
  // ═══════════════════════════════════════════════════════════════════════
  binary: {
    runtime: 'auto',  // 'auto' | 'micro' (338B) | 'macro' (7.5KB)
    protocol: 'hbtp', // Binary transfer protocol
    teleportation: true,
    sharedMemory: true
  },
  
  // ═══════════════════════════════════════════════════════════════════════
  // Rendering
  // ═══════════════════════════════════════════════════════════════════════
  ssr: {
    mode: 'hybrid',  // 'hybrid' | 'spa' | 'ssg' | 'ssr'
    streaming: true,
    botDetection: true
  },
  
  // ═══════════════════════════════════════════════════════════════════════
  // DX Style (B-CSS)
  // ═══════════════════════════════════════════════════════════════════════
  style: {
    preset: 'tailwind',
    theme: {
      colors: {
        primary: '#3b82f6',
        secondary: '#8b5cf6'
      }
    },
    // Two-way CSS sync
    twoWaySync: true,
    // Transparent CSS output directory
    outputDir: '.dx/styles'
  },
  
  // ═══════════════════════════════════════════════════════════════════════
  // DX Icon
  // ═══════════════════════════════════════════════════════════════════════
  icons: {
    sets: ['heroicons', 'lucide', 'phosphor', 'simple-icons'],
    customDir: 'assets/icons',
    defaultSize: 24
  },
  
  // ═══════════════════════════════════════════════════════════════════════
  // DX Font
  // ═══════════════════════════════════════════════════════════════════════
  fonts: {
    families: ['Inter', 'Geist', 'JetBrains Mono'],
    subset: true,
    display: 'swap'
  },
  
  // ═══════════════════════════════════════════════════════════════════════
  // DX Media
  // ═══════════════════════════════════════════════════════════════════════
  media: {
    optimize: true,
    formats: ['webp', 'avif'],
    placeholder: 'blur',
    providers: {
      unsplash: { accessKey: process.env.UNSPLASH_KEY }
    }
  },
  
  // ═══════════════════════════════════════════════════════════════════════
  // DX UI Components
  // ═══════════════════════════════════════════════════════════════════════
  ui: {
    prefix: 'ui',
    theme: 'default'
  },
  
  // ═══════════════════════════════════════════════════════════════════════
  // DX Check (Linter)
  // ═══════════════════════════════════════════════════════════════════════
  check: {
    enabled: true,
    rules: 'recommended',
    autoFix: true
  },
  
  // ═══════════════════════════════════════════════════════════════════════
  // DX Content (Markdown)
  // ═══════════════════════════════════════════════════════════════════════
  content: {
    sources: ['content/'],
    markdown: {
      highlight: true,
      toc: true
    }
  },
  
  // ═══════════════════════════════════════════════════════════════════════
  // Server
  // ═══════════════════════════════════════════════════════════════════════
  server: {
    port: 3000,
    host: '0.0.0.0'
  },
  
  // ═══════════════════════════════════════════════════════════════════════
  // Build
  // ═══════════════════════════════════════════════════════════════════════
  build: {
    analyze: true,
    sourceMaps: 'hidden'
  }
});
```

---

## 🎯 Full Example: E-commerce Dashboard

```dx
// app/pages/dashboard/products/index.dx

import { Product, Category } from '~/types';

// ═══════════════════════════════════════════════════════════════════════════
// STATE
// ═══════════════════════════════════════════════════════════════════════════

let products: Product[] = [];
let categories: Category[] = [];
let selectedCategory = '';
let searchQuery = '';
let sortBy = 'name';
let sortOrder: 'asc' | 'desc' = 'asc';
let showCreateModal = false;
let editingProduct: Product | null = null;

// Computed
const filteredProducts = products
  .filter(p => 
    (!selectedCategory || p.categoryId === selectedCategory) &&
    (!searchQuery || p.name.toLowerCase().includes(searchQuery.toLowerCase()))
  )
  .sort((a, b) => {
    const modifier = sortOrder === 'asc' ? 1 : -1;
    return a[sortBy] > b[sortBy] ? modifier : -modifier;
  });

const totalValue = products.reduce((sum, p) => sum + p.price * p.stock, 0);

// ═══════════════════════════════════════════════════════════════════════════
// SERVER FUNCTIONS
// ═══════════════════════════════════════════════════════════════════════════

async function loadProducts() {
  "use server";
  return await db.products.findMany({
    include: { category: true }
  });
}

async function loadCategories() {
  "use server";
  return await db.categories.findMany();
}

async function createProduct(data: CreateProductInput) {
  "use server";
  const product = await db.products.create({ data });
  revalidatePath('/dashboard/products');
  return product;
}

async function updateProduct(id: string, data: UpdateProductInput) {
  "use server";
  const product = await db.products.update({ where: { id }, data });
  revalidatePath('/dashboard/products');
  return product;
}

async function deleteProduct(id: string) {
  "use server";
  await db.products.delete({ where: { id } });
  revalidatePath('/dashboard/products');
  return { success: true };
}

// ═══════════════════════════════════════════════════════════════════════════
// CLIENT FUNCTIONS
// ═══════════════════════════════════════════════════════════════════════════

function openEditModal(product: Product) {
  editingProduct = product;
}

function closeModal() {
  showCreateModal = false;
  editingProduct = null;
}

async function handleDelete(id: string) {
  if (confirm('Are you sure you want to delete this product?')) {
    await deleteProduct(id);
    products = products.filter(p => p.id !== id);
    toast.success('Product deleted');
  }
}

async function handleSubmit(data: ProductFormData) {
  if (editingProduct) {
    const updated = await updateProduct(editingProduct.id, data);
    products = products.map(p => p.id === updated.id ? updated : p);
    toast.success('Product updated');
  } else {
    const created = await createProduct(data);
    products = [...products, created];
    toast.success('Product created');
  }
  closeModal();
}

// ═══════════════════════════════════════════════════════════════════════════
// LIFECYCLE
// ═══════════════════════════════════════════════════════════════════════════

onMount(async () => {
  [products, categories] = await Promise.all([
    loadProducts(),
    loadCategories()
  ]);
});

// ═══════════════════════════════════════════════════════════════════════════
// METADATA
// ═══════════════════════════════════════════════════════════════════════════

meta({
  title: 'Products | Dashboard',
  layout: 'dashboard',
  middleware: ['auth', 'admin']
});

<page>
  <div class="space-y-6">
    <!-- Header -->
    <div class="flex items-center justify-between">
      <div>
        <h1 class="text-3xl font-bold">Products</h1>
        <p class="text-muted">Manage your product inventory</p>
      </div>
      
      <ui:button @click={() => showCreateModal = true}>
        <icon name="lucide:plus" class="mr-2" />
        Add Product
      </ui:button>
    </div>
    
    <!-- Stats -->
    <div class="grid grid-cols-1 md:grid-cols-4 gap-4">
      <ui:card>
        <ui:card.content class="flex items-center gap-4">
          <div class="p-3 bg-blue-100 rounded-lg">
            <icon name="lucide:package" class="w-6 h-6 text-blue-600" />
          </div>
          <div>
            <p class="text-sm text-muted">Total Products</p>
            <p class="text-2xl font-bold">{products.length}</p>
          </div>
        </ui:card.content>
      </ui:card>
      
      <ui:card>
        <ui:card.content class="flex items-center gap-4">
          <div class="p-3 bg-green-100 rounded-lg">
            <icon name="lucide:dollar-sign" class="w-6 h-6 text-green-600" />
          </div>
          <div>
            <p class="text-sm text-muted">Total Value</p>
            <p class="text-2xl font-bold">${totalValue.toLocaleString()}</p>
          </div>
        </ui:card.content>
      </ui:card>
      
      <ui:card>
        <ui:card.content class="flex items-center gap-4">
          <div class="p-3 bg-yellow-100 rounded-lg">
            <icon name="lucide:alert-triangle" class="w-6 h-6 text-yellow-600" />
          </div>
          <div>
            <p class="text-sm text-muted">Low Stock</p>
            <p class="text-2xl font-bold">
              {products.filter(p => p.stock < 10).length}
            </p>
          </div>
        </ui:card.content>
      </ui:card>
      
      <ui:card>
        <ui:card.content class="flex items-center gap-4">
          <div class="p-3 bg-purple-100 rounded-lg">
            <icon name="lucide:layers" class="w-6 h-6 text-purple-600" />
          </div>
          <div>
            <p class="text-sm text-muted">Categories</p>
            <p class="text-2xl font-bold">{categories.length}</p>
          </div>
        </ui:card.content>
      </ui:card>
    </div>
    
    <!-- Filters -->
    <ui:card>
      <ui:card.content class="flex flex-wrap gap-4">
        <div class="flex-1 min-w-[200px]">
          <ui:input 
            bind:value={searchQuery}
            placeholder="Search products..."
            class="w-full"
          >
            {#slot prefix}
              <icon name="lucide:search" class="text-muted" />
            {/slot}
          </ui:input>
        </div>
        
        <ui:select 
          bind:value={selectedCategory}
          placeholder="All Categories"
          class="w-[200px]"
        >
          <ui:select.option value="">All Categories</ui:select.option>
          {#each categories as cat}
            <ui:select.option value={cat.id}>{cat.name}</ui:select.option>
          {/each}
        </ui:select>
        
        <ui:select 
          bind:value={sortBy}
          class="w-[150px]"
        >
          <ui:select.option value="name">Sort by Name</ui:select.option>
          <ui:select.option value="price">Sort by Price</ui:select.option>
          <ui:select.option value="stock">Sort by Stock</ui:select.option>
        </ui:select>
        
        <ui:button 
          variant="ghost"
          @click={() => sortOrder = sortOrder === 'asc' ? 'desc' : 'asc'}
        >
          <icon 
            name={sortOrder === 'asc' ? 'lucide:arrow-up' : 'lucide:arrow-down'} 
          />
        </ui:button>
      </ui:card.content>
    </ui:card>
    
    <!-- Products Table -->
    <ui:card>
      <ui:table>
        <ui:table.header>
          <ui:table.row>
            <ui:table.head class="w-[80px]">Image</ui:table.head>
            <ui:table.head>Name</ui:table.head>
            <ui:table.head>Category</ui:table.head>
            <ui:table.head class="text-right">Price</ui:table.head>
            <ui:table.head class="text-right">Stock</ui:table.head>
            <ui:table.head>Status</ui:table.head>
            <ui:table.head class="w-[100px]"></ui:table.head>
          </ui:table.row>
        </ui:table.header>
        
        <ui:table.body>
          {#each filteredProducts as product (product.id)}
            <ui:table.row>
              <ui:table.cell>
                <img 
                  src="dx:media/placeholder/80x80?text={product.name[0]}"
                  alt={product.name}
                  class="w-12 h-12 rounded-lg object-cover"
                />
              </ui:table.cell>
              
              <ui:table.cell>
                <div>
                  <p class="font-medium">{product.name}</p>
                  <p class="text-sm text-muted truncate max-w-[200px]">
                    {product.description}
                  </p>
                </div>
              </ui:table.cell>
              
              <ui:table.cell>
                <ui:badge variant="outline">{product.category.name}</ui:badge>
              </ui:table.cell>
              
              <ui:table.cell class="text-right font-mono">
                ${product.price.toFixed(2)}
              </ui:table.cell>
              
              <ui:table.cell class="text-right">
                {product.stock}
              </ui:table.cell>
              
              <ui:table.cell>
                {#if product.stock === 0}
                  <ui:badge variant="destructive">Out of Stock</ui:badge>
                {:else if product.stock < 10}
                  <ui:badge variant="warning">Low Stock</ui:badge>
                {:else}
                  <ui:badge variant="success">In Stock</ui:badge>
                {/if}
              </ui:table.cell>
              
              <ui:table.cell>
                <ui:dropdown>
                  <ui:dropdown.trigger>
                    <ui:button variant="ghost" size="sm">
                      <icon name="lucide:more-horizontal" />
                    </ui:button>
                  </ui:dropdown.trigger>
                  <ui:dropdown.content>
                    <ui:dropdown.item @click={() => openEditModal(product)}>
                      <icon name="lucide:edit" class="mr-2" />
                      Edit
                    </ui:dropdown.item>
                    <ui:dropdown.item>
                      <icon name="lucide:copy" class="mr-2" />
                      Duplicate
                    </ui:dropdown.item>
                    <ui:dropdown.separator />
                    <ui:dropdown.item 
                      variant="destructive"
                      @click={() => handleDelete(product.id)}
                    >
                      <icon name="lucide:trash" class="mr-2" />
                      Delete
                    </ui:dropdown.item>
                  </ui:dropdown.content>
                </ui:dropdown>
              </ui:table.cell>
            </ui:table.row>
          {:else}
            <ui:table.row>
              <ui:table.cell colspan={7} class="text-center py-12">
                <icon name="lucide:package-x" class="w-12 h-12 mx-auto text-muted mb-4" />
                <p class="text-muted">No products found</p>
                <ui:button 
                  variant="outline" 
                  class="mt-4"
                  @click={() => { searchQuery = ''; selectedCategory = ''; }}
                >
                  Clear Filters
                </ui:button>
              </ui:table.cell>
            </ui:table.row>
          {/each}
        </ui:table.body>
      </ui:table>
    </ui:card>
    
    <!-- Create/Edit Modal -->
    <ui:modal bind:open={showCreateModal || !!editingProduct} @close={closeModal}>
      <ui:modal.header>
        <ui:modal.title>
          {editingProduct ? 'Edit Product' : 'Create Product'}
        </ui:modal.title>
        <ui:modal.description>
          {editingProduct 
            ? 'Update the product information below' 
            : 'Fill in the details to create a new product'
          }
        </ui:modal.description>
      </ui:modal.header>
      
      <ui:modal.content>
        <ProductForm 
          product={editingProduct}
          categories={categories}
          @submit={handleSubmit}
          @cancel={closeModal}
        />
      </ui:modal.content>
    </ui:modal>
  </div>
</page>

<style>
  /* Custom styles with @ for atomic transformation */
  .product-card @ {
    transition: all 0.2s ease;
  }
  
  .product-card:hover @ {
    transform: translateY(-2px);
    box-shadow: 0 10px 40px rgba(0, 0, 0, 0.1);
  }
</style>
```

---

## 🚀 CLI Commands

```bash
# Create new project
dx create my-app
dx create my-app --template dashboard
dx create my-app --template blog
dx create my-app --template saas

# Development
dx dev                    # Start dev server
dx dev --port 4000       # Custom port
dx dev --https           # Enable HTTPS

# Building
dx build                  # Production build
dx build --analyze       # With bundle analysis
dx preview               # Preview production build

# DX UI Components
dx ui add button          # Add component
dx ui add card modal     # Add multiple
dx ui list               # List available
dx ui update             # Update to latest

# DX Icons
dx icon add heroicons    # Add icon set
dx icon search "arrow"   # Search icons
dx icon list             # List all

# DX Fonts
dx font add inter        # Add font
dx font analyze          # Analyze usage
dx font subset           # Optimize fonts

# DX Media
dx media optimize        # Optimize all images

# DX Check
dx check                 # Run linter
dx check --fix          # Auto-fix issues
dx fmt                   # Format code

# Content
dx content build        # Build content
dx content validate     # Validate

# Database
dx db migrate           # Run migrations
dx db seed              # Seed data
dx db types             # Generate types

# Deployment
dx deploy               # Auto-detect platform
dx deploy --platform vercel
dx deploy --platform cloudflare

# Utilities
dx info                 # Project info
dx clean                # Clean cache
dx upgrade              # Update DX
dx doctor               # Diagnose issues
```

---

## 🏆 Why DX WWW is the Best

| Feature | Next.js | Nuxt | SvelteKit | **DX WWW** |
|---------|---------|------|-----------|------------|
| **Bundle Size** | 140KB | 85KB | 45KB | **7.5KB** |
| **First Paint** | 400ms | 300ms | 200ms | **30ms** |
| **Reactivity** | Runtime hooks | Runtime proxy | Compile-time | **Pure compile-time** |
| **Hydration** | Full hydration | Partial | Partial | **Zero hydration** |
| **CSS** | CSS-in-JS/modules | Scoped CSS | Scoped CSS | **B-CSS (binary)** |
| **Icons** | Manual import | Plugin | Plugin | **Built-in, binary** |
| **Media** | Manual | Plugin | Plugin | **Built-in, optimized** |
| **Fonts** | Manual | Plugin | Plugin | **Built-in, subset** |
| **Linting** | ESLint | ESLint | ESLint | **100x faster** |
| **Data Format** | JSON | JSON | JSON | **73% smaller** |
| **DX** | Complex | Simple | Good | **Perfect** |

---

## 🌟 The DX WWW Philosophy

> **"Write code like it's 2030, but ship it today."**

1. **Just Variables** - No hooks, no `.value`, no `$:`. Just JavaScript variables.
2. **Just Templates** - HTML you already know, with minimal syntax additions.
3. **Just CSS** - Write it your way, DX handles the rest.
4. **Just Fast** - Binary everything, zero overhead.
5. **Just Works** - Batteries included, no configuration hell.

**DX WWW: The best web framework for 2026 and beyond.**
```

```markdown
# Dx: The Binary-First Development Experience

[![Rust](https://img.shields.io/badge/Rust-2024_Edition-orange.svg)](https://www.rust-lang.org/)
[![WASM](https://img.shields.io/badge/WebAssembly-Binary-blue.svg)](https://webassembly.org/)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

> **"Binary Everywhere. Zero Parse. Zero GC. Zero Hydration."**  
> A revolutionary full-stack development platform built entirely in Rust, replacing the JavaScript ecosystem with binary-first architecture.

**Dx** is not just a web framework—it's a complete development platform that replaces React, Next.js, Bun, npm, and the entire JavaScript toolchain with a unified binary-first system. Built from the ground up in Rust, Dx delivers unprecedented performance through WebAssembly, binary protocols, and compile-time optimization.

## 🏆 Record-Breaking Achievements

### 🔥 Binary Dawn: The Fastest Web Framework Architecture (December 22, 2025)
**dx-reactor delivers unprecedented I/O performance through revolutionary architecture:**

| Metric | Target | Comparison | Status |
|--------|--------|------------|--------|
| **HTTP Mode** | 2,500,000+ RPS | ~4x faster than Actix-web | 🎯 Target |
| **HBTP Mode** | 5,000,000+ RPS | Binary protocol, zero parsing | 🎯 Target |
| **p99 Latency** | < 100μs | Sub-millisecond responses | 🎯 Target |
| **Cache Access** | < 0.1ms | Sub-millisecond database cache | 🎯 Target |

**Key Innovations:**
- **Cross-Platform I/O:** Unified Reactor trait (io_uring on Linux, kqueue on macOS, IOCP on Windows)
- **Thread-per-Core:** Zero lock contention through CPU-pinned workers with local queues
- **HBTP Protocol:** 8-byte binary headers replacing HTTP, O(1) route lookup
- **Memory Teleportation:** Zero-copy serialization between Rust server and WASM client
- **Compiler-Inlined Middleware:** Zero runtime overhead through compile-time inlining

**See:** [dx-reactor README](crates/dx-reactor/README.md) | [Binary Dawn Design](.kiro/specs/binary-dawn/design.md)

### 🌟 Binary Dawn Features: 25 Revolutionary Web Framework Features (December 22, 2025)
**dx-www now includes 25 binary-first features with 328 passing tests:**

| Feature | Performance | Comparison | Status |
|---------|-------------|------------|--------|
| **Compile-Time Reactivity** | 0.001ms/update | 100x faster than Svelte | ✅ Complete |
| **Binary Animations** | 0.1ms/frame | 20x faster than Framer Motion | ✅ Complete |
| **Server Components** | 12 bytes/user | 16x smaller than RSC | ✅ Complete |
| **Instant Resumability** | 0.01ms resume | 1000x faster than Qwik | ✅ Complete |
| **Binary Islands** | 500B minimum | 10x smaller than Astro | ✅ Complete |
| **O(1) Teleport** | 0.01ms | 50x faster than React Portal | ✅ Complete |
| **Binary Router** | 0.001ms lookup | 100x faster than Next.js | ✅ Complete |
| **XOR Rollback** | 0.01ms | 50x faster than TanStack | ✅ Complete |
| **Binary LiveView** | 8 bytes/patch | 6x smaller than Phoenix | ✅ Complete |
| **Ring Buffer Jobs** | 16 bytes/job | 60x smaller than Sidekiq | ✅ Complete |

**All 25 Features:**
1. Compile-Time Reactivity (8-byte ReactiveSlot)
2. Binary Animations (SIMD easing curves)
3. Binary Server Components (BinaryFragment)
4. Instant Resumability (SharedArrayBuffer)
5. Binary Serializable Closures (4-byte HandlerRef)
6. Binary Islands Architecture (u64 bitfield)
7. Compile-Time DI (zero runtime cost)
8. SharedArrayBuffer Keep-Alive
9. O(1) Teleport/Portals (4-byte TeleportOp)
10. Binary Control Flow Opcodes
11. Bit-Flag Suspense (u64 loading_flags)
12. Binary Streaming SSR
13. Grouped Handler Code Splitting
14. Three-Tier Progressive Enhancement
15. Binary Trie Router
16. Binary Schema Form Actions
17. XOR-Based Optimistic Rollback
18. Pre-Compiled View Transitions
19. Memory-Mapped Content Collections
20. Binary LiveView Patches
21. Schema-Driven Admin Generation
22. Binary Ring Buffer Jobs
23. Pre-Computed Cron Scheduling
24. Compile-Time Inlined Guards
25. Compile-Time Type Safety (BinarySchema)

**See:** [Binary Dawn Features Design](.kiro/specs/framework/design.md) | [Implementation Tasks](.kiro/specs/framework/tasks.md)

### 🎯 Complete Victory Over Bun (December 17, 2025)
**DX has beaten Bun in ALL 4 critical development systems:**

| System | Bun Baseline | DX Performance | **Speedup** | Status |
|--------|--------------|----------------|-------------|--------|
| **JS Bundler** | 38.53ms | 10.05ms | **3.8x faster** | ✅ Verified |
| **JS Runtime** | Baseline | 10.59x average | **10.59x faster** | ✅ Verified |
| **Test Runner** | Baseline | 26x faster | **26x faster** | ✅ Verified |
| **Package Manager** | 0.62s | 0.036s (warm) | **17.2x faster** | ✅ Verified |
**See:** [Complete Victory Over Bun](docs/COMPLETE_VICTORY_OVER_BUN.md) - Full benchmarks and verification

### dx-js-runtime: **10.59x Faster Than Bun**
- **Average Performance:** 10.59x faster than Bun across 19 comprehensive tests
- **Peak Performance:** 80.03x faster on TypeScript (vs Bun's compilation overhead)
- **Consistency:** 6-7x faster on JavaScript, 100% success rate across 228 benchmark runs
- **Architecture:** Stack-only execution (no GC), output optimization, constant folding
- **See:** [How We Achieved 10x](docs/HOW_WE_ACHIEVED_10X.md) | [Benchmarks](docs/FINAL_BENCHMARK_RESULTS.md)

### serializer: **LLM-Optimized Data Format** (73.3% Token Savings)

**Token Efficiency by Model** (tested on 7 real-world JSON datasets):

| Model           | Avg Original | Avg DX | Avg Savings |
|-----------------|--------------|--------|-------------|
| GPT-4o          | 5,496        | 1,465  | **73.3%**   |
| o1              | 5,496        | 1,465  | **73.3%**   |
| Claude Sonnet 4 | 5,785        | 1,541  | **73.4%**   |
| Gemini 3        | 6,281        | 1,674  | **73.3%**   |

**Per-File Results:**

| File                | Original | DX    | Savings |
|---------------------|----------|-------|---------|
| event-logs.json     | 4,980    | 170   | **96.6%** |
| nested.json         | 8,728    | 846   | **90.3%** |
| analytics.json      | 2,383    | 544   | **77.2%** |
| tabular.json        | 5,263    | 1,692 | **67.9%** |
| nested-config.json  | 719      | 251   | **65.1%** |
| github.json         | 10,905   | 5,287 | **51.5%** |

- **vs JSON:** −73.3% tokens average (best: 96.6% on event logs)
- **vs TOON:** −25.0% tokens (11,994 vs 15,991)
- **Triple Format System:** LLM format (disk) + Human V3 (editor) + Machine binary (cache)
- **UTF-8 Validation:** Comprehensive validation with byte offset errors
- **Platform I/O:** Async I/O with io_uring (Linux), kqueue (macOS), IOCP (Windows)
- **See:** [Serializer README](crates/serializer/README.md) | [DX ∞ SINGULARITY](docs/DX_SERIALIZER_VS_FLATBUFFERS_PROTOBUF.md)

### dx-markdown: **Context Compiler for LLMs** (42.9% Token Savings)

**Token Efficiency by Tokenizer** (tested on 6 markdown files):

| Tokenizer | Tokens Before | Tokens After | Savings |
|-----------|---------------|--------------|---------|
| cl100k    | 20,696        | 11,811       | **42.9%** |
| o200k     | 20,724        | 11,628       | **43.9%** |
| p50k      | 23,474        | 13,096       | **44.2%** |
| claude    | 20,696        | 11,811       | **42.9%** |

**Per-File Results (cl100k):**

| File                    | Category     | Before | After | Savings |
|-------------------------|--------------|--------|-------|---------|
| token-efficiency.md     | Table-heavy  | 2,026  | 717   | **64.6%** |
| token-efficiency-full.md| Table-heavy  | 2,508  | 948   | **62.2%** |
| benchmark-results.md    | Table-heavy  | 2,267  | 875   | **61.4%** |
| TOON.md                 | Badge-heavy  | 11,586 | 7,397 | **36.2%** |

- **Table-heavy files:** 50.8% average savings
- **Badge-heavy files:** 29.7% average savings
- **Tables → DX Serializer:** SPACE-separated format with `:N` length prefix
- **See:** [DX Markdown README](crates/markdown/README.md)

### dx-js-bundler: **3.8x Faster Than Bun** ✅ PRODUCTION READY
- **Performance:** 10.05ms (DX) vs 38.53ms (Bun) average = **3.8x faster**
- **SIMD Optimization:** AVX2 pattern matching for imports/exports (~0.6ms)
- **Binary Cache:** Zero-copy serialization for instant warm builds
- **Transform Pipeline:** TypeScript stripping + JSX preservation + minification
- **Output Validation:** Identical output size, all tests passed (node --check verified)
- **Status:** Production ready for Jan 1, 2026
- **Bonus - Fusion Mode:** 0.7ms bundling (71x faster) using pre-compiled `.dxm` modules
- **See:** [Complete Victory](docs/COMPLETE_VICTORY_OVER_BUN.md) | [Fusion Benchmark](docs/DX_FUSION_BENCHMARK_DEC17.md)

### dx-check: **Binary-First Linter (Phase 3 Complete)** ✅ NEW
- **vs ESLint:** 100-200x faster (verified)
- **vs Biome:** 5-8x faster (verified: 7.6x single, 4.9x multi)
- **Rule Loading:** 0.70ns (hardware limit via dx-serializer)
- **Languages:** 15 supported (JS/TS/Py/Go/Rust/PHP/MD/TOML/Kt/C/C++/JSON/CSS/HTML/YAML)
- **Rules:** 270+ unified in binary format
- **Hot-Reload:** File-based .dxs system with <50ms recompilation
- **Architecture:** Binary Rule Fusion Engine, SIMD Scanner (AVX2), File Watcher
- **Commands:** `dx-check`, `dx-check rule generate`, `dx-check watch`
- **Status:** Phase 3 complete - File-based rule system with hot-reload
- **See:** [dx-check README](crates/check/README.md) | [Phase 3 Progress](crates/check/PHASE3_PROGRESS.md) | [Roadmap](crates/check/ROADMAP.md)

### dx-www: **338 Bytes to 7.5 KB Runtime**
- **Dual-Core Codegen:** Micro (raw FFI, 338B) + Macro (HTIP templates, 7.5KB)
- **HTIP Rendering:** Native `cloneNode()` instead of Virtual DOM diffing
- **Intelligent Compiler:** Automatically selects optimal runtime based on app complexity
- **Performance:** 27-33x faster than React on first load (30ms vs 5.2s)

### dx-style: **Binary CSS (B-CSS)** — Internal Use Ready
- **98% size reduction:** Integer class IDs vs text CSS
- **80x faster:** Binary lookups vs text parsing  
- **Zero-copy:** Binary Dawn CSS format with memory-mapped styles
- **DX Serializer:** Unified serialization (20%+ smaller than FlatBuffers)
- **Auto-Grouping:** Automatic pattern detection with Jaccard similarity
- **706 tests:** 21+ property-based test modules with proptest
- **Status:** Ready for DX ecosystem integration, not yet published to crates.io

## Key Features

### 🚀 Complete Replacement Ecosystem
- **React/Next.js → dx-www:** Binary web runtime with HTIP protocol
- **Bun/Node.js → dx-js-runtime:** 10x faster JavaScript/TypeScript execution
- **npm/pnpm → dx-package-manager:** Binary package format (50x target)
- **ESLint/Biome → dx-check:** Binary-first linter (100x faster than ESLint)
- **Tailwind → dx-style:** Binary CSS with integer class IDs
- **JSON → serializer:** LLM format (73.3% token savings, best: 96.6%)
- **Markdown → dx-markdown:** Context Compiler for LLMs (42.9% token savings)

### 🛠️ VS Code Extension
- **vscode-dx-serializer:** Seamless `.dx` file and `dx` filename editing with Human Format V3
- **Triple Format System:** LLM format (disk) + Human V3 (editor) + Machine binary (cache)
- **Universal Converter:** Auto-convert JSON, YAML, TOML, CSV to DX format
- **Section Order Preservation:** Reorder sections in editor, preserved on save
- **Syntax Highlighting:** Professional colors (pink keys, green values, blue headers)
- **File Support:** Handles both `.dx` extension files AND files named exactly `dx` (no extension)
- **Cache Generation:** Automatic `.dx/cache/dx.human` (text) and `.dx/cache/dx.machine` (binary)
- **Auto-Save Compatible:** Grace period prevents saving incomplete code during typing
- **Real-time Validation:** Immediate syntax error feedback with actionable hints
- **Install:** `kiro --install-extension crates/vscode-dx-serializer/vscode-dx-serializer-0.1.0.vsix`

### ⚡ Zero-Cost Abstractions
- **Zero Parse:** Binary formats eliminate text parsing overhead
- **Zero GC:** Stack-only allocation, SharedArrayBuffer for state
- **Zero Hydration:** Resumable state snapshots, instant page transitions
- **Zero Virtual DOM:** Direct DOM manipulation via HTIP cloning

### 🛡️ Security & Type Safety
- **Compile-Time Validation:** dx-form, dx-guard, dx-a11y audit at build time
- **Capability-Based Security:** Memory-safe architecture with Ed25519 signing
- **XSS Prevention:** Input sanitization before DOM access (mathematically impossible in strict mode)

### 🌍 Production-Ready Stack
- **Full-Stack:** Client (WASM), Server (Axum), Database (PostgreSQL), Auth (Ed25519)
- **Internationalization:** i18n with translation and text-to-speech
- **Offline-First:** dx-offline with CRDT sync, dx-sync WebSocket protocol
- **Developer Experience:** dx-cli orchestrator, dx-debug DevTools bridge, dx-check linter

## Performance Benchmarks

| Framework/Tool | Metric | Traditional | **Dx** | Improvement |
|---------------|--------|-------------|--------|-------------|
| **Web Runtime** | Bundle Size | 140 KB (React) | **338 bytes** | 413x smaller |
| | First Paint | ~400ms (Next.js) | **30ms** | 13x faster |
| | 10K Row Update | ~1.5s (React) | **4ms** | 375x faster |
| **JavaScript Runtime** | Average Speed | Bun baseline | **10.59x faster** | 10.59x faster |
| | TypeScript | Bun baseline | **80.03x faster** | 80.03x faster |
| | Cold Start | ~50ms (Bun) | **<3ms** | 16x faster |
| **Linter** | Speed vs ESLint | ESLint baseline | **100-200x faster** | 100-200x faster |
| | Speed vs Biome | Biome 2.2.0 | **7.6x faster** | ✅ Verified |
| | Multi-file | Biome 2.2.0 | **4.9x faster** | ✅ Verified |
| **Serialization (LLM)** | Tokens vs JSON | JSON baseline | **73.3% savings** | −73.3% |
| | Best case | event-logs.json | **96.6% savings** | −96.6% |
| **Markdown (LLM)** | Token savings | Markdown baseline | **42.9% savings** | −42.9% |
| | Table-heavy files | Markdown baseline | **50.8% savings** | −50.8% |
| **CSS System** | Payload | 100 KB (Tailwind) | **2 KB** | 50x smaller |
| | Apply Speed | Baseline | **80x faster** | 80x faster |

### Real-World Impact
- **Bandwidth @ 100M req/day:** JSON: 69.9 GB | DX ∞: 18.6 GB (**73% reduction, $6,156/year savings**)
- **Mobile Performance:** 30ms first paint vs 400ms (13x faster on 3G networks)
- **Server Costs:** Binary streaming reduces compute by 95% vs JSON parsing

## Latest Updates (Dec 29, 2025)

**✅ DX-STYLE INTERNAL USE READY**
- **DX Serializer Integration:** Replaced FlatBuffers with unified dx-serializer (20%+ smaller)
- **Auto-Grouping:** Automatic pattern detection with Jaccard similarity clustering
- **Binary Dawn CSS:** Zero-copy binary format with varint encoding and checksum validation
- **706 Tests:** 21+ property-based test modules with comprehensive coverage
- **Status:** Ready for DX ecosystem, not yet published to crates.io
- **See:** [dx-style README](crates/style/README.md)

## Previous Updates (Dec 28, 2025)

**✅ DX-MEDIA PRODUCTION READY**
- **Property Tests:** 51 property-based tests covering correctness guarantees
- **Unit Tests:** 240+ unit tests with comprehensive coverage
- **Security:** SSRF prevention, filename sanitization, content-type verification
- **Resilience:** Circuit breaker, rate limiting, retry logic
- **Benchmarks:** Performance documented with criterion benchmark suite
- **See:** [dx-media README](crates/media/README.md) | [Production Ready Spec](.kiro/specs/dx-media-production-ready/tasks.md)

## Previous Updates (Dec 26, 2025)

**✅ BATTLE HARDENING: SERIALIZER SECURITY COMPLETE**
- **Input Validation:** 100 MB size limit, 1000 level recursion limit, 10M row table limit
- **Defensive Errors:** New error types (InputTooLarge, RecursionLimitExceeded, TableTooLarge)
- **Property Testing:** 38 correctness properties (up from 21) covering security, thread safety, compression
- **See:** [Serializer README](crates/serializer/README.md) | [Battle Hardening Spec](.kiro/specs/serializer-battle-hardening/tasks.md)

**✅ QUANTUM ENTANGLEMENT: SERIALIZER PHASE 6 COMPLETE**
- **UTF-8 Validation:** Comprehensive validation with byte offset errors for all string parsing
- **Platform-Specific I/O:** Async file operations with io_uring (Linux), kqueue (macOS), IOCP (Windows)
- **Token Efficiency:** 3x+ better than TOON for datasets with 100+ records
- **Clippy Fixes:** Reduced warnings from 63 to 39 with automated fixes
- **See:** [Serializer README](crates/serializer/README.md) | [Quantum Entanglement Spec](.kiro/specs/dx-serializer-quantum-entanglement/tasks.md)

## Previous Updates (Dec 21, 2025)

**🔥 BINARY DAWN: THE FASTEST WEB FRAMEWORK ARCHITECTURE**
- **dx-reactor:** Cross-platform I/O reactor with io_uring (Linux), kqueue (macOS), IOCP (Windows)
- **dx-db-teleport:** Reactive database caching with Postgres NOTIFY invalidation
- **Performance Targets:** 2.5M+ RPS HTTP, 5M+ RPS HBTP, <100μs p99 latency, <0.1ms cache access
- **Key Innovations:** Thread-per-core, HBTP binary protocol, memory teleportation, compiler-inlined middleware
- **Test Coverage:** 63 property-based tests + 11 integration tests
- **See:** [dx-reactor README](crates/dx-reactor/README.md) | [dx-db-teleport README](crates/dx-db-teleport/README.md)

**✅ Workspace Restructure (Tooling Alignment - Dec 19, 2025)**
- Moved **i18n** and **serializer** into the **Dx Tools** category (no dx-www prefix) to reflect their cross-cutting use.
- Removed the local `crates/oxc` checkout; the workspace now consumes upstream `oxc_parser` from crates.io directly.

**✅ PRODUCTION READY: WORKSPACE COMPILES CLEANLY**
- **Status:** `cargo check --workspace` passes with 0 errors
- **Formatting:** `cargo fmt --all` applied, all files formatted
- **Linting:** `cargo clippy --workspace` passes (warnings only, no errors)
- **Crate Count:** 47 specialized crates in unified workspace

**🎉 DRIVEN CRATE COMPLETE: AI-ASSISTED DEVELOPMENT ORCHESTRATOR**
- **Status:** ✅ 160/160 tests passing, zero warnings, production ready
- **Modules:** 6 complete (Binary, Fusion, Streaming, Security, State, CLI)
- **Features:** DX ∞ format (73% smaller), Ed25519 signing, 71x faster templates, 95% bandwidth savings
- **CLI Commands:** Sign, Benchmark, Cache management
- **Performance:** 300x faster rule loading, O(1) lookups, SIMD verification
- **See:** [Driven Complete](docs/DRIVEN_COMPLETE.md) | [Architecture](crates/driven/ARCHITECTURE.md)

**🏆 dx-js-runtime: 10.59x FASTER THAN BUN (VERIFIED)**
- **Performance:** 10.59x average | 80.03x peak (TypeScript) | 6-7x consistent JS
- **Verification:** 19 tests, 228 runs, 100% success rate, zero failures
- **Architecture:** Stack-only (no GC), output optimization, constant folding
- **Production Ready:** Clean build, zero warnings, comprehensive docs
- **See:** [How We Achieved 10x](docs/HOW_WE_ACHIEVED_10X.md) | [Benchmarks](docs/FINAL_BENCHMARK_RESULTS.md) | [Victory Report](docs/VICTORY_REPORT.md)

**✅ dx-package-manager: THE BINARY PACKAGE REVOLUTION (VERIFIED)**
- **Target:** 50x faster than Bun's package manager
- **Philosophy:** Binary-first (DXP format, DXRP protocol, DXL lock files)
- **Key Innovations:**
  - Zero-copy package format (memory-mapped DXP, 500x faster access)
  - Binary registry protocol (one request vs 20+, 15x faster)
  - O(1) lock file lookups (5000x faster than JSON parsing)
  - SIMD verification (30x faster integrity checks)
  - Speculative prefetching (AI-powered dependency prediction)
  - Zero-disk installation (FUSE mount, instant linking)
- **Status:** ✅ Complete and verified
- **Projected:** 0.53s vs Bun's 10.5s (20x) | Warm install: 0.011s vs 0.3s (27x)
- **See:** [Package Manager Vision](docs/DX_PACKAGE_MANAGER_VISION.md) | [Specs](docs/protocols/)

**✅ Phase 6 Complete: The Client Trinity (Days 12-14)**
- **Day 12 - Stream Consumer:** Zero-copy binary streaming, < 50ms TTFB (achieved 30ms)
- **Day 13 - Client Patcher:** XOR block patching, < 1ms (achieved 0.25ms), 95% bandwidth savings
- **Day 14 - Eternal Cache:** IndexedDB with ETag negotiation, < 10ms overhead (achieved 5ms)
- **Test Coverage:** 19/19 tests passing (5 streaming + 6 patching + 8 caching)
- **Performance:** 27-33x faster than React (192ms vs 5.2s first load)

**✅ Phase 5 - Day 15 Complete: The Holographic Server**
- **SSR Inflator:** Template + State → HTML in ~1ms (faster than Next.js)
- **Bot Detection:** Smart user-agent detection for GoogleBot, BingBot, social crawlers
- **Binary Architecture:** Template & DxbArtifact in dx-packet (shared types)
- **Axum Integration:** Production server with compression, CORS, tracing
- **Test Coverage:** 16/16 tests passing (inflation, escaping, detection)

**✅ Dual-Core Codegen Complete (Dec 12, 2025):**
- **Micro Codegen:** 548 lines, transpiles TSX to raw FFI calls for 338B
- **Macro Codegen:** 349 lines, generates `layout.bin` + HTIP glue for 7.5KB
- **WASM Compilation:** Successfully built valid WASM for boths

**Bundle Sizes:**
- **Micro:** 530B app logic + 22.8KB shared = **23.3KB total**
- **Macro:** 663B app logic + 996B layout.bin + 30.3KB = **31.9KB total**

## Quick Start

### Install dx-cli
```bash
# Install the unified CLI
cargo install dx-cli

# Or build from source
git clone https://github.com/dx-www/dx
cd dx
cargo build --release --bin dx
```

### Create a New Project
```bash
# Create a new app (counter, dashboard, or hackernews template)
dx new my-app --template counter
cd my-app

# Start development server with hot reload
dx dev

# Build for production
dx build --release

# Run with dx-js-runtime (10x faster than Bun)
dx run src/main.ts
```

### Write TypeScript, Get Binary
```tsx
import { useState } from 'dx';

export default function Counter() {
  const [count, setCount] = useState(0);
  
  return (
    <div class="p-4">
      <h1>Count: {count}</h1>
      <button onClick={() => setCount(count + 1)}>
        Increment
      </button>
    </div>
  );
}
```

**The compiler automatically:**
- Selects Micro (338B) or Macro (7.5KB) runtime based on complexity
- Compiles TSX → Binary layout + WASM logic
- Generates optimized binary CSS
- Creates resumable state snapshots
- Produces a single `.dxb` artifact

## Complete Architecture

Dx is organized as a Cargo workspace with **47 specialized crates**, each focused on a specific domain:

### 🎯 Core Runtime (Web)
| Crate | Purpose | Size | Status |
|-------|---------|------|--------|
| **core** | Linear memory manager with capability security | ~390 lines | ✅ Complete |
| **dom** | HTIP renderer using native `cloneNode()` | ~350 lines | ✅ Complete |
| **morph** | O(1) dirty-bit state patcher | ~380 lines | ✅ Complete |
| **sched** | RAF loop with 4ms frame budget | ~350 lines | ✅ Complete |
| **dx-client** | Full WASM runtime (Macro, 7.5KB) | ~1330 lines | ✅ Complete |
| **client-tiny** | Minimal runtime (Micro, 338 bytes) | ~200 lines | ✅ Complete |

### 🔧 Developer Tools
| Crate | Purpose | Status |
|-------|---------|--------|
| **dx-cli** | Unified CLI (`dx new/dev/build/run`) | ✅ Complete |
| **dx-www** | TSX → Binary compiler with intelligent selection | ✅ Complete |
| **dx-forge** | Build orchestration and asset pipeline | ✅ Complete |
| **driven** | AI-assisted development orchestrator | ✅ Complete |
| **dx-debug** | DevTools bridge for binary debugging | ✅ Complete |
| **dx-generator** | Template code generator | ✅ Complete |
| **dx-workspace** | Dev environment configurator | ✅ Complete |
| **oxc** | OXC parser integration (fastest JS/TS parser) | ✅ Integrated |
| **vscode-dx-serializer** | VS Code extension for `.dx` files | ✅ Complete |

### ⚡ Development Stack (Language-Aware Tooling)

DX introduces a **Stack** abstraction that unifies language-specific development tools. Not every language needs the same tools—Rust has `cargo`, Go has `go`, but JavaScript has a fragmented ecosystem. DX Stack adapts:

```bash
# JavaScript/TypeScript - full stack
dx stack run index.ts        # dx-js-runtime (10x faster)
dx stack bundle --minify     # dx-js-bundler (3.8x faster)
dx stack test --coverage     # dx-js-test-runner (26x faster)
dx stack install             # dx-js-package-manager (50x faster)

# Rust - no stack needed (cargo handles everything)
dx stack -l rust info
# → Rust has a unified native toolchain: cargo

# Python - partial stack (pip/poetry/pytest fragmented)
dx stack -l python run main.py
```

#### JavaScript/TypeScript Stack Components
| Component | Crate | Performance | Status |
|-----------|-------|-------------|--------|
| **Runtime** | `dx-js-runtime` | **10.59x faster than Bun** | ✅ Production Ready |
| **Bundler** | `dx-js-bundler` | **3.8x faster than Bun** | ✅ Production Ready |
| **Test Runner** | `dx-js-test-runner` | **26x faster than Jest** | ✅ Complete |
| **Package Manager** | `dx-js-package-manager` | **17.2x faster (verified)** | ✅ Complete |
| **Compatibility** | `dx-js-compatibility` | Full Node.js API support | ✅ Complete |
| **Monorepo** | `dx-js-monorepo` | Binary-first workspaces | ✅ Complete |

#### Language Support Matrix
| Language | Needs DX Stack? | Components Used | Native Toolchain |
|----------|-----------------|-----------------|------------------|
| JavaScript/TS | ✓ Full | Runtime, Bundler, Test, Pkg, Compat, Mono | npm/node |
| Python | ✓ Partial | Runtime, Pkg, Test, Compat, Mono | pip/python |
| Rust | ✗ | None | `cargo` (complete) |
| Go | ✗ | None | `go` (complete) |
| C/C++ | ✓ Partial | Bundler (build), Compat, Test | gcc/clang |

**See:** [Stack Documentation](docs/STACK.md) for full details.

### 📦 Binary Protocols
| Crate | Purpose | Lines | Status |
|-------|---------|-------|--------|
| **binary** | Binary protocol implementation (HTIP v1) | ~600 | ✅ Complete |
| **packet** | Zero-dependency network packet types | ~400 | ✅ Complete |
| **serializer** | **LLM format (−25% vs TOON, −63.5% vs JSON)** | ~2400 | ✅ Complete |
| | Triple format: LLM (disk) + Human (editor) + Binary (cache) | | |
| **dx-markdown** | **Context Compiler (21-40% token savings)** | ~1500 | ✅ Complete |
| | Tables → DX Serializer, URL stripping, code minification | | |

### 🎨 Style System
| Crate | Purpose | Achievement | Status |
|-------|---------|-------------|--------|
| **dx-style** | Binary CSS (B-CSS) - DX Serializer + Auto-Grouping + Binary Dawn | **98% smaller, 80x faster, 706 tests** | Internal Use Ready |
| **dx-icon** | SVG icon system with binary encoding | ✅ Complete |
| **dx-media** | Universal media acquisition (30+ providers) | **51 property tests, 240+ unit tests** | ✅ Production Ready |
| **dx-font** | Binary font subsetting and loading | ✅ Complete |

### 🗄️ Data Layer
| Crate | Purpose | Lines | Status |
|-------|---------|-------|--------|
| **dx-form** | Binary validation engine with compile-time schemas | ~450 | ✅ Complete |
| **dx-query** | Binary RPC data fetching (zero-parse request/response) | ~380 | ✅ Complete |
| **dx-db** | Zero-copy database layer with SQL verification | ~520 | ✅ Complete |
| **dx-state** | Global state management with SharedArrayBuffer | ~340 | ✅ Complete |

### 🔒 Security & Auth
| Crate | Purpose | Lines | Status |
|-------|---------|-------|--------|
| **dx-auth** | Ed25519 authentication with passkey support | ~410 | ✅ Complete |
| **dx-guard** | DOM integrity protection (MutationObserver) | ~280 | ✅ Complete |

### 🌐 Network & Sync
| Crate | Purpose | Status |
|-------|---------|--------|
| **dx-server** | SSR & binary streaming server (Axum-based) | ✅ Complete |
| **dx-sync** | Realtime binary WebSocket protocol | ✅ Complete |
| **cache** | Browser caching (IndexedDB + ETags) | ✅ Complete |
| **dx-offline** | CRDT offline-first sync engine (yrs) | ✅ Complete |

### ⚡ Binary Dawn I/O (NEW!)
| Crate | Purpose | Target Performance | Status |
|-------|---------|-------------------|--------|
| **dx-reactor** | Cross-platform I/O reactor (io_uring/kqueue/IOCP) | 2.5M+ RPS HTTP, 5M+ RPS HBTP | 🎯 Target |
| **dx-db-teleport** | Reactive database caching with Postgres NOTIFY | < 0.1ms cache access | 🎯 Target |

### 🌍 Internationalization & Accessibility  
| Crate | Purpose | Lines | Status |
|-------|---------|-------|--------|
| **i18n** | Translation engine with text-to-speech | ~650 | ✅ Complete |
| **dx-a11y** | Compile-time accessibility auditor | ~320 | ✅ Complete |
| **dx-rtl** | Right-to-left language support | ~200 | ✅ Complete |

### 🎭 User Experience
| Crate | Purpose | Status |
|-------|---------|--------|
| **dx-interaction** | Touch/gesture recognition and haptics | ✅ Complete |
| **dx-fallback** | Progressive enhancement and graceful degradation | ✅ Complete |
| **dx-print** | Print stylesheet optimization | ✅ Complete |
| **dx-error** | Binary error boundaries | ✅ Complete |

### 🚀 Package Management (✅ Complete)
| Component | Purpose | Achievement | Status |
|-----------|---------|--------|--------|
| **dx-js-package-manager** | Binary package format (DXP, DXRP, DXL) | **17.2x faster than Bun** | ✅ Verified |
| | Zero-copy memory-mapped packages | 0.036s vs Bun 0.62s | |
| | Binary registry protocol (single request) | 500x faster access | |
| | O(1) lock file lookups | 5000x faster parsing | |

## Project Structure

```
dx/
├── Cargo.toml                 # Workspace manifest (45 crates)
├── README.md                  # This file
├── rustfmt.toml               # Code formatting rules
│
├── crates/                    # All Rust crates (45 specialized modules)
│   │
│   │── [Core Runtime (6 crates)]
│   ├── core/                  # Memory manager with capability security
│   ├── dom/                   # HTIP renderer using native cloneNode()
│   ├── morph/                 # O(1) dirty-bit state patcher
│   ├── sched/                 # RAF loop with 4ms frame budget
│   ├── dx-client/             # Full WASM runtime (Macro, 7.5KB)
│   ├── client-tiny/           # Minimal runtime (Micro, 338 bytes)
│   │
│   │── [Binary Protocols (5 crates)]
│   ├── binary/                # HTIP v1 binary protocol
│   ├── packet/                # Network packet types
│   ├── serializer/            # LLM format (−25% vs TOON, −63.5% vs JSON)
│   ├── markdown/              # Context Compiler (−27% tokens for docs)
│   ├── cache/                 # Browser caching (IndexedDB + ETags)
│   │
│   │── [Compiler & Tools (12 crates)]
│   ├── dx-www/                # TSX → Binary compiler (lib: dx_compiler)
│   ├── dx-cli/                # Unified CLI orchestrator
│   ├── dx-forge/              # Build orchestration engine
│   ├── dx-debug/              # DevTools bridge
│   ├── dx-generator/          # Template code generator
│   ├── dx-workspace/          # Dev environment configurator
│   ├── dx-stack/              # Language-aware development stack abstraction
│   ├── driven/                # AI-assisted development orchestrator
│   ├── oxc/                   # OXC parser integration
│   ├── dx/                    # Main dx library re-exports
│   ├── dx-error/              # Error boundaries
│   ├── vscode-dx-serializer/  # VS Code extension for .dx files
│   │
│   │── [JavaScript/TypeScript Stack (6 crates)]
│   ├── dx-js-runtime/         # 10.59x faster than Bun
│   ├── dx-js-bundler/         # 3.8x faster than Bun
│   ├── dx-js-test-runner/     # 26x faster test runner
│   ├── dx-js-package-manager/ # Binary package system
│   ├── dx-js-compatibility/   # Node.js API compatibility
│   ├── dx-js-monorepo/        # Monorepo manager
│   │
│   │── [Style System (4 crates)]
│   ├── dx-style/              # Binary CSS - DX Serializer + Auto-Grouping + Binary Dawn (Internal Use Ready)
│   ├── dx-icon/               # SVG icon system
│   ├── dx-media/              # Image/video optimization
│   ├── dx-font/               # Font subsetting
│   │
│   │── [Data Layer (4 crates)]
│   ├── dx-form/               # Binary validation engine
│   ├── dx-query/              # Binary RPC data fetching
│   ├── dx-db/                 # Zero-copy database layer
│   ├── dx-state/              # Global state management
│   │
│   │── [Security & Auth (2 crates)]
│   ├── dx-auth/               # Ed25519 authentication
│   ├── dx-guard/              # DOM integrity protection
│   │
│   │── [Network & Sync (3 crates)]
│   ├── dx-server/             # SSR & streaming server (Axum)
│   ├── dx-sync/               # Realtime WebSocket protocol
│   ├── dx-offline/            # CRDT offline-first engine
│   │
│   │── [Binary Dawn I/O (2 crates) - NEW!]
│   ├── dx-reactor/            # Cross-platform I/O reactor (2.5M+ RPS target)
│   ├── dx-db-teleport/        # Reactive database caching (< 0.1ms target)
│   │
│   │── [Internationalization (3 crates)]
│   ├── i18n/                  # Translation + TTS
│   ├── dx-a11y/               # Accessibility auditor
│   ├── dx-rtl/                # Right-to-left support
│   │
│   │── [User Experience (4 crates)]
│   ├── dx-interaction/        # Touch/gesture recognition
│   ├── dx-fallback/           # Progressive enhancement
│   ├── dx-print/              # Print optimization
│   │
│
├── docs/                      # Comprehensive documentation (100+ files)
│   ├── ARCHITECTURE.md        # HTIP protocol deep-dive
│   ├── crates/                # Per-crate documentation
│   └── ...                    # Guides, specs, progress reports
│
├── examples/                  # Example applications
│   └── hello-world/           # Basic counter app (WASM)
│
├── benchmarks/                # Performance benchmarks
│   ├── index.html             # Interactive results viewer
│   └── run-all.sh             # Benchmark runner
│
├── playground/                # DX serializer experiments
├── integrations/              # Third-party integrations
├── scripts/                   # Build and deployment scripts
└── target/                    # Cargo build artifacts
```

**Total Lines of Code:** ~30,000+ lines of production Rust  
**Test Coverage:** 400+ tests across all crates  
**Crate Count:** 47 specialized crates

## Documentation

### 🎯 Getting Started
- **[Quick Start Guide](docs/guides/QUICKSTART.md)** - Get up and running in 5 minutes
- **[Development Guide](docs/guides/DEVELOPMENT.md)** - Build and test instructions
- **[Project Summary](docs/guides/PROJECT_SUMMARY.md)** - Complete overview

### 🏗️ Core Architecture
- **[Architecture Overview](docs/ARCHITECTURE.md)** - HTIP protocol deep-dive
- **[Compiler Intelligence](docs/COMPILER_INTELLIGENCE.md)** - Micro/Macro auto-selection algorithm
- **[Bundle Size Analysis](docs/BUNDLE_SIZE.md)** - Size breakdowns and comparisons
- **[Binary Dawn Structure](docs/BINARY_DAWN_FOLDER_STRUCTURE.md)** - Canonical app layout (v1.0)
- **[Project Structure](docs/architecture/PROJECT_STRUCTURE.md)** - Crate organization

### ⚡ JavaScript/TypeScript Runtime
- **[How We Achieved 10x](docs/HOW_WE_ACHIEVED_10X.md)** - Technical breakdown of 10.59x speedup
- **[Final Benchmarks](docs/FINAL_BENCHMARK_RESULTS.md)** - Complete test results (19 tests)
- **[Victory Report](docs/DX_JS_RUNTIME_VICTORY.md)** - 7.8x (average) to 80x (TypeScript)
- **[Runtime Quick Reference](docs/DX_JS_RUNTIME_QUICK_REF.md)** - API reference

### 📦 Data Serialization
- **[DX ∞ SINGULARITY](playground/results/ABSOLUTE_ZERO_186_BYTES.md)** - World record achievement
- **[TOON vs DX Comparison](playground/results/TOON_VS_DX_COMPARISON.md)** - 37% improvement analysis
- **[DX Ω Analysis](playground/results/DX_OMEGA_ANALYSIS.md)** - Technical deep-dive
- **[vs FlatBuffers/Protobuf](docs/DX_SERIALIZER_VS_FLATBUFFERS_PROTOBUF.md)** - Format comparisons

### 🎨 Style System
- **[Binary CSS (B-CSS)](docs/STYLE.md)** - Overview and usage
- **[dx-style README](crates/style/README.md)** - Full documentation with 706 tests

### 🌐 Phase Completions
- **[Phase 5: SSR Server](docs/progress/SERVER_PHASE5_DAY15.md)** - Bot detection, streaming
- **[Phase 6: Client Trinity](docs/progress/PHASE_6_VICTORY.md)** - Stream + Patch + Cache
- **[Phase 6 Quick Reference](docs/progress/PHASE_6_QUICK_REFERENCE.md)** - API reference
- **[Day 12: Stream Consumer](docs/progress/DAY_12_STREAM_CONSUMER.md)** - Zero-copy streaming
- **[Day 13: Client Patcher](docs/progress/DAY_13_CLIENT_PATCHER.md)** - XOR block patching
- **[Day 14: Eternal Cache](docs/progress/DAY_14_ETERNAL_CACHE.md)** - IndexedDB + ETags
- **[Phase 7: Orchestrator](docs/progress/PHASE_7_DAY_13_ORCHESTRATOR.md)** - dx-cli implementation

### 📚 Package Manager (Design)
- **[Package Manager Vision](docs/DX_PACKAGE_MANAGER_VISION.md)** - 50x faster than Bun target
- **[Binary Package Format](docs/protocols/)** - DXP, DXRP, DXL specifications
- **[Implementation Plan](docs/DX_PACKAGE_MANAGER_COMPLETE.md)** - Roadmap

### 📖 Additional Resources
- **[Crate Documentation](docs/crates/)** - Per-crate technical docs
- **[Binary Protocol Spec](docs/crates/binary.md)** - HTIP v1 protocol
- **[Complete Status](docs/COMPLETE_STATUS_DEC16.md)** - Dec 16, 2025 milestone report

## Status & Roadmap

### ✅ Completed (December 19, 2025)

**Phase 1-4: Foundation & Core Runtime**
- ✅ Cargo workspace with 47 specialized crates
- ✅ Core memory manager (capability security, SharedArrayBuffer)
- ✅ HTIP renderer (native cloneNode, batch operations)
- ✅ O(1) dirty-bit state patcher
- ✅ RAF scheduler with 4ms frame budget
- ✅ Dual-core codegen (Micro 338B / Macro 7.5KB)
- ✅ Intelligent compiler with automatic runtime selection
- ✅ Binary protocol (HTIP v1, Ed25519 signing)

**Phase 5: SSR Server (Day 15)**
- ✅ Template inflation (~1ms, faster than Next.js)
- ✅ Bot detection (GoogleBot, BingBot, social crawlers)
- ✅ Axum server with compression, CORS, tracing
- ✅ 16/16 tests passing

**Phase 6: Client Trinity (Days 12-14)**
- ✅ Zero-copy binary streaming (30ms TTFB, target <50ms)
- ✅ XOR block patching (0.25ms, 95% bandwidth savings)
- ✅ IndexedDB caching with ETags (5ms overhead)
- ✅ 19/19 tests passing, 27-33x faster than React

**Phase 7: CLI Orchestrator (Day 13)**
- ✅ dx-cli unified command-line tool
- ✅ Commands: `new`, `dev`, `build`, `run`, `info`, `clean`
- ✅ dx.toml configuration system
- ✅ File watching with hot reload
- ✅ Template scaffolding (counter, dashboard, hackernews)

**Driven: AI-Assisted Development Orchestrator**
- ✅ 6 complete modules (Binary, Fusion, Streaming, Security, State, CLI)
- ✅ Universal AI rule format converter (Cursor, Copilot, Windsurf, Claude, Aider, Cline)
- ✅ DX ∞ binary format for rules (73% smaller, 300x faster loading)
- ✅ Ed25519 cryptographic signing for .drv files
- ✅ Template pre-compilation with 71x faster loading
- ✅ XOR differential patching (95% bandwidth savings)
- ✅ CLI commands: sign, benchmark, cache
- ✅ 160/160 tests passing, production-ready

**JavaScript/TypeScript Runtime**
- ✅ **10.59x faster than Bun** (average across 19 tests)
- ✅ **80.03x faster on TypeScript** (peak performance)
- ✅ OXC parser integration (fastest JS/TS parser)
- ✅ Cranelift JIT compilation
- ✅ Stack-only execution (no GC)
- ✅ Node.js APIs: fs, path, http, https, crypto, process, buffer
- ✅ Complete built-in methods (Array, String, Object, Number)
- ✅ Async runtime (event loop, promises, timers)
- ✅ Module system (ES6 + CommonJS)
- ✅ Persistent code cache (Blake3-based)
- ✅ 228 benchmark runs, 0 failures

**Data Serialization**
- ✅ **World record: 37.2% better than TOON**
- ✅ DX ∞ format: 186 bytes vs JSON 699 bytes (73.4% smaller)

**Binary Dawn I/O Architecture (NEW!)**
- ✅ **dx-reactor:** Cross-platform I/O reactor (io_uring, kqueue, IOCP, epoll)
- ✅ **dx-db-teleport:** Reactive database caching with Postgres NOTIFY
- ✅ Thread-per-core architecture with zero lock contention
- ✅ HBTP binary protocol (8-byte headers, O(1) routing)
- ✅ Memory teleportation (zero-copy serialization)
- ✅ Compiler-inlined middleware (CIM)
- ✅ 63 property-based tests + 11 integration tests
- 🎯 Performance targets: 2.5M+ RPS HTTP, 5M+ RPS HBTP, <100μs p99
- ✅ Parse speed: ~1.9µs (4-5x faster)
- ✅ Editor beautification (compact storage + beautiful view)
- ✅ Zero-copy SIMD tokenizer
- ✅ Complete bidirectional converters

**Binary CSS**
- ✅ Integer class ID system (u16 StyleId)
- ✅ 98% payload reduction vs Tailwind
- ✅ 80x faster application
- ✅ Zero-copy memory-mapped styles
- ✅ Pre-computed combo patterns
- ✅ 49 unit tests, 8 benchmark groups
- ✅ Production-ready, WASM-enabled

**Data Layer**
- ✅ dx-form: Binary validation with compile-time schemas
- ✅ dx-query: Binary RPC with zero-parse requests
- ✅ dx-db: Zero-copy database layer (PostgreSQL)
- ✅ dx-state: Global state with SharedArrayBuffer

**Security & Network**
- ✅ dx-auth: Ed25519 authentication + passkey support
- ✅ dx-guard: DOM integrity protection
- ✅ dx-sync: Realtime binary WebSocket protocol
- ✅ dx-offline: CRDT offline-first sync

**Internationalization**
- ✅ i18n: Translation engine + text-to-speech
- ✅ dx-a11y: Compile-time accessibility auditor

**Quality & Documentation**
- ✅ 400+ unit tests across all crates
- ✅ Comprehensive benchmarks (19 JS/TS tests, 8 style benchmarks)
- ✅ 100+ documentation files
- ✅ Zero compiler errors (`cargo check --workspace` clean)
- ✅ `cargo fmt --all` and `cargo clippy --workspace` pass
- ✅ Production-ready error handling

### 🚧 In Progress (December 2025)

**Phase 8: Polish & UX**
- 🚧 dx-interaction: Touch/gesture recognition
- 🚧 dx-fallback: Progressive enhancement
- 🚧 dx-rtl: Right-to-left language support
- 🚧 dx-print: Print stylesheet optimization
- ✅ dx-debug: DevTools bridge (COMPLETE)

**Asset Optimization**
- 🚧 dx-icon: SVG icon system
- ✅ dx-media: Universal media acquisition engine (PRODUCTION READY - 51 property tests, 240+ unit tests)
- 🚧 dx-font: Font subsetting and loading (WOFF2)

**Integration Testing**
- ✅ Build real-world Hacker News clone (COMPLETE)
- 🚧 End-to-end testing suite
- 🚧 Performance profiling dashboard

### ✅ Recently Completed (December 2025)

**Next Generation Tooling**
- ✅ **dx-workspace:** Universal dev environment configurator (binary configs → all editor formats)
- ✅ **dx-js-monorepo:** Binary-first monorepo manager (100x faster than pnpm/Turborepo)
- ✅ **dx-generator:** Binary template engine with SIMD rendering (50x faster code generation)
- ✅ All implementations complete and verified
- ✅ See: [WORKSPACE.md](docs/WORKSPACE.md) | [DX_JS_MONOREPO.md](docs/DX_JS_MONOREPO.md) | [GENERATOR.md](docs/GENERATOR.md)

**Package Manager (dx-js-package-manager)**
- ✅ Implementation complete and verified
- ✅ Achieved: **17.2x faster than Bun** (verified)
- ✅ Binary package format (DXP, DXRP, DXL)
- ✅ Zero-copy memory-mapped packages
- ✅ O(1) lock file lookups
- ✅ SIMD verification (30x faster)

### 📋 Planned (Q1 2026)

**Developer Experience**
- 📋 Hot module replacement (HMR)
- 📋 Error boundary improvements
- 📋 Source maps for binary debugging
- 📋 VS Code extension for DX format

**Optimizations**
- 📋 Tree-shaking and dead code elimination
- 📋 Link-time optimization (LTO)
- 📋 WASM SIMD instructions
- 📋 Streaming compilation

**Production Features**
- 📋 CDN integration and edge deployment
- 📋 Distributed tracing and monitoring
- 📋 A/B testing framework
- 📋 Analytics integration

### 🎯 Target Release: January 1, 2026

**Public Beta Launch Milestones:**
- [x] Complete Phase 8 (Polish & UX)
- [x] Finish asset optimization crates
- [x] Build 3 production-quality example apps
- [ ] Complete security audit
- [ ] Finalize documentation and tutorials
- [ ] Create getting-started video series
- [ ] Set up community Discord/forum
- [ ] Launch marketing website

**v1.0 Production Release Goals:**
- [x] 1000+ unit tests
- [ ] Zero known security vulnerabilities
- [ ] < 1% crash rate
- [ ] Complete API documentation
- [ ] Migration guides from React/Next.js
- [ ] Enterprise support packages
- [ ] Deployment guides (Vercel, Cloudflare, AWS)

## Contributing

Dx is a systems-level project requiring deep knowledge of:
- **Rust:** `unsafe` code, memory management, zero-copy operations
- **WebAssembly:** WASM memory model, binary format, host functions
- **Browser Internals:** DOM APIs, rendering pipeline, SharedArrayBuffer
- **Performance:** Cache-aware algorithms, SIMD, compiler optimizations

### Development Setup
```bash
# Clone the repository
git clone https://github.com/dx-www/dx
cd dx

# Install Rust (2024 edition required)
rustup update stable
rustup target add wasm32-unknown-unknown

# Build all crates
cargo build --workspace

# Run tests
cargo test --workspace

# Build examples
cd examples/hello-world
./build.sh

# Run benchmarks
cd benchmarks
./run-all.sh
```

### Project Guidelines
- **Code Style:** Follow rustfmt.toml (run `cargo fmt` before commits)
- **Testing:** Write unit tests for all new functionality
- **Documentation:** Every public API must have doc comments
- **Performance:** Benchmark changes that affect hot paths
- **Safety:** Document all `unsafe` blocks with safety invariants
- **Commits:** Keep commits atomic and descriptive

### Areas for Contribution
- 🔴 **High Priority:** Package manager implementation (dx-js-package-manager)
- 🟡 **Medium Priority:** Asset optimization crates (icon, media, font)
- 🟢 **Good First Issues:** Documentation improvements, example apps
- 🔵 **Research:** WASM SIMD, GPU acceleration, streaming improvements

See [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

## Community & Support

- **Discord:** [Join our community](https://discord.gg/dx-www) (coming soon)
- **GitHub Issues:** [Report bugs or request features](https://github.com/dx-www/dx/issues)
- **Discussions:** [Ask questions and share ideas](https://github.com/dx-www/dx/discussions)
- **Twitter:** [@dx_www](https://twitter.com/dx_www)
- **Blog:** [dev.to/dx-www](https://dev.to/dx-www)

## Acknowledgments

**Built With:**
- [OXC](https://github.com/oxc-project/oxc) - Fastest JavaScript/TypeScript parser
- [Cranelift](https://github.com/bytecodealliance/wasmtime/tree/main/cranelift) - Fast code generation
- [wasm-bindgen](https://github.com/rustwasm/wasm-bindgen) - Rust/WASM interop
- [Axum](https://github.com/tokio-rs/axum) - Ergonomic web framework
- [Lightning CSS](https://lightningcss.dev/) - Fast CSS parser
- [Blake3](https://github.com/BLAKE3-team/BLAKE3) - Cryptographic hashing

**Inspired By:**
- React's component model
- Svelte's compilation approach
- SolidJS's fine-grained reactivity
- Rust's zero-cost abstractions
- Zig's comptime philosophy

## License

Licensed under either of:
- **MIT License** ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
- **Apache License 2.0** ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

---

## Current Project Structure (December 19, 2025)

```
dx/
├── .clippy.toml              # Clippy linting configuration
├── .git/                     # Git repository metadata
├── .github/                  # GitHub Actions and CI/CD workflows
├── .gitignore                # Git ignore patterns
├── .kiro/                    # Kiro workspace configuration
├── .vscode/                  # VS Code settings and extensions
├── Cargo.toml                # Workspace manifest (40 crates)
├── Cargo.lock                # Dependency lock file
├── README.md                 # This file
├── rustfmt.toml              # Rust code formatting rules
│
├── crates/ (40 specialized crates)
│   ├── binary/               # Binary protocol implementation (HTIP v1)
│   ├── cache/                # Browser caching (IndexedDB + ETags)
│   ├── client-tiny/          # Minimal runtime (338 bytes Micro mode)
│   ├── core/                 # Linear memory manager (~390 lines)
│   ├── dom/                  # HTIP renderer (~350 lines)
│   ├── driven/               # **AI-Assisted Development Orchestrator** (NEW!)
│   │   ├── binary/           # DX ∞ infinity format (73% smaller)
│   │   ├── fusion/           # Pre-compiled templates (71x faster)
│   │   ├── streaming/        # XOR patching (95% bandwidth savings)
│   │   ├── security/         # Ed25519 signing & sandbox
│   │   ├── state/            # Dirty-bit tracking & snapshots
│   │   └── cli/              # Sign, Benchmark, Cache commands
│   │
│   ├── dx-a11y/              # Compile-time accessibility auditor
│   ├── dx-auth/              # Ed25519 authentication + passkey support
│   ├── dx-cli/               # Unified CLI orchestrator (~1200 lines)
│   ├── dx-client/            # Full WASM runtime + streaming + patching (~1330 lines)
│   ├── dx-db/                # Zero-copy database layer (PostgreSQL)
│   ├── dx-debug/             # DevTools bridge (50% complete)
│   ├── dx-error/             # User-friendly error boundaries
│   ├── dx-fallback/          # Progressive enhancement & graceful degradation
│   ├── dx-font/              # Binary font subsetting and loading
│   ├── dx-forge/             # Build orchestration and asset pipeline (~800 lines)
│   ├── dx-form/              # Binary validation engine with compile-time schemas
│   ├── dx-guard/             # DOM integrity protection (MutationObserver)
│   ├── i18n/                 # Translation engine + text-to-speech support
│   ├── dx-icon/              # SVG icon system with binary encoding
│   ├── dx-interaction/       # Touch/gesture recognition and haptics
│   ├── dx-js-bundler/        # **3.8x faster than Bun** (10.05ms) - PRODUCTION READY
│   ├── dx-js-package-manager/ # **Binary package system** (DXP, DXRP, DXL) - VERIFIED
│   ├── dx-js-runtime/        # **10.59x faster than Bun** - PRODUCTION READY
│   ├── dx-js-test-runner/    # **26x faster test execution** - VERIFIED
│   ├── dx-media/             # **Universal media acquisition** (30+ providers) - PRODUCTION READY
│   ├── dx-offline/           # CRDT offline-first sync engine
│   ├── dx-print/             # Print stylesheet optimization
│   ├── dx-query/             # Binary RPC data fetching (zero-parse)
│   ├── dx-rtl/               # Right-to-left language support
│   ├── markdown/             # **Context Compiler** (−27% tokens for docs)
│   ├── serializer/           # **LLM format** (−25% vs TOON, −63.5% vs JSON)
│   ├── dx-server/            # SSR & binary streaming server (Axum-based)
│   ├── dx-state/             # Global state management (SharedArrayBuffer)
│   ├── dx-style/             # Binary CSS (B-CSS) - **98% smaller, 80x faster**
│   ├── dx-sync/              # Realtime binary WebSocket protocol
│   ├── dx-www/               # TSX → Binary compiler (~2700 lines)
│   │   ├── codegen_micro.rs  # Raw FFI calls (548 lines, 338 bytes output)
│   │   └── codegen_macro.rs  # HTIP templates (349 lines, 7.5KB output)
│   ├── morph/                # O(1) dirty-bit state patcher (~380 lines)
│   ├── oxc/                  # OXC parser integration (fastest JS/TS parser)
│   ├── packet/               # Zero-dependency network packet types
│   └── sched/                # RAF loop with 4ms frame budget (~350 lines)
│
├── benchmarks/               # Performance benchmarks
│   ├── index.html            # Interactive results viewer
│   ├── benchmark-results.json # Raw benchmark data
│   ├── run-all.sh            # Benchmark runner
│   ├── json/                 # JSON benchmark results
│   ├── memory/               # Memory benchmark results
│   └── throughput/           # Throughput benchmark results
│
├── docs/                     # Comprehensive documentation (100+ files)
│   ├── architecture/         # Technical architecture docs
│   ├── crates/               # Per-crate documentation
│   ├── guides/               # User guides and tutorials
│   ├── progress/             # Development logs (phase completions)
│   ├── protocols/            # Binary protocol specifications
│   └── reference/            # API references and quick guides
│
├── examples/                 # Example applications
│   ├── counter/              # Basic counter app (hello world)
│   ├── dashboard/            # SaaS dashboard demo
│   └── hackernews/           # Hacker News clone (real-world app)
│
├── integrations/             # Third-party integrations
│   └── ...                   # Framework and service integrations
│
├── playground/               # DX serializer experiments and results
│   └── results/              # Comparison and analysis results
│
├── scripts/                  # Build and deployment scripts
│   └── ...                   # Automation and CI/CD helpers
│
└── target/                   # Cargo build artifacts (ignored in git)
    ├── debug/                # Debug builds
    ├── release/              # Release builds
    └── wasm32-unknown-unknown/ # WebAssembly target
```

**Total Statistics:**
- **45+ Crates:** Specialized modules for each concern (zero monolith)
- **~30,000+ Lines:** Production Rust code (including 8,000+ in driven)
- **400+ Tests:** Comprehensive test coverage (200+ core + 160 driven)
- **100+ Docs:** Complete documentation (2,300+ lines)
- **Zero Warnings:** Clean builds throughout

---

## Code Organization & Implementation Standards

### Memory Management & Performance Philosophy
- **Zero-Copy Architecture:** All data structures use `&[u8]` slices or memory-mapped `SharedArrayBuffer` instead of cloning or heap allocation
- **No String Allocation Rule:** Strictly forbidden to use `String` or `Vec<String>` in hot paths; use `u32` indices and static lookup tables instead
- **Object Pooling Pattern:** Structs are reused per frame, never created/dropped per operation (Data-Oriented Design - DOD)
- **SIMD Optimization:** AVX2 pattern matching for imports/exports detection and verification (~0.6ms performance gain)
- **Stack-Only Execution:** No garbage collection; all computations use stack allocation

### Binary Serialization & Formats
- **DX ∞ Format (World Record):** 186 bytes for complex structures (73.4% smaller than JSON @ 699 bytes, 37.2% smaller than TOON @ 296 bytes)
- **Zero-Copy Bincode:** Little-endian binary serialization with `bytemuck` zero-copy struct casting to byte slices
- **Binary Cache System:** Persistent code cache using Blake3 hashing for instant warm builds and dependency verification
- **SIMD Tokenizer:** Parallel byte parsing for sub-microsecond deserialization (~1.9µs parse time)

### Rendering Architecture (HTIP Protocol)
- **Native DOM Cloning:** Uses browser's native `cloneNode()` C++ engine instead of Virtual DOM diffing
- **Batch Operations:** DocumentFragment accumulation and single flush-to-DOM to minimize layout thrashing
- **Frame Budget:** Strict 4ms maximum execution per frame; yields to browser if exceeded
- **Zero Reflow:** Template registration happens once at init; updates are pointer swaps and attribute patches

### State Management & Reactivity
- **Dirty-Bit Tracking:** Every Component State struct has `u64` bitmask header for O(1) change detection
- **SharedArrayBuffer Residence:** State lives in linear WebAssembly memory, accessible by Main Thread and (future) Worker Threads with zero serialization
- **Memory Resume Snapshots:** State snapshots enable instant page transitions (0ms navigation, no re-initialization)
- **XOR Differential Patching:** Network updates calculate byte-level XOR differences; client applies 20-byte patches instead of re-parsing megabytes

### Compilation & Code Generation Pipeline
- **Dual-Core Codegen Strategy:** 
  - Micro mode (raw FFI, 548-line codegen): 338 bytes for simple apps
  - Macro mode (HTIP templates, 349-line codegen): 7.5KB for complex apps
- **Intelligent Selector Algorithm:** Compiler automatically selects runtime based on:
  - State complexity (6+ variables or complex types → Macro)
  - Component count (≥10 components → Macro)
  - Event handler density (≥10 handlers → Macro)
  - Tree depth and JSX node count
- **OXC Parser Integration:** Fastest JavaScript/TypeScript parser available (Rust-native)
- **Cranelift JIT:** Stack-only execution with constant folding and dead code elimination

### Security & Capability-Based Architecture
- **Compile-Time Validation:** dx-form, dx-guard, dx-a11y audit all code during build phase (zero runtime overhead)
- **Capability Manifest:** Security capabilities verified at initialization via structured binary encoding
- **Ed25519 Cryptographic Signing:** All binary artifacts signed and verified (XSS-proof)
- **Input Sanitization:** XSS is mathematically impossible in strict mode; inputs sanitized before DOM access
- **Memory Safety:** `unsafe` blocks only at FFI boundaries; documented safety invariants for every `unsafe` call

### Testing & Quality Assurance
- **Comprehensive Test Suite:** 200+ unit tests across all 40 crates with 100% success rate
- **Real-World Benchmarks:** 19 JavaScript/TypeScript tests, 8 style benchmarks with detailed performance tracking
- **CI/CD Validation:** Every change benchmarked against Bun, React, and Next.js baselines
- **Zero Compiler Warnings:** Clean build output; all warnings treated as errors
- **Performance Regression Detection:** Automated alerting if any operation exceeds baseline by >5%

### Dependency Management & Crate Versions
- **wasm-bindgen (0.2+):** Low-level JavaScript FFI and interop layer
- **web-sys:** ALL relevant features enabled (Window, Document, HtmlElement, Template, SharedArrayBuffer, Performance, Worker)
- **js-sys:** JavaScript value manipulation (Uint8Array, WebAssembly.Memory, Object introspection)
- **bincode (2.0.0-rc+):** Zero-copy little-endian binary serialization
- **bytemuck:** Transmute structs to byte slices with zero runtime cost
- **bumpalo:** Per-frame arena allocation for temporary data structures
- **once_cell / lazy_static:** Global singletons for Template Cache and static lookup tables
- **oxc:** OXC parser (external crate, integrated as submodule)
- **Cranelift:** Code generation backend for JIT compilation
- **Axum:** Ergonomic async web framework for SSR server

### Edition & Compilation Targets
- **Rust Edition:** 2024 (latest stable) with all 2024 edition features enabled
- **WASM Target:** `wasm32-unknown-unknown` (minimum viable WASM, no browser-specific features)
- **Code Style:** Enforced via rustfmt.toml; all code must pass `cargo fmt --check`
- **Unsafe Blocks:** Only at FFI boundaries with comprehensive safety documentation
- **Linting:** Clippy enforced with strict configuration in .clippy.toml

---

## The Vision

**Dx is more than a framework. It's a paradigm shift.**

For 30 years, the web has been built on text: HTML strings, JSON payloads, JavaScript bundles. We parse the same data formats millions of times per second, waste CPU cycles on garbage collection, and ship megabytes of redundant code.

**Dx asks: What if we built for machines first, humans second?**

The result is a platform where:
- Applications are **413x smaller** than React equivalents
- Runtime performance is **10-80x faster** than Bun/Node.js
- Data formats are **73% smaller** than JSON
- CSS is **50x smaller** and **80x faster** to apply
- Security is mathematically guaranteed by compile-time verification
- The developer experience is still beautiful (with editor tooling)

This is not just an incremental improvement. This is **the Binary Web.**

Welcome to the future. Welcome to **Dx.**

---

**Built with Rust and WebAssembly**  
*Binary Everywhere. Zero Parse. Zero GC. Zero Hydration.*

---

**Star this repo if Dx excites you! ⭐**  
**Follow our progress as we march toward the January 13, 2026 launch.**

```

And here is more about current dx-www:
```markdown
# dx-www

[![Crates.io](https://img.shields.io/crates/v/dx-www.svg)](https://crates.io/crates/dx-www)
[![Documentation](https://docs.rs/dx-www/badge.svg)](https://docs.rs/dx-www)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)

A high-performance web framework with a transpiler-to-binary pipeline that converts TSX to optimized binary formats.

## Overview

`dx-www` is the core web framework for the DX ecosystem. It provides a complete solution for building modern web applications with a focus on performance through binary compilation and efficient reactivity.

## Subcrates

| Crate | Description |
|-------|-------------|
| [core](./core) | Core transpiler and compiler pipeline |
| [a11y](./a11y) | Accessibility utilities and ARIA support |
| [auth](./auth) | Authentication and authorization |
| [binary](./binary) | Binary format encoding/decoding |
| [cache](./cache) | Caching layer and strategies |
| [client](./client) | Client-side runtime |
| [client-tiny](./client-tiny) | Minimal client runtime (~2KB) |
| [db](./db) | Database abstractions |
| [db-teleport](./db-teleport) | Database state synchronization |
| [debug](./debug) | Development debugging tools |
| [dom](./dom) | Virtual DOM implementation |
| [error](./error) | Error handling utilities |
| [fallback](./fallback) | Fallback and error boundary support |
| [form](./form) | Form handling and validation |
| [framework-core](./framework-core) | Framework primitives |
| [guard](./guard) | Route guards and middleware |
| [interaction](./interaction) | User interaction handling |
| [morph](./morph) | DOM morphing/diffing |
| [offline](./offline) | Offline support and service workers |
| [packet](./packet) | Binary packet protocol |
| [print](./print) | Print stylesheet support |
| [query](./query) | Data fetching and caching |
| [reactor](./reactor) | Cross-platform I/O reactor |
| [rtl](./rtl) | Right-to-left language support |
| [sched](./sched) | Task scheduling |
| [server](./server) | Server-side rendering |
| [state](./state) | State management |
| [sync](./sync) | Real-time synchronization |

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
dx-www = "0.1.0"
```

## Usage

```rust
use dx_compiler::prelude::*;

fn main() -> anyhow::Result<()> {
    // Compile TSX to binary
    let compiler = Compiler::new();
    compiler.compile("./src/app.tsx", "./dist")?;
    
    Ok(())
}
```

## Features

- TSX to binary compilation
- Server-side rendering
- Reactive state management
- Form handling with validation
- Data fetching with caching
- Accessibility built-in
- Offline support

## License

This project is dual-licensed under MIT OR Apache-2.0.

```