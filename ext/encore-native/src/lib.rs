//! encore-native: encore's logic in Rust, an nshm listed in the app's
//! `nsh.json` `"dependencies"` by path. No UI: components are in
//! `encore-ui`. TSX imports what [`native`] registers from `encore-native`
//! (`import { Counter, Format } from "encore-native"`).
//!
//! - [`modules`]: `#[module]`s (`Format.times(3)`) and `#[class]`es
//!   (`new Counter()`), one file each.

pub mod modules;

use nsh_core::prelude::*;

pub use crate::modules::{counter::Counter, format::Format};

/// What TSX imports from `encore-native`.
#[native_module("encore-native")]
fn native(registry: &mut Registry) {
    registry.module::<Format>().class::<Counter>();
}
