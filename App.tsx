// The entry: mounts the app's window. Its modules live in `src/`.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { App } from "./src/App";

mount(() => <Window id="main">{App}</Window>);
