# TextArea

A multi-line text input.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_text_area` | `cg_component::TextArea` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#text-area{rust}

## Template usage

```jinja
{{ cg_text_area("note", label="備註", rows=4, max_length=200) }}
```

Signature:

```text
cg_text_area(name, label=, value=, placeholder=, rows=, min_length=, max_length=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field" data-field="note">
  <label class="cg-field__label" for="cg-field-note">備註</label>
  <textarea class="cg-field__control cg-text-area" id="cg-field-note" name="note" rows="4" maxlength="200" data-component="text-area">
  </textarea>
</div>
```

## Methods

| Method |
|---|
| `TextArea::new(name: impl Into<String>, label: Option<Content>)` |
| `.value(value: impl Into<String>)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.rows(rows: u32)` |
| `.min_length(length: u32)` |
| `.max_length(length: u32)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
