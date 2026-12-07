# FileUpload

A file upload field with type, count and size limits.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_file_upload` | `cg_component::FileUpload` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#file-upload{rust}

## Template usage

```jinja
{{ cg_file_upload("avatar", label="頭像", accept="image/*", max_size_kb=2048) }}
```

Signature:

```text
cg_file_upload(name, label=, accept=, multiple=, capture=, max_files=, max_size_kb=, ...)
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-field cg-file-upload" data-field="avatar">
  <label class="cg-field__label" for="cg-field-avatar">頭像</label>
  <input class="cg-field__control cg-file-upload__control" type="file" id="cg-field-avatar" name="avatar" accept="image/*" data-max-size-kb="2048" data-component="file-upload">
</div>
```

## Methods

| Method |
|---|
| `FileUpload::new(name: impl Into<String>, label: Option<Content>)` |
| `.accept(accept: impl Into<String>)` |
| `.multiple(multiple: bool)` |
| `.capture(capture: impl Into<String>)` |
| `.max_files(max: u32)` |
| `.max_size_kb(kb: u64)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
