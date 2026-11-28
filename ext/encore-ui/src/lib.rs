//! encore-ui: encore's component library, an nshm listed in the app's
//! `nsh.json` `"dependencies"` by path. Components only: the app's logic is
//! in `encore-native`. TSX imports what [`native`] registers from
//! `encore-ui` (`import { Badge } from "encore-ui"`).
//!
//! - [`foundation`]: what every component shares (sizes, press feedback,
//!   motion, …). Components use these instead of writing their own.
//! - [`components`]: one file per component, using only `foundation` and
//!   the theme.
//!
//! Contracts: `docs/conventions.md`, `docs/components/<component>.md`.

pub mod components;
pub mod foundation;

use nsh_core::prelude::*;

pub use crate::components::badge::{Badge, BadgeElement, BadgeEvent, BadgeProps, badge};

/// The library's UI set: what TSX imports from `encore-ui`.
#[native_module("encore-ui")]
fn native(registry: &mut Registry) {
    registry.register::<Badge>();
}
