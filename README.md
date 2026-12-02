# cg-component starter for Laravel for Rust

[Laravel for Rust](https://laravel.com/rust/docs)（beta）的空白專案，已接好 cg-component 元件框架的 Rust 版。

cg-component 原本是 PHP（Laravel 13 + Blade）的元件框架，設計原則是：伺服器端渲染 HTML、狀態都放在 GET 查詢字串、沒有 JavaScript 也能用。Laravel for Rust 不能跑 Blade（它的樣板是 MiniJinja），所以這裡的元件改成 **Rust struct 自己輸出 HTML**，輸出的結構跟 PHP 版一致，因此 **CSS（和之後的 JS）可以原封不動共用**。

## 需求

- Rust 1.99 以上
- Node.js 22.18+ 或 24.11+
- Laravel CLI：`curl -fsSL https://laravel.com/install.sh | sh`
  （如果 PATH 上已經有 Composer 版的 `laravel` 指令，安裝後用 `laravel --version` 確認開頭是 `Laravel CLI`；需要兩個並存時，可以把 `~/.laravel/bin/laravel` 改名，例如 `laravel-rust`）

## 開始使用

```bash
cp .env.example .env
```

```bash
laravel key:generate
```

```bash
npm install
```

```bash
laravel migrate
```

```bash
laravel dev
```

打開 <http://localhost:8000/components> 會看到範例頁。`/` 仍是 Laravel 預設的 Inertia + React 歡迎頁，不需要可以拿掉。

資料庫預設是 SQLite（`storage/app/database.sqlite`，第一次連線時自動建立）。要改用 PostgreSQL，把 `Cargo.toml` 的 `database-sqlite` feature 換成 `database-postgres`，再改 `.env` 的 `DB_CONNECTION`、`DATABASE_URL` 和 `src/config/database.rs`。

## 專案結構（cg-component 相關的部分）

| 位置 | 用途 |
| --- | --- |
| `crates/cg-component/` | 元件 crate：`Badge`、`Button`、`Icon`，以及樣板函式 |
| `crates/cg-component/tests/php_parity.rs` | 與 PHP 版 snapshot 比對 HTML 結構的測試 |
| `crates/cg-component/tests/fixtures/php/` | 從 PHP 專案複製來的 snapshot（`tests/Snapshots/ComponentShowcase`） |
| `resources/css/cg-component.css` | 從 PHP 專案產生的元件 CSS，**不要手改** |
| `resources/css/site.css` | 伺服器端渲染頁面的 Tailwind 入口（載入 cg-component.css） |
| `resources/views/layouts/site.html` | 伺服器端渲染頁面的版型 |
| `scripts/sync-php-assets.py` | 從 PHP 專案同步 CSS 與 snapshot |
| `src/app.rs` | `with_views` 裡呼叫 `cg_component::register(views)` 註冊樣板函式 |

## 使用元件

### 在 Rust 裡建構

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

`render()` 回傳 Laravel 的 `Html`，用 `View::with_html` 傳進樣板才不會被跳脫，也可以直接當成回應回傳。選項（顏色、尺寸、樣式）是 enum，打錯在編譯期就會發現。PHP 版會丟例外的規則（例如 icon-only 按鈕沒有 icon），Rust 版會 panic；樣板函式則回傳樣板錯誤。

### 在樣板裡呼叫

```jinja
{{ cg_badge("Draft", color="warning", icon="warning") }}
{{ cg_button("下一步", variant="outline", icon="chevron-right", icon_position="after") }}
{{ cg_button("關閉", variant="ghost", color="neutral", size="sm", icon="x", icon_only=true) }}
{{ cg_button("送出", type="submit", name="action", value="save", attrs={"class": "w-full", "data-x": 1}) }}
{{ cg_icon("info", size="lg", label="說明") }}
```

文字一律會跳脫；只有標成 safe 的值（`|safe`、`caller()`）會當成 HTML。不認得的參數會直接報錯，不會被默默忽略。

| 函式 | 參數 |
| --- | --- |
| `cg_badge(label, …)` | `color`、`size`、`icon`、`rounded`、`attrs` |
| `cg_button(label, …)` | `color`、`size`、`variant`、`icon`、`icon_position`、`icon_only`（`true` 或無障礙標籤文字）、`disabled`、`type`、`name`、`value`、`attrs` |
| `cg_icon(name, …)` | `size`、`label`、`attrs` |

`attrs` 的規則跟 PHP 的 `attributes()` 一樣：`class` 接字串或陣列，附加在元件自己的 class 後面；`true` 輸出成 `name=""`，`false` 和 `none` 不輸出。

## 跟 PHP 專案同步

PHP 專案是 HTML 與 CSS 的唯一來源。PHP 那邊改了樣式或 snapshot 之後：

```bash
python3 scripts/sync-php-assets.py /path/to/CGWebFramework
```

腳本用跟 PHP `ComponentPackageBuilder` 相同的切法，從 PHP 的 `resources/css/app.css` 產生 `resources/css/cg-component.css`（元件區段原文照抄），並把 snapshot 複製到測試 fixtures。它也會檢查 CSS 的 sha256 跟 snapshot manifest 是否一致。同步完跑一次 `cargo test --workspace`，就知道 Rust 元件的輸出有沒有跟上。

## 移植一個新元件

1. 讀 PHP 版的 `app/Component/<Name>/<Name>.php`（選項與驗證）和 `<Name>View.blade.php`（HTML 結構）。
2. 在 `crates/cg-component/src/` 新增 `<name>.rs`：寫 builder struct 並 `impl Component`（`write_html`）。根節點的 class 用 `Attributes::render(&[...預設 class])` 輸出，順序跟 PHP 的 `attributesHtml()` 一樣。
3. 在 `lib.rs` 匯出，在 `jinja.rs` 加上 `cg_<name>` 樣板函式。
4. 在 `tests/php_parity.rs` 加一個測試：從 snapshot 取出同一個元件，跟 Rust 的輸出比對。比對會忽略 Blade 的縮排空白和屬性順序，其他（標籤、屬性、class、文字）都要一致。

## 已知限制

- 目前只移植了 Badge、Button、Icon（Button 繼承自 PHP 的 `Action`）。
- PHP 版的互動功能（Linker、`renderBlade`、`renderObject`、`renderAuto`）還沒移植。`data-state-set`、`data-state-toggle` 屬性會輸出（`state_set`、`opens_modal` 等），但要讓它們真正動起來，還得把 PHP 的 `resources/js` runtime 搬過來。
- Laravel for Rust 還在 beta，API 可能會變。

## 指令

- 測試：`cargo test --workspace`
- Lint：`cargo clippy --workspace --all-targets -- -D warnings`
- 格式化：`cargo fmt --all`
- 前端檢查：`npm run check`、`npm run types:check`
- 建置前端：`npm run build`

## 授權

MIT。Laravel for Rust 本身同樣以 [MIT license](https://opensource.org/licenses/MIT) 授權。
