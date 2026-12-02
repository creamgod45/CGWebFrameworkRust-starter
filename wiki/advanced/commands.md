# 常用指令

## 開發

```bash
cp .env.example .env
laravel key:generate
npm install
laravel migrate
laravel dev
```

`laravel` 是 Laravel for Rust 的 CLI。等價的寫法是直接跑應用程式的 binary：`cargo run -- <指令>`。

::: tip 跟 PHP 的 Laravel Installer 撞名
如果你的 `PATH` 裡 `laravel` 是 PHP 的 Laravel Installer（`laravel list` 只看到 `new`、`package`），就改用 `cargo run -- <指令>`。
:::

| 指令 | 作用 |
|---|---|
| `laravel dev` / `npm run dev` | 同時跑 server（改 Rust 自動重啟）、queue worker、Vite |
| `cargo run -- serve` | 只跑 server |
| `cargo run -- migrate` | 跑 migrations |
| `cargo run -- migrate:fresh` | 清空資料庫重跑 |
| `cargo run -- make:migration create_customers_table` | 產生 migration |
| `cargo run -- route:list` | 列出路由；cg 的四條在 `/{prefix}/…` 底下 |
| `cargo run -- cache:clear` | 清 cache —— **會清掉所有進行中的 Linker 實例** |
| `cargo run -- key:generate` | 產生 `APP_KEY` —— **端點前綴與所有簽章 URL 都會改變** |
| `cargo run -- list` | 全部指令 |

## 測試與檢查

```bash
cargo test --workspace
```

```bash
DB_CONNECTION=sqlite DATABASE_URL='sqlite::memory:' cargo test --workspace
```

```bash
cargo test -p cg-component --test php_parity
```

```bash
cargo clippy --workspace --all-targets
```

```bash
npm run build
```

```bash
npm run types:check
```

## 同步

```bash
python3 scripts/sync-php-assets.py /path/to/CGWebFramework
```

見[跟 PHP 專案同步](./sync)。

## 這份 wiki

```bash
cd wiki && npm install && npm run dev
```

```bash
cd wiki && npm run build
```

`build` 會檢查死連結；部署到子路徑時設 `WIKI_BASE=/路徑/`。

## 稽核

PHP 版有 `php artisan linker:list`（列出元件、方法、動作並檢查一對一）。Rust 版沒有對應指令，用 grep 做同樣的事：

### 攻擊面：註冊的元件與公開的方法

```bash
grep -rn "linker::register::<" src
```

```bash
grep -rn -A1 "const ALIAS\|const METHODS" src/cg
```

每一行 `METHODS` 都是前端能呼叫的方法。PR 新增了方法 → 審查它有沒有授權與驗證（[檢查表](/security/checklist)）。

### 片段白名單

```bash
grep -rn "render::register(" src
```

### 動作：Rust 的表 vs JS 的實作

```bash
sed -n '/^pub const BUILTIN_ACTIONS/,/^];/p' crates/cg-component/src/runtime/linker/response.rs \
  | grep -oE '"[a-z]+\.[a-zA-Z]+"' | tr -d '"' | sort -u > /tmp/rust-actions
grep -o "^register('[^']*'" resources/js/cg/linker/actions.js | sed "s/register('//;s/'//" | sort -u > /tmp/js-actions
diff /tmp/rust-actions /tmp/js-actions
```

目前唯一的差異是 `< ui.test`（只在 Rust 那邊；見 [Action 控管](./actions)）。

### 自訂動作：Rust 用到的每個名稱 JS 都有

```bash
grep -rhoE 'Action::new\("[a-z0-9]+\.[a-zA-Z0-9]+"' src | sort -u
```

```bash
grep -rhoE "registerLinkerAction\('[^']+'" resources/js --exclude-dir=cg | sort -u
```

### 原樣輸出的 HTML

```bash
grep -rnE 'Html::raw|\|safe' src resources/views
```

每一處都要確認插進去的值不是使用者資料，或已經 `escape` 過。

### 除錯輸出

```bash
grep -rn "dbg!\|eprintln!\|println!" src
```
