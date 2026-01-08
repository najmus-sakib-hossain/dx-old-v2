# Blog Example

A blog application demonstrating routing and server-side rendering with dx-www.

## Features

- Multi-page routing
- Server-side rendering (SSR)
- Dynamic routes with parameters
- SEO-friendly URLs

## Running

```bash
cd examples/blog
dx dev
```

Open http://localhost:3000 to see the app.

## Building

```bash
dx build
```

## Project Structure

```
blog/
├── src/
│   ├── App.tsx          # Main app with router
│   ├── pages/
│   │   ├── Home.tsx     # Home page
│   │   ├── Post.tsx     # Single post page
│   │   ├── About.tsx    # About page
│   │   └── NotFound.tsx # 404 page
│   ├── components/
│   │   ├── Layout.tsx   # Page layout
│   │   ├── Header.tsx   # Navigation header
│   │   └── PostCard.tsx # Post preview card
│   └── data/
│       └── posts.ts     # Sample blog posts
├── public/
│   └── index.html
└── dx.config.json
```
