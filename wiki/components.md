# 使用元件

cg-component 原本是 PHP（Laravel + Blade）的元件框架：伺服器端渲染 HTML、狀態放在 GET 查詢字串、沒有 JavaScript 也能用。Laravel for Rust 的樣板是 MiniJinja，不能跑 Blade，所以這裡的元件是 **Rust struct 自己輸出 HTML**，輸出結構跟 PHP 版一致。

## 在 Rust 裡建構

```rust
use cg_component::{Badge, Button, ButtonType, Color, Component};
use laravel::prelude::*;
use laravel::view::View;

pub async fn show() -> View {
    let status = Badge::new("已付款").color(Color::Success).icon("check").render();
    let save = Button::new("儲存").icon("check").button_type(ButtonType::Submit).render();

    view("orders.show", ()).with_html("status", status).with_html("save", save)
}
```

`render()` 回傳 Laravel 的 `Html`。用 `View::with_html` 傳進樣板才不會被跳脫，也可以直接當成回應回傳。顏色、尺寸、樣式是 enum，打錯在編譯期就會發現。PHP 版會丟例外的規則（例如 icon-only 按鈕沒有 icon），Rust 版會 panic。

## 在樣板裡呼叫

```jinja
{{ cg_badge("Draft", color="warning", icon="warning") }}
{{ cg_button("下一步", variant="outline", icon="chevron-right", icon_position="after") }}
{{ cg_button("關閉", variant="ghost", color="neutral", size="sm", icon="x", icon_only=true) }}
{{ cg_button("送出", type="submit", name="action", value="save", attrs={"class": "w-full", "data-x": 1}) }}
{{ cg_icon("info", size="lg", label="說明") }}
```

文字一律跳脫，只有標成 safe 的值（`|safe`、`caller()`）會當成 HTML。不認得的參數直接報錯。

| 函式 | 參數 |
| --- | --- |
| `cg_badge(label, …)` | `color`、`size`、`icon`、`rounded`、`attrs` |
| `cg_button(label, …)` | `color`、`size`、`variant`、`icon`、`icon_position`、`icon_only`、`disabled`、`type`、`name`、`value`、`attrs` |
| `cg_icon(name, …)` | `size`、`label`、`attrs` |
| `cg_head()` | 版型 `<head>` 用：CSRF、render token、端點 meta 標籤 |
| `cg_html_attrs()` | 版型 `<html>` 用：` data-cg-endpoints="…"` |

`attrs` 的規則跟 PHP 的 `attributes()` 一樣：`class` 接字串或陣列，附加在元件自己的 class 後面；`true` 輸出成 `name=""`，`false` 和 `none` 不輸出。

## 移植一個新元件

1. 讀 PHP 版的 `app/Component/<Name>/<Name>.php`（選項與驗證）和 `<Name>View.blade.php`（HTML 結構）。
2. 在 `crates/cg-component/src/` 新增 `<name>.rs`，寫 builder struct 並 `impl Component`（`write_html`）。根節點的 class 用 `Attributes::render(&[...預設 class])` 輸出，順序跟 PHP 的 `attributesHtml()` 一樣。
3. 在 `lib.rs` 匯出，在 `jinja.rs` 加上 `cg_<name>` 樣板函式。
4. 在 `tests/php_parity.rs` 加測試：從 snapshot 取出同一個元件，跟 Rust 的輸出比對。比對會忽略縮排空白和屬性順序，其他（標籤、屬性、class、文字）都要一致。
