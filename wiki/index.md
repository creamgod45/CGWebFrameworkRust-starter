---
layout: home

hero:
  name: cg-component
  text: for Laravel Rust
  tagline: PHP cg-component 元件框架的 Rust 版本。伺服器端渲染 HTML，CSS 與 JavaScript runtime 跟 PHP 版原封不動共用。
  actions:
    - theme: brand
      text: 快速上手
      link: /quick-start
    - theme: alt
      text: 使用元件
      link: /components

features:
  - icon: 🧱
    title: 元件
    details: Badge、Button、Icon 由 Rust struct 自己輸出 HTML，結構與 PHP snapshot 逐一比對。
    link: /components
  - icon: 🔁
    title: 片段渲染
    details: renderBlade / renderAuto / renderObject 的伺服器端：一次性 render token、指紋、unchanged。
    link: /render
  - icon: 🔗
    title: Linker
    details: 從 DOM 呼叫 Rust 元件的 RPC，stateful 與 stateless 兩種模式，JSON 格式與 PHP 相同。
    link: /linker
  - icon: 🔄
    title: 跟 PHP 同步
    details: 一支腳本同步 CSS、JS runtime、翻譯與 snapshot，PHP 專案是唯一來源。
    link: /sync
---
