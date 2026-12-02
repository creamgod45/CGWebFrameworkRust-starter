---
layout: home

hero:
  name: cg-component
  text: for Laravel Rust
  tagline: The PHP cg-component framework, ported to Rust. Server-rendered HTML that shares the PHP version's CSS and JavaScript runtime unchanged.
  actions:
    - theme: brand
      text: Quick Start
      link: /en/quick-start
    - theme: alt
      text: Using Components
      link: /en/components

features:
  - icon: 🧱
    title: Components
    details: Badge, Button and Icon are Rust structs that render their own HTML, checked element by element against the PHP snapshots.
    link: /en/components
  - icon: 🔁
    title: Render fragments
    details: The server side of renderBlade / renderAuto / renderObject, with one-time render tokens, fingerprints and unchanged replies.
    link: /en/render
  - icon: 🔗
    title: Linker
    details: RPC from the DOM to Rust components, in stateful and stateless modes, with the same JSON as PHP.
    link: /en/linker
  - icon: 🔄
    title: Syncing with PHP
    details: One script syncs the CSS, JS runtime, translations and snapshots. The PHP project is the source of truth.
    link: /en/sync
---
