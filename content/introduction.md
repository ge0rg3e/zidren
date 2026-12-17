# Introduction

Zidren is an experimental full-stack Rust framework with single-file components. Choose server, client or hybrid rendering for each page. Write the UI in `.zidren`, keep Rust handlers in a neighboring `server.rs`, and ship the server and assets as one executable. Interactive components generate browser JavaScript. Hybrid and client pages use client-side navigation by default. Server-only pages skip the Zidren runtime.

Browse the [feature index](/docs/features.md) to find a specific capability or open [Examples](/examples) to try the UI and explore backend projects.

## Build your first app

1. [Install the CLI](/docs/installation.md) and create a project.
2. [Create a page](/docs/pages.md) that reads a name from the URL.
3. [Extract a component](/docs/components.md) and pass it content.
4. [Add state](/docs/state.md) for interactions in the browser.
5. [Save notes](/docs/handlers.md) with a form, a Rust handler and SQLite.
6. [Call Rust from a component](/docs/requests.md) and [expose JSON](/docs/api.md) with typed handlers.
7. [Define a model](/docs/orm.md) and choose SQLite, PostgreSQL, MySQL or MariaDB.

## Project structure

```text
my-app/
  zidren.toml                 # Project name and port
  public/                     # Assets served from /
  app/
    middleware.rs             # Optional request checks
    lib.rs                    # Shared Rust code imported via crate::app
    routes/
      layout.zidren           # Shared shell
      page.zidren             # GET /
      server.rs               # Optional loader and actions
      api/books/api.rs        # JSON endpoint at /api/books
    components/
      Notice.zidren           # Reusable UI
  database/migrations/        # Local SQLite migrations
  database/orm/               # Migrations for the active ORM driver
```

## Choose a starting point

Use the default template for a site or a small app. For authentication and persistent tasks, start with [Studio](/docs/authentication.md). Zidren is in preview and has not undergone a production security audit.

Working with an AI assistant? See the [AI guide](/docs/ai.md) for a single Markdown file with the entire manual.
