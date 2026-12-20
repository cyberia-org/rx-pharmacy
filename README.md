# RX Pharmacy — Rust + WASM Landing Page

Landing page and interactive pharmacy checklist for **RX PHARMACY** (`68 IQ City Road, Bizra Sovapur Road, Durgapur, West Bengal 713206`), built with **Rust + WebAssembly (`wasm-bindgen` / `wasm-pack`)** and published via GitHub Pages.

- **Live Site:** https://cyberia-org.github.io/rx-pharmacy/
- **COCOMO II.2000 Web Report:** https://cyberia-org.github.io/rx-pharmacy/cocomo.html
- **Google Maps:** https://maps.app.goo.gl/KeLMDsm7sgV675FG7?g_st=ac

## Workspace Structure

- `crates/rx-core` — Pure-Rust listing metadata, category filtering, checklist counter, JSON serializer, and unit tests.
- `crates/rx-wasm` — `wasm-bindgen` WebAssembly bindings exported to the browser.
- `web/` — Zero-CDN HTML5/CSS3/ESM frontend (`index.html`, `styles.css`, `app.js`, `cocomo.html`).
- `docs/` — Engineering documentation (`SDD.md`, `SDLC.md`, `AGILE-SPRINTS.md`, `COCOMO-2000-REPORT.md`).

## Build & Test

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
wasm-pack build crates/rx-wasm --release --target web --out-dir ../../web/pkg
```
