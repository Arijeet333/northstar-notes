use dioxus::prelude::*;
use note_core::Note;

fn main() {
    dioxus::launch(App);
}

fn App() -> Element {
    let mut notes = use_signal(|| vec![Note::new("Dioxus starter note", "Personal")]);
    let mut draft = use_signal(String::new);
    rsx! {
        main { style: "font-family: system-ui; max-width: 760px; margin: 4rem auto; padding: 1rem; color: #e8ecf8; background: #10172a; border-radius: 20px;",
            h1 { "Northstar · Dioxus prototype" }
            p { "A second Rust UI implementation sharing the note-core model." }
            form {
                onsubmit: move |evt| {
                    evt.prevent_default();
                    let text = draft.read().trim().to_string();
                    if !text.is_empty() {
                        notes.write().push(Note::new(text, "Personal"));
                        draft.set(String::new());
                    }
                },
                input {
                    value: "{draft}",
                    placeholder: "Write a note title…",
                    oninput: move |evt| draft.set(evt.value()),
                    style: "padding: .8rem; width: 70%; border-radius: 8px;",
                }
                button { "Add note" }
            }
            // Borrow the list instead of cloning it on every render; key by id.
            ul {
                for note in notes.read().iter() {
                    li { key: "{note.id}", "{note.title}" }
                }
            }
        }
    }
}
