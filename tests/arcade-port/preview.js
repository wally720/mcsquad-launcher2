import fixture from "../arcade-visual-fixture.txt?raw";
import { mountArcadePreview, mountLauncherArcade } from "./squad-arcade.js";

if (import.meta.env.MODE === "arcade-ipc" || import.meta.env.MODE === "arcade-p4") {
  await mountLauncherArcade();
} else {
  const scenario = new URLSearchParams(location.search).get("state");
  const signedOut = scenario === "signed-out";
  const [name, description] = fixture.split(/\r?\n/);
  const server =
    scenario === "unavailable"
      ? null
      : {
          id: "AxiosMC-1.21.1",
          name,
          description,
          minecraftVersion: "1.21.1",
          version: "5.1",
        };
  mountArcadePreview(server, signedOut, "ArcadeQA");
}
