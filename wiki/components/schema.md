# Schema

把元件分組：`entries`、`actions` 或 `form`（含 CSRF 與方法偽裝）。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 頁面結構 | `cg_schema` | `cg_component::Schema` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#schema{rust}

## 樣板用法

```jinja
{{ cg_schema(kind="form", method="PUT", action="/users/1", csrf="token", items=[cg_button("儲存", type="submit")]) }}
```

函式簽名：

```text
cg_schema(kind="entries", items=[], method=, action=, csrf=, multipart=, novalidate=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<form class="cg-schema cg-schema--form" method="POST" action="/users/1">
  <input type="hidden" name="_token" value="token" autocomplete="off">
  <input type="hidden" name="_method" value="PUT">
  <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="submit">
    <span class="cg-action__label">儲存</span>
  </button>
</form>
```

## 可用方法

| 方法 |
|---|
| `Schema::entries()` |
| `Schema::actions()` |
| `Schema::form()` |
| `.push(component: &impl Component)` |
| `.push_html(html: Html)` |
| `.method(method: &str)` |
| `.action(action: &str)` |
| `.csrf(token: Option<&str>)` |
| `.multipart(multipart: bool)` |
| `.novalidate(novalidate: bool)` |

### Page

| 方法 |
|---|
| `Page::new(title: impl Into<String>)` |
| `.schema(schema: Schema)` |
| `.schema_html(html: Html)` |
| `.slug(slug: impl Into<String>)` |
| `.url(url: impl Into<String>)` |
| `.title()` |
| `.get_slug()` |

### Cluster

| 方法 |
|---|
| `Cluster::new(label: impl Into<String>)` |
| `.page(page: Page)` |
| `.pages(pages: impl IntoIterator<Item = Page>)` |
| `.slug(slug: impl Into<String>)` |
| `.active_page(slug: impl Into<String>)` |
| `.render_active_page(render: bool)` |
| `.find_page(slug: &str)` |
| `.get_slug()` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
