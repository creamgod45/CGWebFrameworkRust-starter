# 快速上手

## 需求

- Rust 1.99 以上
- Node.js 22.18+ 或 24.11+
- Laravel CLI：`curl -fsSL https://laravel.com/install.sh | sh`

::: tip 兩個 `laravel` 指令
如果 PATH 上已經有 Composer 版的 `laravel`，安裝後用 `laravel --version` 確認開頭是 `Laravel CLI`。需要兩個並存時，可以把 `~/.laravel/bin/laravel` 改名，例如 `laravel-rust`。
:::

## 安裝與啟動

```bash
cp .env.example .env
laravel key:generate
npm install
laravel migrate
laravel dev
```

- <http://localhost:8000/components>：元件範例頁。
- <http://localhost:8000/runtime>：片段渲染與 Linker 範例。Linker 需要登入；`APP_DEBUG=true` 時頁面上有「用示範帳號登入」。

資料庫預設是 SQLite（`storage/app/database.sqlite`，第一次連線時自動建立）。

::: warning 測試也需要 `.env`
`cargo test` 會讀 `.env`。沒有 `.env` 時資料庫設定會退回 PostgreSQL 而啟動失敗，所以先複製 `.env.example`（CI 也是這樣做）。
:::

## 專案結構

| 位置 | 用途 |
| --- | --- |
| `crates/cg-component/` | 元件 crate：`Badge`、`Button`、`Icon`、樣板函式 |
| `crates/cg-component/src/runtime/` | 片段渲染與 Linker 的伺服器端 |
| `crates/cg-component/tests/php_parity.rs` | 與 PHP snapshot 比對 HTML 結構 |
| `resources/css/cg-component.css` | 從 PHP 產生的元件 CSS，**不要手改** |
| `resources/js/cg/` | 從 PHP 同步的 JavaScript runtime，**不要手改** |
| `resources/js/cg-lang.json` | runtime 用到的翻譯，**不要手改** |
| `resources/js/site.js` | 伺服器端渲染頁面的 JS 入口，呼叫 runtime 的 `boot()` |
| `resources/views/layouts/site.html` | 伺服器端渲染頁面的版型 |
| `src/cg/` | 本專案的片段與 Linker 元件，在 `register()` 註冊 |
| `scripts/sync-php-assets.py` | 從 PHP 專案同步 CSS、JS、翻譯與 snapshot |

## 指令

| 用途 | 指令 |
| --- | --- |
| 測試 | `cargo test --workspace` |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| 格式化 | `cargo fmt --all` |
| 前端檢查 | `npm run check`、`npm run types:check` |
| 建置前端 | `npm run build` |
