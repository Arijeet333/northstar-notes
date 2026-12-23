use gloo_storage::{errors::StorageError, LocalStorage, Storage};
use leptos::leptos_dom::helpers::{set_timeout_with_handle, TimeoutHandle};
use leptos::{ev, html, prelude::*};
use note_core::{now_ms, visible_indices, Note};
use std::time::Duration;
use wasm_bindgen::JsCast;

const STORE_KEY: &str = "northstar.notes.v1";
const BACKUP_KEY: &str = "northstar.notes.v1.corrupt-backup";
const THEME_KEY: &str = "northstar.theme";
const SAVE_DELAY: Duration = Duration::from_millis(400);
const CATEGORIES: [&str; 3] = ["Personal", "Work", "Ideas"];

// ---------------------------------------------------------------- storage

fn seed_notes() -> Vec<Note> {
    let mut a = Note::new("Welcome to Northstar", "Personal");
    a.body = "Your ideas deserve a calm place to land.\n\nCreate a note, pin what matters, and use search to find it later.".into();
    let mut b = Note::new("Project launch checklist", "Work");
    b.body = "• Define the smallest useful release\n• Ship the core workflow\n• Gather feedback\n• Iterate".into();
    vec![a, b]
}

fn load_notes() -> Vec<Note> {
    match LocalStorage::get::<Vec<Note>>(STORE_KEY) {
        Ok(notes) => notes,
        Err(StorageError::KeyNotFound(_)) => seed_notes(),
        Err(_) => {
            // Stored data exists but can't be parsed. Never silently overwrite
            // it: keep a copy under another key before starting fresh.
            if let Ok(Some(raw)) = LocalStorage::raw().get_item(STORE_KEY) {
                let _ = LocalStorage::raw().set_item(BACKUP_KEY, &raw);
            }
            seed_notes()
        }
    }
}

fn persist(notes: &[Note]) -> bool {
    LocalStorage::set(STORE_KEY, notes).is_ok()
}

// ------------------------------------------------------------------ theme

fn apply_theme(light: bool) {
    if let Some(root) = document().document_element() {
        let _ = root.class_list().toggle_with_force("light-theme", light);
    }
}

// ---------------------------------------------------------------- helpers

#[derive(Clone, Copy, PartialEq)]
enum SaveState {
    Saved,
    Pending,
    Failed,
}

/// Lightweight copy of just what the list needs (no full note bodies).
#[derive(Clone, PartialEq, Eq, Hash)]
struct Row {
    id: String,
    title: String,
    preview: String,
    category: String,
    updated_at: i64,
    pinned: bool,
}

fn format_date(ms: i64) -> String {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ms as f64));
    date.to_locale_date_string("en-US", &wasm_bindgen::JsValue::undefined())
        .as_string()
        .unwrap_or_else(|| "Today".into())
}

fn make_row(n: &Note) -> Row {
    let preview: String = n
        .body
        .lines()
        .find(|l| !l.trim().is_empty())
        .map(|l| l.chars().take(120).collect())
        .unwrap_or_else(|| "No additional text".into());
    Row {
        id: n.id.clone(),
        title: if n.title.trim().is_empty() { "Untitled note".into() } else { n.title.clone() },
        preview,
        category: n.category.clone(),
        updated_at: n.updated_at,
        pinned: n.pinned,
    }
}

/// Apply `f` to the note with `id` and stamp it as edited now.
fn edit(notes: RwSignal<Vec<Note>>, id: &str, f: impl FnOnce(&mut Note)) {
    notes.update(|all| {
        if let Some(n) = all.iter_mut().find(|n| n.id == id) {
            f(n);
            n.updated_at = now_ms();
        }
    });
}

fn is_typing(e: &web_sys::KeyboardEvent) -> bool {
    e.target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
        .map(|el| matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT") || el.is_content_editable())
        .unwrap_or(false)
}

// -------------------------------------------------------------------- app

#[component]
fn App() -> impl IntoView {
    let notes = RwSignal::new(load_notes());
    let selected = RwSignal::new(None::<String>);
    let query = RwSignal::new(String::new());
    let category = RwSignal::new("All notes".to_string());
    let mobile_menu = RwSignal::new(false);
    let light = RwSignal::new(LocalStorage::get::<bool>(THEME_KEY).unwrap_or(false));
    let save_state = RwSignal::new(SaveState::Saved);
    let search_ref = NodeRef::<html::Input>::new();

    // ---- debounced persistence: serialise once per pause in typing, not once
    // per keystroke, and never clone the note list to do it.
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    let flush = move || {
        let ok = notes.with_untracked(|n| persist(n));
        save_state.set(if ok { SaveState::Saved } else { SaveState::Failed });
    };
    let schedule_save = move || {
        save_state.set(SaveState::Pending);
        if let Some(h) = timer.get_value() {
            h.clear();
        }
        timer.set_value(set_timeout_with_handle(flush, SAVE_DELAY).ok());
    };
    // Don't lose the last <400 ms of typing if the tab is closed or hidden.
    window_event_listener(ev::beforeunload, move |_| {
        if save_state.get_untracked() == SaveState::Pending {
            flush();
        }
    });
    window_event_listener(ev::visibilitychange, move |_| {
        if save_state.get_untracked() == SaveState::Pending {
            flush();
        }
    });

    // ---- list rows: computed once per change (a Memo), shared by the count,
    // the list and the empty state. Previously this ran three times per render.
    let rows = Memo::new(move |_| {
        notes.with(|all| {
            query.with(|q| {
                category.with(|c| {
                    visible_indices(all, q, c).into_iter().map(|i| make_row(&all[i])).collect::<Vec<_>>()
                })
            })
        })
    });
    let note_count = Memo::new(move |_| notes.with(|n| n.len()));

    // ---- actions
    let create_note = Callback::new(move |_: ()| {
        let cat = category.get_untracked();
        let cat = if cat == "All notes" { "Personal".to_string() } else { cat };
        let note = Note::new("Untitled note", cat);
        let id = note.id.clone();
        notes.update(|all| all.insert(0, note));
        query.set(String::new()); // make sure the new note is visible
        selected.set(Some(id));
        mobile_menu.set(false);
        schedule_save();
    });

    let toggle_theme = move |_| {
        let next = !light.get_untracked();
        light.set(next);
        apply_theme(next);
        let _ = LocalStorage::set(THEME_KEY, next);
    };

    // Keyboard shortcuts: "N" new note, Ctrl/Cmd+K focus search.
    // (Ctrl/Cmd+N is reserved by browsers and can't be intercepted.)
    window_event_listener(ev::keydown, move |e: web_sys::KeyboardEvent| {
        let key = e.key();
        if (e.meta_key() || e.ctrl_key()) && key.eq_ignore_ascii_case("k") {
            e.prevent_default();
            if let Some(input) = search_ref.get_untracked() {
                let _ = input.focus();
            }
        } else if key == "n" && !e.meta_key() && !e.ctrl_key() && !e.alt_key() && !is_typing(&e) {
            e.prevent_default();
            create_note.run(());
        }
    });

    let nav = move |label: &'static str, icon: &'static str| {
        view! {
            <button class="nav-item" class:active=move || category.get() == label
                on:click=move |_| { category.set(label.into()); mobile_menu.set(false); }>
                <span>{icon}</span>{format!(" {label}")}
            </button>
        }
    };

    let status_text = move || match save_state.get() {
        SaveState::Saved => " All changes saved",
        SaveState::Pending => " Saving…",
        SaveState::Failed => " Couldn’t save — storage full?",
    };

    view! {
        <div class="app-shell">
            <aside class="sidebar" class:mobile-open=move || mobile_menu.get()>
                <div class="brand"><div class="brand-mark">"N"</div><div><strong>"northstar"</strong><span>"YOUR THINKING SPACE"</span></div></div>
                <button class="new-note" on:click=move |_| create_note.run(())><span>"＋"</span>" New note"<kbd>"N"</kbd></button>
                <div class="side-label">"WORKSPACE"</div>
                <button class="nav-item" class:active=move || category.get() == "All notes"
                    on:click=move |_| { category.set("All notes".into()); mobile_menu.set(false); }>
                    <span>"▤"</span>" All notes"<small>{move || note_count.get()}</small>
                </button>
                {nav("Personal", "◷")}
                {nav("Work", "▧")}
                {nav("Ideas", "✳")}
                <div class="sidebar-bottom"><div class="sync-dot"></div><span>"Saved locally on this device"</span><div class="avatar">"A"</div></div>
            </aside>
            <main class="main-area">
                <header class="topbar">
                    <button class="mobile-menu" on:click=move |_| mobile_menu.update(|m| *m = !*m)>"☰"</button>
                    <div class="breadcrumb">"Workspace"<span>"/"</span><strong>"Notes"</strong></div>
                    <div class="top-actions">
                        <span class="local-status"><i></i>{status_text}</span>
                        <button class="icon-button" title="Toggle theme" on:click=toggle_theme>"◐"</button>
                    </div>
                </header>
                <section class="content-grid">
                    <div class="notes-panel">
                        <div class="panel-heading"><div><div class="eyebrow">"YOUR LIBRARY"</div><h1>"Notes"</h1><p>"A little space for big thoughts."</p></div><button class="create-mobile" on:click=move |_| create_note.run(())>"＋"</button></div>
                        <div class="search-wrap"><span>"⌕"</span>
                            <input node_ref=search_ref placeholder="Search your notes..." prop:value=move || query.get() on:input=move |ev| query.set(event_target_value(&ev))/>
                            <kbd>"⌘ K"</kbd></div>
                        <div class="list-meta"><span>{move || format!("{} NOTES", rows.with(|r| r.len()))}</span><span>"PINNED, THEN RECENT"</span></div>
                        <div class="note-list">
                            // Keyed by the whole row: an edited note gets a new key and
                            // only that one row is rebuilt. No per-row searching of the
                            // note list (that was O(n²) per keystroke before).
                            <For each=move || rows.get() key=|r| r.clone() let:row>
                                {
                                    let Row { id, title, preview, category: cat, updated_at, pinned } = row;
                                    let click_id = id.clone();
                                    view! {
                                        <button class="note-row" class:chosen=move || selected.with(|s| s.as_deref() == Some(id.as_str()))
                                            on:click=move |_| { selected.set(Some(click_id.clone())); mobile_menu.set(false); }>
                                            <div class="note-row-top"><strong>{title}</strong>{pinned.then(|| view!{ <span class="pin">"◆"</span> })}</div>
                                            <p>{preview}</p>
                                            <div class="note-row-bottom"><span class="category-pill">{cat}</span><time>{format_date(updated_at)}</time></div>
                                        </button>
                                    }
                                }
                            </For>
                            <Show when=move || rows.with(|r| r.is_empty())>
                                <div class="empty-list"><span>"⌕"</span><strong>"No notes found"</strong><p>"Try another search or create a new note."</p></div>
                            </Show>
                        </div>
                    </div>
                    <section class="editor-panel">
                        // This closure re-runs only when the *selection* changes. The
                        // note itself is read untracked, so typing never rebuilds the
                        // editor (before, every keystroke recreated the textarea).
                        {move || {
                            let note = selected.get().and_then(|id| notes.with_untracked(|all| all.iter().find(|n| n.id == id).cloned()));
                            match note {
                                Some(note) => editor(notes, selected, note, schedule_save, save_state).into_any(),
                                None => view! { <div class="welcome-state"><div class="welcome-icon">"✳"</div><div class="eyebrow">"A CLEARER MIND STARTS HERE"</div><h2>"Make room for"<br/><em>"your next idea."</em></h2><p>"Choose a note from your library, or start with a fresh page."</p><button class="new-note primary" on:click=move |_| create_note.run(())>"＋  Create a note"</button><div class="shortcut-hint">"TIP: PRESS"<kbd>"N"</kbd>" TO CREATE A NOTE"</div></div> }.into_any(),
                            }
                        }}
                    </section>
                </section>
            </main>
        </div>
    }
}

fn editor(
    notes: RwSignal<Vec<Note>>,
    selected: RwSignal<Option<String>>,
    note: Note,
    schedule_save: impl Fn() + Copy + 'static,
    save_state: RwSignal<SaveState>,
) -> impl IntoView {
    let id = note.id.clone();
    // Editor-local signals: cheap to update, no searching the notes list.
    let pinned = RwSignal::new(note.pinned);
    let cat = RwSignal::new(note.category.clone());
    let chars = RwSignal::new(note.body.chars().count());
    let edited = RwSignal::new(format_date(note.updated_at));
    let today = format_date(now_ms());

    let touch = {
        let today = today.clone();
        move || {
            if edited.with_untracked(|e| *e != today) {
                edited.set(today.clone());
            }
            schedule_save();
        }
    };

    let on_title = {
        let (id, touch) = (id.clone(), touch.clone());
        move |ev| {
            let v = event_target_value(&ev);
            edit(notes, &id, |n| n.title = v);
            touch();
        }
    };
    let on_body = {
        let (id, touch) = (id.clone(), touch.clone());
        move |ev| {
            let v = event_target_value(&ev);
            chars.set(v.chars().count());
            edit(notes, &id, |n| n.body = v);
            touch();
        }
    };
    let on_category = {
        let (id, touch) = (id.clone(), touch.clone());
        move |ev| {
            let v = event_target_value(&ev);
            cat.set(v.clone());
            edit(notes, &id, |n| n.category = v);
            touch();
        }
    };
    let on_pin = {
        let (id, touch) = (id.clone(), touch.clone());
        move |_| {
            let p = !pinned.get_untracked();
            pinned.set(p);
            edit(notes, &id, |n| n.pinned = p);
            touch();
        }
    };
    let on_delete = {
        let id = id.clone();
        move |_| {
            let ok = window().confirm_with_message("Delete this note? This can’t be undone.").unwrap_or(false);
            if ok {
                notes.update(|all| all.retain(|n| n.id != id));
                selected.set(None);
                schedule_save();
            }
        }
    };

    view! {
        <div class="editor">
            <div class="editor-toolbar">
                <div class="editor-category">
                    <span class="category-dot"></span>
                    <select title="Category" on:change=on_category>
                        {CATEGORIES.into_iter().map(|c| view! { <option value=c prop:selected=move || cat.get() == c>{c}</option> }).collect_view()}
                    </select>
                </div>
                <div class="editor-tools">
                    <button class:tool-active=move || pinned.get() title="Pin note" on:click=on_pin>{move || if pinned.get() { "◆" } else { "◇" }}</button>
                    <button title="Delete note" on:click=on_delete>"⌫"</button>
                    <span class="toolbar-divider"></span>
                    <span class="saved-label"><i></i>{move || match save_state.get() { SaveState::Saved => "Saved", SaveState::Pending => "Saving…", SaveState::Failed => "Not saved" }}</span>
                </div>
            </div>
            <input class="note-title" placeholder="Untitled note" prop:value=note.title on:input=on_title/>
            <div class="editor-meta">"Edited "{move || edited.get()}<span>"·"</span>" Just you"</div>
            <textarea class="note-body" placeholder="Start writing something wonderful..." prop:value=note.body on:input=on_body></textarea>
            <div class="editor-footer"><span>"MARKDOWN SUPPORTED"</span><span>{move || format!("{} characters", chars.get())}</span></div>
        </div>
    }
}

fn main() {
    apply_theme(LocalStorage::get::<bool>(THEME_KEY).unwrap_or(false));
    mount_to_body(App);
}
