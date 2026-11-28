import { View } from "nsh";
import { PressCounter } from "./components/PressCounter";

export function App() {
  return (
    <View
      style={{
        flex: 1,
        paddingTop: "env(safe-area-inset-top)",
        paddingRight: "env(safe-area-inset-right)",
        paddingBottom: "env(safe-area-inset-bottom)",
        paddingLeft: "env(safe-area-inset-left)",
        alignItems: "center",
        justifyContent: "center",
        gap: 16,
      }}
    >
      <PressCounter />
    </View>
  );
}
