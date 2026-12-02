# Syncing with PHP

The PHP project is the source of truth for HTML, CSS, JavaScript and translations. After it changes:

```bash
python3 scripts/sync-php-assets.py /path/to/CGWebFramework
```

The path defaults to `$CG_PHP_PATH`, then `../CGWebFramework`. The script produces four things:

| Output | Source and method |
| --- | --- |
| `resources/css/cg-component.css` | Cut from PHP `resources/css/app.css` the way `ComponentPackageBuilder` cuts it: the primary palette fallback, the shared sections, then everything after the component marker. Component rules are copied verbatim |
| `resources/js/cg/` | Traces imports (static and literal dynamic) from `components.js` and `runtime.js` and copies the whole tree; `linker/actions.js` is cut at `// make:linker-action`, keeping only the built-in actions. An undeclared npm package fails the sync |
| `resources/js/cg-lang.json` | The translations the runtime reads: all of `lang/<locale>/linker.php`, and `notify` and `validation` from `view.php`. Needs the `php` command |
| `crates/cg-component/tests/fixtures/php/` | The PHP visual snapshots (`tests/Snapshots/ComponentShowcase`) |

It also checks the CSS sha256 against the snapshot manifest. After syncing:

```bash
cargo test --workspace
```

The `php_parity` tests show whether the Rust components still match the snapshots, and `tests/runtime.rs` checks the server-side protocol.

::: tip npm packages
The runtime's chart modules import `chart.js`, `@amcharts/amcharts5` and friends, so `package.json` carries the PHP version's npm peers. They load only when a chart is used.
:::
