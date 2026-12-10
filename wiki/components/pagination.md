# Pagination

分頁連結，頁碼放在查詢字串，沒有 JavaScript 也能用。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 導覽 | `cg_pagination` | `cg_component::Pagination` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#pagination{rust}

## 樣板用法

```jinja
{{ cg_pagination(3, 10, "/orders") }}
```

函式簽名：

```text
cg_pagination(current_page, last_page, base_url, page_param=, on_each_side=, label=, show_summary=, hide_when_single_page=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<nav class="cg-pagination" data-component="pagination" role="navigation" aria-label="分頁導覽">
  <a class="cg-pagination__step" href="/orders?page=2" rel="prev">上一頁</a>
  <span class="cg-pagination__pages">
    <a class="cg-pagination__page" href="/orders?page=1">1</a>
    <a class="cg-pagination__page" href="/orders?page=2">2</a>
    <span class="cg-pagination__page is-current" aria-current="page">3</span>
    <a class="cg-pagination__page" href="/orders?page=4">4</a>
    <a class="cg-pagination__page" href="/orders?page=5">5</a>
    <span class="cg-pagination__ellipsis" aria-hidden="true">…</span>
    <a class="cg-pagination__page" href="/orders?page=10">10</a>
  </span>
  <span class="cg-pagination__summary">21–30 / 100</span>
  <a class="cg-pagination__step" href="/orders?page=4" rel="next">下一頁</a>
</nav>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `summary` | `<span class="cg-pagination__summary">` |
| `pages` | `<span class="cg-pagination__pages">` |
| `page` | `<a class="cg-pagination__page">` |
| `step` | `<a class="cg-pagination__step">` |
| `ellipsis` | `<span class="cg-pagination__ellipsis">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#pagination-slots{rust}

```jinja
{{ cg_pagination(3, 10, "/orders", slots={"summary": "text-sm text-gray-500", "pages": "gap-3"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Pagination::new(current_page: u64, last_page: u64, base_url: impl Into<String>)` |
| `.summary(from: u64, to: u64, total: u64)` |
| `.page_param(param: impl Into<String>)` |
| `.on_each_side(pages: u64)` |
| `.label(label: impl Into<String>)` |
| `.show_summary(show: bool)` |
| `.hide_when_single_page(hide: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
