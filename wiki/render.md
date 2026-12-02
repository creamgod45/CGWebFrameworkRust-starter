# 片段渲染

PHP 版的 `renderBlade` / `renderAuto` / `renderObject` 讓頁面向伺服器要一段 HTML 塞回 DOM。瀏覽器端是同步過來的 `resources/js/cg/renderBlade.js`，伺服器端由 `cg_component::runtime::render` 實作同樣的協定。

## 接線

```rust
// src/routes/web.rs
cg_component::runtime::routes::<User>(route);

// src/app.rs，web 中介層（session 啟動之後）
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

端點放在由 `APP_KEY` 以 HMAC-SHA256 衍生的前綴底下（跟 PHP `SiteEndpoints` 相同演算法），每個站不同：

| 端點 | 用途 |
| --- | --- |
| `POST /{前綴}/render` | 渲染片段 |
| `POST /{前綴}/render/token` | 換新的 render token（上一頁回來時用，每分鐘 60 次） |

## 註冊片段

PHP 用 controller 類別名稱當白名單；Rust 改成用名稱註冊，**註冊表就是白名單**。沒註冊的名稱回 422。

```rust
use cg_component::runtime::render::{self, RenderInput};
use laravel::view::Html;

render::register("clock", |input: RenderInput| async move {
    let label = input.param("label").unwrap_or("伺服器時間");
    Ok(Html::raw(format!("<p>{label}</p>")))
});
```

`RenderInput` 有 `method`、`params`（`data-param-*`）、`target`、`url`（發出請求的頁面）。本專案的片段放在 `src/cg/`，在 `src/cg/mod.rs` 的 `register()` 註冊。

## 屬性

```rust
use cg_component::runtime::{self, Allow, render::RenderMethod};

// 載入後自動渲染進自己
runtime::render_auto("clock", RenderMethod::Components, &[("pageSize", "10")]);
// 點擊時渲染進 #clock
runtime::render_trigger("clock", RenderMethod::Components, Some("#clock"), &[]);
// 狀態與渲染權限的容器
runtime::render_object("clockDemo", &[Allow::Render, Allow::StateRead]);
```

回傳 `Attributes`，可以直接 `.attributes(...)` 加到元件上，或 `.render(&[])` 輸出成字串給樣板。參數名稱跟 PHP 一樣轉成 kebab-case（`pageSize` → `data-param-page-size`）。

| `RenderMethod` | 瀏覽器的做法 |
| --- | --- |
| `Components` | 換掉目標的內容；參與指紋比對 |
| `Toast` | 長出一則新的 toast |
| `Page` | 換掉整個 body 並推 history |
| `Isolated` | 放進 shadow root |

## 協定

瀏覽器送 multipart：`name`、`method`、`target`、`url`、`params[key]`、`fingerprint`、`key`。回應：

```json
{"method": "components", "name": "clock", "target": "#clock",
 "key": "<下一個 token>", "fingerprint": "…", "html": "…"}
```

- **render token 一次性**：每個 session 保留最近 16 個，用過的再送一次回 419。每次回應都附上新的 `key`。
- **指紋**：只有 `components` 有。瀏覽器送回的指紋跟這次一樣時，回 `"unchanged": true` 且不帶 `html`，DOM 不動。
- 驗證錯誤回 422，格式跟 Laravel 一樣（`message` + `errors`）。
