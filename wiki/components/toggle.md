# Toggle

開關切換。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_toggle` | `cg_component::Toggle` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#toggle{rust}

## 樣板用法

```jinja
{{ cg_toggle("notify", label="接收通知", checked=true, color="success") }}
```

函式簽名：

```text
cg_toggle(name, label=, value=, unchecked_value=, checked=, color=, size=, inline=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field cg-toggle-field" data-field="notify" data-toggle>
  <input type="hidden" name="notify" value="0">
  <div class="cg-toggle__row">
    <input class="cg-toggle__input" type="checkbox" id="cg-field-notify" name="notify" value="1" checked="" role="switch" data-component="toggle">
    <label class="cg-toggle__track cg-toggle__track--success cg-toggle__track--md" for="cg-field-notify" aria-hidden="true">
      <span class="cg-toggle__thumb">
      </span>
    </label>
    <label class="cg-field__label" for="cg-field-notify">接收通知</label>
  </div>
</div>
```

## 可用方法

| 方法 |
|---|
| `Toggle::new(name: impl Into<String>, label: Option<Content>)` |
| `.value(value: impl Into<String>)` |
| `.unchecked_value(value: Option<String>)` |
| `.checked(checked: bool)` |
| `.color(color: &str)` |
| `.size(size: &str)` |
| `.inline(inline: bool)` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
