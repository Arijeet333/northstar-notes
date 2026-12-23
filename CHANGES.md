# What was fixed / improved

## Bugs fixed
1. **The project did not build.** `uuid` v4 fails on `wasm32-unknown-unknown` (no randomness source). Replaced with a tiny built-in id generator (also drops `uuid`/`getrandom` from the binary). Existing saved UUID ids keep working.
2. **Typing re-created the editor on every keystroke** (the editor closure depended on the whole note list), which resets focus/cursor. The editor now rebuilds only when the selection changes.
3. **`Trunk.toml` used an invalid `[[copy]]` block**, so `/note-utils.js` 404'd and `styles.css` was also copied twice. Removed; assets are declared correctly in `index.html`.
4. **Fake light theme** (`brightness(1.3)` on a dark page) and the toggle used `js_sys::eval`. Now a real light theme, toggled via the DOM API and remembered in LocalStorage.
5. **List was labelled "RECENTLY EDITED" but only sorted by pin.** Now pinned first, then most recently edited.
6. **Silent data loss risk:** corrupt LocalStorage was overwritten with seed notes. It is now copied to `northstar.notes.v1.corrupt-backup` first. Failed saves (quota) are shown in the UI.
7. **"All changes saved" was a static string.** It now reflects real save state.
8. **Advertised but missing features:** the `⌘N`/`N` and `⌘K` shortcuts, and changing a note's category (the dropdown arrow was decorative). Both implemented. (`Ctrl/Cmd+N` is reserved by browsers, so the hint now says `N`.)
9. Delete had no confirmation; the mobile menu didn't close after picking a category; a new note could be hidden by an active search. All fixed.
10. Duplicate Google-Fonts `@import`s (render-blocking, with conflicting weight lists) replaced by one `<link>` loading only used weights.

## Performance
- Whole note list was cloned on every keystroke (several times: save, current note, every row). Now zero clones; saves are debounced.
- Visible list was computed 3× per render with an O(n²) sort; now one `Memo`, O(n log n).
- Search no longer allocates lowercase copies of every title/body per keystroke.
- Release profile tuned for size; unused deps removed (`serde_json`, `serde` in the app, `uuid`, extra `web-sys`/`wasm-bindgen` features).
- ~227 KB WASM (≈95 KB gzipped) from the real `trunk build --release`.

## Removed (unused / dead weight)
- `frontend/` (Tailwind + TypeScript pipeline): no Tailwind utility class was used anywhere, and the TS helpers were never called from Rust. `public/custom.css` and `public/note-utils.js` removed; `public/styles.css` is now the single stylesheet. Node/npm are no longer needed.

## Added
- Unit tests in `note-core` (`cargo test`), a lockfile (`Cargo.lock`) for reproducible builds, `default-members` so `cargo build/test` skips the optional Dioxus prototype.
