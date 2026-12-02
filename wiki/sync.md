# 跟 PHP 專案同步

PHP 專案是 HTML、CSS、JavaScript 與翻譯的唯一來源。PHP 那邊改了之後：

```bash
python3 scripts/sync-php-assets.py /path/to/CGWebFramework
```

路徑預設是 `$CG_PHP_PATH`，再來是 `../CGWebFramework`。腳本做四件事：

| 產出 | 來源與做法 |
| --- | --- |
| `resources/css/cg-component.css` | 從 PHP `resources/css/app.css` 切出，跟 `ComponentPackageBuilder` 相同：primary 色票 fallback、共用區段、元件 marker 之後全部。元件規則原文照抄 |
| `resources/js/cg/` | 從 `components.js` 與 `runtime.js` 追 import（靜態與字面量動態 import），複製整個依賴樹；`linker/actions.js` 切在 `// make:linker-action`，只留內建動作。引用未宣告的 npm 套件會直接失敗 |
| `resources/js/cg-lang.json` | runtime 用到的翻譯：`lang/<locale>/linker.php` 整份、`view.php` 的 `notify` 與 `validation`。需要 `php` 指令 |
| `crates/cg-component/tests/fixtures/php/` | PHP 的視覺 snapshot（`tests/Snapshots/ComponentShowcase`） |

腳本也會檢查 CSS 的 sha256 跟 snapshot manifest 是否一致。同步完：

```bash
cargo test --workspace
```

`php_parity` 測試會告訴你 Rust 元件的輸出有沒有跟上 snapshot，`tests/runtime.rs` 檢查伺服器端的協定。

::: tip npm 套件
runtime 的圖表模組會 import `chart.js`、`@amcharts/amcharts5` 等套件，所以 `package.json` 帶著 PHP 版的 npm peers。只在用到圖表時才會載入。
:::
