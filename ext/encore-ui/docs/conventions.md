# Component conventions

Every component follows these. Change this document before changing a convention. Adapted from nsh-longbridge's.

## What goes where

| Crate / directory | Holds |
|---|---|
| `encore-ui/src/components/` | One component per file. UI only: no app state, no I/O, no business rules. |
| `encore-ui/src/foundation/` | What two or more components share (size scale, press feedback, focus ring, motion). Written once, called by components. |
| `encore-native/` | The app's logic: `#[module]`s and `#[class]`es, crates.io dependencies. No components. |
| `src/` (TSX) | Pages and app state; composes `encore-ui`'s components and calls `encore-native`. |

`encore-ui` never depends on `encore-native`: a component gets its data through props.

## What decides what

| Aspect | Decided by |
|---|---|
| The look (colors, radii, type, spacing) | The theme: `nsh_base::theme()`, never a color literal |
| Behavior, keys, focus, accessibility | `nsh/base`: a component wraps its `nsh/base` counterpart where there is one, never rewriting its behavior |
| The form of an interaction | The platform's conventions; what `nsh/base` already does per platform is used as is |

## API

- **One component per file**, `src/components/<name>.rs`, registered in `lib.rs`'s `#[native_module]` and re-exported
  from `lib.rs`. The JS export is the type's name.
- **Props are a struct**, events an enum, choices a `PropEnum`. The TypeScript declarations are generated from them,
  so every field and variant has a doc comment.
- **Controlled**: the app owns the value and the component reports changes. Events are named as NSH names them:
  `onChange({ value })`, `onOpenChange({ open })`, `onPress`.
- **`variant` and `size`**: the usual names (`default`, `secondary`, `outline`, `ghost`, `destructive`; `xs`, `sm`,
  `md`, `lg`), only those a component needs. `size` changes height, type and padding together.
- **Composition over switches**: structure is made of parts (`Card`, `CardHeader`, `CardContent`), not boolean props
  that show or hide pieces.
- **Content is slots and children**, not fixed markup.
- **A new component, or a changed public API, gets its spec first**: `docs/components/<name>.md` before the code.

## What each component delivers

1. `docs/components/<name>.md`: Usage, When not to use, Built on, API (props, events, parts), Variants and sizes,
   States, Accessibility, Examples (TSX and Rust), Decisions, as needed.
2. `src/components/<name>.rs`: the component.
3. Tests in `tests/<name>.rs`: headless tests of behavior (press, disabled, controlled values, keys, accessibility,
   sizes on a desktop and a phone).
4. A row in `docs/components/README.md`.

## Out of scope

- App logic, I/O, data (that is `encore-native`).
- A wrapper that only renames a component; a variant for one screen (use `class` or `style`).
