# Using Components

cg-component started as a PHP (Laravel + Blade) framework: server-rendered HTML, state in the GET query string, usable without JavaScript. Laravel for Rust uses MiniJinja templates and can't run Blade, so here **Rust structs render their own HTML**, with the same structure as the PHP version.

## Building in Rust

```rust
use cg_component::{Badge, Button, ButtonType, Color, Component};
use laravel::prelude::*;
use laravel::view::View;

pub async fn show() -> View {
    let status = Badge::new("Paid").color(Color::Success).icon("check").render();
    let save = Button::new("Save").icon("check").button_type(ButtonType::Submit).render();

    view("orders.show", ()).with_html("status", status).with_html("save", save)
}
```

`render()` returns Laravel's `Html`. Pass it with `View::with_html` so the template doesn't escape it, or return it as a response. Colors, sizes and variants are enums, so typos fail at compile time. Rules that throw in PHP (such as an icon-only button without an icon) panic in Rust.

## Calling from templates

```jinja
{{ cg_badge("Draft", color="warning", icon="warning") }}
{{ cg_button("Next", variant="outline", icon="chevron-right", icon_position="after") }}
{{ cg_button("Close", variant="ghost", color="neutral", size="sm", icon="x", icon_only=true) }}
{{ cg_button("Send", type="submit", name="action", value="save", attrs={"class": "w-full", "data-x": 1}) }}
{{ cg_icon("info", size="lg", label="Help") }}
```

Text is always escaped; only values marked safe (`|safe`, `caller()`) are treated as HTML. Unknown arguments are errors.

| Function | Arguments |
| --- | --- |
| `cg_badge(label, …)` | `color`, `size`, `icon`, `rounded`, `attrs` |
| `cg_button(label, …)` | `color`, `size`, `variant`, `icon`, `icon_position`, `icon_only`, `disabled`, `type`, `name`, `value`, `attrs` |
| `cg_icon(name, …)` | `size`, `label`, `attrs` |
| `cg_head()` | For the layout's `<head>`: CSRF, render token and endpoint meta tags |
| `cg_html_attrs()` | For the layout's `<html>`: ` data-cg-endpoints="…"` |

`attrs` follows PHP's `attributes()`: `class` takes a string or a list and is appended after the component's own classes; `true` renders as `name=""`; `false` and `none` are omitted.

## Porting a new component

1. Read the PHP `app/Component/<Name>/<Name>.php` (options and validation) and `<Name>View.blade.php` (HTML structure).
2. Add `crates/cg-component/src/<name>.rs`: a builder struct that implements `Component` (`write_html`). Render the root element's classes with `Attributes::render(&[...default classes])`, in the same order as PHP's `attributesHtml()`.
3. Export it from `lib.rs` and add a `cg_<name>` template function in `jinja.rs`.
4. Add a test to `tests/php_parity.rs` that takes the same component from a snapshot and compares it with the Rust output. The comparison ignores indentation and attribute order; tags, attributes, classes and text must match.
