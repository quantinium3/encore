//! What the component tests share: a headless engine on a desktop or a
//! phone, and reading where a view is.

#![allow(dead_code, unreachable_pub)]

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

/// `C` on an 800 × 600 window of a Mac (`desktop`) or an iPhone.
pub fn start<C: Component<Props = ()>>(desktop: bool) -> Headless {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = if desktop { Os::MacOs } else { Os::Ios };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

/// The width and height of `selector`.
pub fn size(app: &Headless, selector: &str) -> (f32, f32) {
    let b = app
        .screen()
        .layout(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("no {selector}"))
        .bounds;
    (b.size.width.0, b.size.height.0)
}
