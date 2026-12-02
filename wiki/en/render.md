# Render Fragments

PHP's `renderBlade` / `renderAuto` / `renderObject` let a page ask the server for a piece of HTML and put it into the DOM. The browser side is the synced `resources/js/cg/renderBlade.js`; `cg_component::runtime::render` implements the same protocol on the server.

## Wiring

```rust
// src/routes/web.rs
cg_component::runtime::routes::<User>(route);

// src/app.rs, in the web middleware group (after the session starts)
web.append(cg_component::runtime::share_head);
```

```html
<!-- resources/views/layouts/site.html -->
<html lang="zh-Hant"{{ cg_html_attrs() }}>
<head>
    {{ cg_head() }}
    {{ vite("resources/js/site.js") }}
</head>
```

The endpoints live under a prefix derived from `APP_KEY` with HMAC-SHA256 (the same algorithm as PHP's `SiteEndpoints`), so every site has its own URLs:

| Endpoint | Purpose |
| --- | --- |
| `POST /{prefix}/render` | Renders a fragment |
| `POST /{prefix}/render/token` | Issues a fresh render token (for pages restored from history; 60 per minute) |

## Registering fragments

PHP whitelists controller class names. Rust registers fragments by name, and **the registry is the whitelist**: unregistered names get a 422.

```rust
use cg_component::runtime::render::{self, RenderInput};
use laravel::view::Html;

render::register("clock", |input: RenderInput| async move {
    let label = input.param("label").unwrap_or("Server time");
    Ok(Html::raw(format!("<p>{label}</p>")))
});
```

`RenderInput` carries `method`, `params` (`data-param-*`), `target` and `url` (the page that asked). This app keeps its fragments in `src/cg/` and registers them in `register()` in `src/cg/mod.rs`.

## Attributes

```rust
use cg_component::runtime::{self, Allow, render::RenderMethod};

// Render into itself after the page loads
runtime::render_auto("clock", RenderMethod::Components, &[("pageSize", "10")]);
// Render into #clock on click
runtime::render_trigger("clock", RenderMethod::Components, Some("#clock"), &[]);
// A container granting state and render permissions
runtime::render_object("clockDemo", &[Allow::Render, Allow::StateRead]);
```

They return `Attributes`: add them to a component with `.attributes(...)`, or `.render(&[])` them into a string for a template. Parameter names become kebab-case as in PHP (`pageSize` → `data-param-page-size`).

| `RenderMethod` | What the browser does |
| --- | --- |
| `Components` | Replaces the target's content; takes part in fingerprinting |
| `Toast` | Adds a new toast |
| `Page` | Replaces the body and pushes history |
| `Isolated` | Puts it in a shadow root |

## Protocol

The browser posts multipart fields `name`, `method`, `target`, `url`, `params[key]`, `fingerprint` and `key`. The reply:

```json
{"method": "components", "name": "clock", "target": "#clock",
 "key": "<next token>", "fingerprint": "…", "html": "…"}
```

- **Render tokens are one-time**: each session keeps the latest 16, and a used one gets a 419. Every reply carries a new `key`.
- **Fingerprints** apply to `components` only. When the fingerprint the browser sent matches, the reply has `"unchanged": true` and no `html`, and the DOM is left alone.
- Validation errors get a 422 in Laravel's format (`message` + `errors`).
