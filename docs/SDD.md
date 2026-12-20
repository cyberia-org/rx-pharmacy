# Software Design Document (SDD) — `rx-pharmacy`

## 1. Architecture
- **`crates/rx-core`**: Zero-dependency Rust library holding verified Google Maps metadata (`RX PHARMACY`, `68 IQ City Road, Bizra Sovapur Road, Durgapur, West Bengal 713206`) and sample pharmacy catalog filtering/checklist logic.
- **`crates/rx-wasm`**: Thin `wasm-bindgen` FFI layer compiled to `wasm32-unknown-unknown` (`cdylib`) and loaded by `web/app.js`.
- **`web/`**: Static zero-CDN frontend (`index.html`, `styles.css`, `app.js`, `cocomo.html`) deployed to `gh-pages`.
