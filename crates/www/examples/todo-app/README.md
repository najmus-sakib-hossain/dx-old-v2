# Todo App Example

A complete todo application demonstrating forms and state management with dx-www.

## Features

- Add, complete, and delete todos
- Filter by status (all, active, completed)
- Persist to local storage
- Form validation

## Running

```bash
cd examples/todo-app
dx dev
```

Open http://localhost:3000 to see the app.

## Building

```bash
dx build
```

## Project Structure

```
todo-app/
├── src/
│   ├── App.tsx          # Main application
│   ├── TodoList.tsx     # Todo list component
│   ├── TodoItem.tsx     # Individual todo item
│   ├── AddTodo.tsx      # Add todo form
│   └── Filter.tsx       # Filter controls
├── public/
│   └── index.html
└── dx.config.json
```
