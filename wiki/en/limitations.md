# Differences from PHP

## Components

- Only Badge, Button (PHP's `Action` subclass) and Icon are ported so far.
- Where PHP throws, the Rust builders panic and the template functions return template errors.

## Render fragments

- The whitelist is the registered names, not controller classes.
- No pagination rebase (keeping the page number on re-render) and no HTML minification.
- Fingerprints use SHA-256 (PHP uses xxh128). The browser only compares strings, so behaviour is the same.
- Endpoint URLs are relative; PHP's meta tag holds absolute URLs. No difference for same-origin use.

## Linker

- No `#[Computable]`, `#[Validate]`, `#[RequiresAuth]`, `#[RequiresVerified]` or `#[Authorize]`: exposed methods are listed in `METHODS`, and validation and authorization are written in `call`.
- `ALLOWS_REFERER_URLS` supports path patterns only, not route names, and there is no `require_referer` setting (requests without a Referer pass).
- Lifetimes (30 idle minutes, 90-second renewal interval, 8 hours at most, 0.8-second minimum between submissions) are constants, not configuration.
- No `dd()` / dump debug panel data.

## Front end

- The PHP project's own business events in `resources/js/Events/*` (login, uploads, …) aren't synced; only the modules the runtime needs are.
- Laravel for Rust is still in beta, so its API may change.
