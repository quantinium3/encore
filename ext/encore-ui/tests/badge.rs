//! `Badge` in a headless engine: its label, its presses, and its size.

mod common;

use common::{size, start};
use encore_ui::badge;
use nsh_core::prelude::*;

/// A badge counting its presses.
#[component]
fn Badges() -> impl IntoElement {
    let presses = signal(0u32);
    view()
        .items_start()
        .child(
            badge()
                .test_id("badge")
                .label("Press me")
                .on_press(move || presses.update(|n| *n += 1)),
        )
        .child(text(move || format!("presses:{}", presses.get())))
}

#[test]
fn it_shows_its_label() {
    let app = start::<Badges>(true);
    assert!(app.screen().shows("Press me"));
}

#[test]
fn a_press_reaches_on_press() {
    let mut app = start::<Badges>(true);
    app.press("text:Press me").unwrap();
    app.wait_for("text:presses:1").unwrap();
}

#[test]
fn it_is_as_wide_as_its_label() {
    for desktop in [true, false] {
        let app = start::<Badges>(desktop);
        let (w, h) = size(&app, "id:badge");
        assert!(w > 0.0 && w < 200.0, "desktop {desktop}: {w}");
        assert!(h > 0.0, "desktop {desktop}: {h}");
    }
}
