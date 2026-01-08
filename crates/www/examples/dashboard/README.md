# Dashboard Example

A dashboard application demonstrating authentication and guards with dx-www.

## Features

- User authentication with Ed25519 tokens
- Protected routes with guards
- Role-based access control
- Session management

## Running

```bash
cd examples/dashboard
dx dev
```

Open http://localhost:3000 to see the app.

## Test Credentials

- Admin: admin@example.com / admin123
- User: user@example.com / user123

## Building

```bash
dx build
```

## Project Structure

```
dashboard/
├── src/
│   ├── App.tsx           # Main app with auth provider
│   ├── pages/
│   │   ├── Login.tsx     # Login page
│   │   ├── Dashboard.tsx # Main dashboard
│   │   ├── Settings.tsx  # User settings
│   │   └── Admin.tsx     # Admin-only page
│   ├── components/
│   │   ├── AuthProvider.tsx  # Auth context
│   │   ├── ProtectedRoute.tsx # Route guard
│   │   └── Sidebar.tsx   # Navigation sidebar
│   └── hooks/
│       └── useAuth.ts    # Auth hook
├── public/
│   └── index.html
└── dx.config.json
```
