# Linker

Linker is RPC between the DOM and server components. The browser sends "which method, with what arguments"; the server replies with

- `data`, written into the client state store, where attributes such as `data-state-text` display it
- `pipeline`, a sequence of named actions from the action table

**There is no eval.** The server sends data, not code: the browser can only run the actions `resources/js/cg/linker/actions.js` registers.

## Writing a component

```rust
use cg_component::runtime::linker::{Action, Args, LinkerComponent, LinkerContext, LinkerResponse};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
pub struct Counter {
    count: i64,
}

impl LinkerComponent for Counter {
    const ALIAS: &'static str = "counter";
    const METHODS: &'static [&'static str] = &["increment"];

    async fn call(&mut self, _: &LinkerContext, _method: &str, _args: Args) -> laravel::Result<LinkerResponse> {
        self.count += 1;
        Ok(LinkerResponse::ok().data("count", self.count).then(Action::toast("success", "+1")))
    }
}
```

| Item | Meaning |
| --- | --- |
| `ALIAS` | The `data-linker` value, `^[a-z][a-zA-Z0-9]*$` |
| `METHODS` | Methods the browser may call (PHP's `#[Computable]`); others get a policy failure |
| `MODE` | `LinkerMode::Stateful` (default) or `LinkerMode::Stateless` |
| `ALLOWS_REFERER_URLS` | Page paths calls may come from (`/orders/*`); empty allows any page |
| `mount` | Sets up a stateful instance from the page's parameters |
| `booted` | Runs before every call, after the state is restored |
| `call` | Handles a method. Validation and authorization go here |

Register it at startup (this app does so in `src/cg/mod.rs`):

```rust
cg_component::runtime::linker::register::<Counter>();
```

## Mounting

The Linker endpoints need a logged-in user, and so does mounting. In a handler:

```rust
use cg_component::runtime::{self, Allow, linker};

let mount = linker::mount::<Counter, User>(&user, linker::Args::new()).await?;
let attrs = mount.html()
    + &runtime::render_object("counter", &[Allow::Render, Allow::StateRead, Allow::StateWrite]).render(&[]);

view("page", data! {}).with_html("counter_attrs", laravel::view::Html::raw(attrs))
```

```html
<div{{ counter_attrs }} data-state-init="count=0">
    Count: <output data-state-text="count">0</output>
    <button type="button" data-linker-call="increment">+1</button>
</div>
```

For `data` to reach the client state, the host must also be a render object with `state:write` (the `render_object` above).

::: warning Two common mistakes
- Triggers must be **inside** the host: `data-linker-call` binds the host's descendants only, not the host itself.
- Put `data-linker-args="form"` on the **submit button**, not on the `<form>`. To collect a form, the runtime first dispatches a submit event so guards can cancel; a submit binding on the form catches that event and cancels itself.
:::

The trigger attributes (`data-linker-call`, `-args`, `-value`, `-extra`, `-on`, `-debounce`, `-confirm`…) are exactly the PHP ones; the header of `resources/js/cg/linker.js` documents them. For several triggers on one element, `linker::bind(&json!([...]))` produces `data-linker-bind`.

## Stateful vs stateless

| | Stateful | Stateless |
| --- | --- | --- |
| State | Kept in the cache (`linker:{user}:{uuid}`) | None; a new component per call |
| The page holds | An instance uuid + `rev` | A signed, expiring URL |
| Endpoint | `POST /{prefix}/linker` | `POST /{prefix}/linker/stateless/{alias}/call?…&signature=…` |
| Request | `{component, instance, rev, method, args}` | `{method, args}` |
| Reply adds | `instance`, `rev` | The renewed `url` |
| Mount parameters | Yes | Not accepted |

A stateful call locks the instance (waiting up to 3 seconds before answering "busy"), checks `rev`, and on success saves the state with `rev + 1`. An instance expires after 30 idle minutes and lives 8 hours at most. A stateless URL expires after 30 idle minutes and is renewed on success or validation failure, also for 8 hours at most; another user or a tampered URL gets a 403.

## Responses and actions

```rust
LinkerResponse::ok()
    .data("greeting", "Hello")
    .then(Action::toast("success", "Hello"))
    .then(Action::render_fragment("#clock", "clock", json!({ "label": "Now" })))
    .catch(Action::focus("#name"))
    .always(Action::state_set("ui", "busy", false));

LinkerResponse::validation([("name", "Enter a name.")]);
LinkerResponse::policy("Not allowed.");
LinkerResponse::not_found();
```

Built-in actions (arguments are checked against PHP's `LinkerAction` specs; `?` means optional):

| Action | Arguments |
| --- | --- |
| `dom.scrollTo` | `target` |
| `dom.class` | `target`, `class`, `on?` |
| `form.focus` | `target` |
| `form.reset` | `target?` |
| `state.set` | `scope`, `key`, `value` |
| `state.clear` | `scope` |
| `render.fragment` | `target`, `name`, `params?`, `fresh?` |
| `render.page` | `name`, `params?`, `url?` |
| `dom.repeat` | `items`, `ref?`, `mode?` |
| `ui.toast` | `level`, `message` |
| `ui.confirm` | `message`, `title?`, `label?`, `target?`, `level?`, `destructive?` |

For a custom action use `Action::new("app.name", json!({...}))`: the name must look like `scope.name`, and the action must be registered in JavaScript.

## Errors

| `kind` | HTTP | When |
| --- | --- | --- |
| `validation` | 200 | `LinkerResponse::validation`, or `call` returns a 422 error |
| `policy` | 200 / 401 / 403 / 404 | Not logged in (401), bad signature (403), unregistered component (404), unexposed method, referer mismatch |
| `service` | 200 | Lock timeout, `not_found()` |
| `expired` | 409 | Instance missing, expired or another user's; URL expired |
| `conflict` | 409 | `rev` mismatch; the reply carries the server's `rev` |
| `fatal` | 200 | `call` returns any other error; the message is included only in debug mode |

Default messages are the strings from PHP's `lang/zh_TW/linker.php`. A malformed request (an invalid `method`, say) gets a 422.
