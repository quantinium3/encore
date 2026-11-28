# Badge

Status: implemented. A pressable pill with a short label.

## Usage

```tsx
import { Badge } from "encore-ui";

<Badge label="Press me" onPress={() => count.set(counter.increment())} />
```

```rust
use encore_ui::badge;

badge().label("Press me").on_press(move || presses.update(|n| *n += 1))
```

## Built on

`nsh/base` has no counterpart; it draws a `view` and a `text`, colored from `theme()` (`primary`,
`primary-foreground`).

## API

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `label` | `label` | `string` | (required) | The text |
| `onPress` | `on_press` | `() => void` | | The badge was pressed |

## States

- Active (pressed): `primary` at 90 %.

## Decisions

- nsh-longbridge's `Badge` is not interactive and takes `variant` and children. This one is pressable and takes a
  `label`; if a non-interactive status mark is needed, it becomes a separate component rather than a prop here.
