//! The app's Rust, an nshm of its own (`nsh.json` `"dependencies"`): what
//! `src/**/*.tsx` imports from `encore-native`. Their TypeScript declarations
//! are generated from these types into `.nsh/types/encore-native.d.ts`.

mod badge;
mod counter;
mod format;

pub use badge::{Badge, BadgeEvent, BadgeProps};
pub use counter::Counter;
pub use format::Format;

use nsh_core::prelude::*;

/// What the nshm exports to TSX, imported from `encore-native`.
#[native_module("encore-native")]
fn native(registry: &mut Registry) {
    registry
        .register::<Badge>()
        .module::<Format>()
        .class::<Counter>();
}
