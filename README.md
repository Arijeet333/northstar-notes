# Northstar — Rust-first notes workspace

A deployable, browser-only note-taking app. The UI is written in **Rust + Leptos** and compiled to WebAssembly. A small Dioxus prototype shares the same `note-core` model. No Node.js or npm is needed.

## Features

- Create, edit, search, pin, delete (with confirmation) and re-categorise notes
- Personal / Work / Ideas filters
- Debounced autosave to browser LocalStorage, with a live "Saving… / Saved" indicator
- Light / dark theme (remembered between visits)
- Shortcuts: `N` new note, `Ctrl/Cmd + K` focus search

**Storage note:** this is a frontend-only build; notes live in the current browser profile (LocalStorage). Redis must never be reached from the browser — see `docs/REDIS-ROADMAP.md` for the server-side plan.

## Run it

One-time setup:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk
```

Then, from the repository root:

```sh
cd apps/leptos-notes
trunk serve --open          # dev server with live reload at http://127.0.0.1:8080
```

Run the core tests (from the repository root):

```sh
cargo test
```

## Production build

```sh
cd apps/leptos-notes
trunk build --release       # output in apps/leptos-notes/dist/
```

Deploy `dist/` to any static host (Netlify, Cloudflare Pages, Nginx, GitHub Pages with the right base path). Add an SPA fallback to `index.html` if your host needs one. For a root-domain deployment `public_url = "/"` is correct. The first release build downloads `wasm-bindgen` and `wasm-opt` automatically.

Optional Dioxus prototype:

```sh
cargo install dioxus-cli
cd apps/dioxus-prototype && dx serve
```

## Layout

```text
crates/note-core/       Shared note model, id generation, search + sort (unit-tested)
apps/leptos-notes/      Main Leptos/WASM app (index.html, Trunk.toml, public/styles.css, src/main.rs)
apps/dioxus-prototype/  Small alternative Dioxus UI
```

## Performance choices

- Search lowercases the query once and matches notes without allocating (ASCII fast path); it returns indices, never cloned notes.
- The visible list is a single `Memo` shared by the counter, the list and the empty state, sorted in O(n log n) (pinned first, then most recently edited).
- List rows are lightweight structs keyed by their content, so an edit rebuilds exactly one row — no per-row scan of the note list.
- The editor is built when the *selection* changes, not on every keystroke, so typing never recreates the text area.
- Saves are debounced (400 ms) and flushed on tab hide/close; the note list is serialised in place, never cloned.
- Release profile: `opt-level = "z"`, LTO, one codegen unit, `panic = "abort"`, plus `wasm-opt -Oz` via Trunk (≈95 KB gzipped WASM).
- Fonts load from one `<link>` with only the weights used; the page paints its dark background before the WASM arrives.
- Very large libraries (many thousands of notes) would benefit from list virtualisation and IndexedDB.

## License

MIT — see `LICENSE`.
