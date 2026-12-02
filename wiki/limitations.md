# 與 PHP 版的差異

## 元件

- 目前只移植 Badge、Button（繼承自 PHP 的 `Action`）、Icon。
- PHP 會丟例外的地方，Rust builder 會 panic，樣板函式回傳樣板錯誤。

## 片段渲染

- 白名單是註冊的名稱，不是 controller 類別。
- 沒有 PHP 的分頁 rebase（重畫時保留頁碼）與 HTML 壓縮。
- 指紋用 SHA-256（PHP 是 xxh128）。瀏覽器只比對字串，不影響行為。
- 端點 URL 是相對路徑；PHP 的 meta 裡是絕對網址。同源使用沒有差別。

## Linker

- 沒有 `#[Computable]`、`#[Validate]`、`#[RequiresAuth]`、`#[RequiresVerified]`、`#[Authorize]` 這些屬性：公開的方法列在 `METHODS`，驗證與授權寫在 `call` 裡。
- `ALLOWS_REFERER_URLS` 只支援路徑樣式，不支援路由名稱；沒有 `require_referer` 設定（沒有 Referer 一律放行）。
- 有效期限（閒置 30 分鐘、續期間隔 90 秒、最長 8 小時、最低送出間隔 0.8 秒）是常數，不是設定檔。
- 沒有 `dd()` / dump 的除錯面板資料。

## 前端

- `resources/js/Events/*` 裡 PHP 專案自己的業務事件（登入、上傳等）不在同步範圍內，只有 runtime 用到的模組。
- Laravel for Rust 還在 beta，API 可能會變。
