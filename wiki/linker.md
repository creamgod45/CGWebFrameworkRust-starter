# Linker

Linker 是 DOM 跟伺服器元件之間的 RPC：瀏覽器送「呼叫哪一支方法、參數是什麼」，伺服器回

- `data`：寫進客戶端狀態存放區，由 `data-state-text` 等屬性自己上畫面
- `pipeline`：動作表裡的具名動作序列

**沒有 eval。** 伺服器送的是資料不是程式，瀏覽器能做的事以 `resources/js/cg/linker/actions.js` 註冊的動作為限。

## 寫一個元件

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

| 項目 | 說明 |
| --- | --- |
| `ALIAS` | `data-linker` 的值，`^[a-z][a-zA-Z0-9]*$` |
| `METHODS` | 瀏覽器可以呼叫的方法（PHP 的 `#[Computable]`）；不在清單的回 policy「不支援的操作。」 |
| `MODE` | `LinkerMode::Stateful`（預設）或 `LinkerMode::Stateless` |
| `ALLOWS_REFERER_URLS` | 允許發出請求的頁面路徑（`/orders/*`）；空的代表不限制 |
| `mount` | stateful 掛載時用頁面參數初始化 |
| `booted` | 每次呼叫前、狀態還原之後執行 |
| `call` | 處理方法。驗證與授權寫在這裡 |

啟動時註冊（本專案在 `src/cg/mod.rs`）：

```rust
cg_component::runtime::linker::register::<Counter>();
```

## 掛載

Linker 端點需要登入，掛載也是。在 handler 裡：

```rust
use cg_component::runtime::{self, Allow, linker};

let mount = linker::mount::<Counter, User>(&user, linker::Args::new()).await?;
let attrs = mount.html()
    + &runtime::render_object("counter", &[Allow::Render, Allow::StateRead, Allow::StateWrite]).render(&[]);

view("page", data! {}).with_html("counter_attrs", laravel::view::Html::raw(attrs))
```

```html
<div{{ counter_attrs }} data-state-init="count=0">
    目前：<output data-state-text="count">0</output>
    <button type="button" data-linker-call="increment">+1</button>
</div>
```

`data` 要寫進客戶端狀態，掛載點必須同時是有 `state:write` 的 render 物件（上面的 `render_object`）。

::: warning 兩個常見錯誤
- 觸發元素要放在掛載點**裡面**：`data-linker-call` 只綁掛載點的子孫元素，掛載點本身不算。
- `data-linker-args="form"` 放在**送出鈕**上，不要放在 `<form>` 本身。收集表單時 runtime 會先派一個 submit 事件讓檢查有機會擋下，綁在 form 的 submit 上會被自己擋掉。
:::

觸發屬性（`data-linker-call`、`-args`、`-value`、`-extra`、`-on`、`-debounce`、`-confirm`…）跟 PHP 版完全相同，說明見 `resources/js/cg/linker.js` 開頭。多組觸發用 `linker::bind(&json!([...]))` 產生 `data-linker-bind`。

## Stateful 與 Stateless

| | Stateful | Stateless |
| --- | --- | --- |
| 狀態 | 存在 cache（`linker:{user}:{uuid}`） | 不存，每次呼叫新建元件 |
| 頁面拿到 | instance uuid + `rev` | 有時效的簽章網址 |
| 端點 | `POST /{前綴}/linker` | `POST /{前綴}/linker/stateless/{alias}/call?…&signature=…` |
| 請求 | `{component, instance, rev, method, args}` | `{method, args}` |
| 回應多帶 | `instance`、`rev` | 續期後的 `url` |
| 掛載參數 | 可以 | 不接受 |

Stateful 每次呼叫會鎖住 instance（等 3 秒，搶不到回「操作忙碌中」），比對 `rev`，成功後 `rev + 1` 存回。instance 閒置 30 分鐘失效、最長活 8 小時。Stateless 網址閒置 30 分鐘失效，成功或驗證失敗時續期，同樣最長 8 小時；換了使用者或被竄改回 403。

## 回應與動作

```rust
LinkerResponse::ok()
    .data("greeting", "你好")
    .then(Action::toast("success", "你好"))
    .then(Action::render_fragment("#clock", "clock", json!({ "label": "現在" })))
    .catch(Action::focus("#name"))
    .always(Action::state_set("ui", "busy", false));

LinkerResponse::validation([("name", "請輸入名字。")]);
LinkerResponse::policy("沒有權限。");
LinkerResponse::not_found();
```

內建動作（參數依 PHP `LinkerAction` 的規格檢查，`?` 是選填）：

| 動作 | 參數 |
| --- | --- |
| `dom.scrollTo` | `target` |
| `dom.class` | `target`、`class`、`on?` |
| `form.focus` | `target` |
| `form.reset` | `target?` |
| `state.set` | `scope`、`key`、`value` |
| `state.clear` | `scope` |
| `render.fragment` | `target`、`name`、`params?`、`fresh?` |
| `render.page` | `name`、`params?`、`url?` |
| `dom.repeat` | `items`、`ref?`、`mode?` |
| `ui.toast` | `level`、`message` |
| `ui.confirm` | `message`、`title?`、`label?`、`target?`、`level?`、`destructive?` |

自訂動作用 `Action::new("app.name", json!({...}))`：名稱要符合 `scope.name`，並在 JavaScript 端註冊。

## 錯誤

| `kind` | HTTP | 什麼時候 |
| --- | --- | --- |
| `validation` | 200 | `LinkerResponse::validation`，或 `call` 回 422 錯誤 |
| `policy` | 200 / 401 / 403 / 404 | 未登入（401）、簽章不符（403）、未註冊的元件（404）、未公開的方法、referer 不符 |
| `service` | 200 | 鎖等不到、`not_found()` |
| `expired` | 409 | instance 不存在、逾期或不屬於這個使用者；網址過期 |
| `conflict` | 409 | `rev` 不符，回應帶伺服器上的 `rev` |
| `fatal` | 200 | `call` 回其他錯誤；debug 模式才附錯誤訊息 |

預設訊息用 PHP `lang/zh_TW/linker.php` 的字串。請求格式不對（例如 `method` 不合法）回 422。
