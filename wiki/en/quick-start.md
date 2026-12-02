# Quick Start

## Requirements

- Rust 1.99 or later
- Node.js 22.18+ or 24.11+
- Laravel CLI: `curl -fsSL https://laravel.com/install.sh | sh`

::: tip Two `laravel` commands
If the Composer `laravel` command is already on your PATH, check that `laravel --version` starts with `Laravel CLI` after installing. To keep both, rename `~/.laravel/bin/laravel`, for example to `laravel-rust`.
:::

## Install and run

```bash
cp .env.example .env
laravel key:generate
npm install
laravel migrate
laravel dev
```

- <http://localhost:8000/components>: the component examples.
- <http://localhost:8000/runtime>: the render fragment and Linker examples. Linker needs a logged-in user; with `APP_DEBUG=true` the page offers a demo login.

The database defaults to SQLite (`storage/app/database.sqlite`, created on first connection).

::: warning Tests need `.env` too
`cargo test` reads `.env`. Without it, the database config falls back to PostgreSQL and the app fails to boot, so copy `.env.example` first (CI does the same).
:::

## Project layout

| Path | Purpose |
| --- | --- |
| `crates/cg-component/` | The component crate: `Badge`, `Button`, `Icon`, template functions |
| `crates/cg-component/src/runtime/` | Server side of render fragments and Linker |
| `crates/cg-component/tests/php_parity.rs` | Compares the HTML structure with the PHP snapshots |
| `resources/css/cg-component.css` | Component CSS generated from PHP; **don't edit** |
| `resources/js/cg/` | JavaScript runtime synced from PHP; **don't edit** |
| `resources/js/cg-lang.json` | Translations the runtime uses; **don't edit** |
| `resources/js/site.js` | JS entry for server-rendered pages; calls the runtime's `boot()` |
| `resources/views/layouts/site.html` | Layout for server-rendered pages |
| `src/cg/` | This app's fragments and Linker components, registered in `register()` |
| `scripts/sync-php-assets.py` | Syncs CSS, JS, translations and snapshots from the PHP project |

## Commands

| Task | Command |
| --- | --- |
| Tests | `cargo test --workspace` |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Format | `cargo fmt --all` |
| Frontend checks | `npm run check`, `npm run types:check` |
| Build frontend | `npm run build` |
