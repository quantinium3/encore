# encore-ui

encore's component library: its look on `nsh/base`'s behavior, one Rust implementation for its TSX and Rust. Components
only; the app's logic is in `ext/encore-native`.

```tsx
import { Badge } from "encore-ui";

<Badge label="Press me" onPress={() => …} />;
```

- [Components](docs/components/README.md): find one by what it is for; each has a spec
- [Conventions](docs/conventions.md): how a component is built and what it delivers

```sh
cargo test        # the headless component tests in tests/ (nsh test runs them too)
```

Modelled on [nsh-longbridge](https://github.com/longbridge/nsh-longbridge)'s layout and conventions.
