import markup from "../tests/arcade-port/index.html?raw";
import "../tests/arcade-port/base.css";
import "../tests/arcade-port/squad-arcade.css";

const imageUrls = import.meta.glob(
  "../tests/arcade-port/assets/images/{SealCircle.png,icons/*.svg}",
  {
    eager: true,
    query: "?url",
    import: "default",
  },
);
const template = document.createElement("template");
template.innerHTML = markup;
const home = template.content.querySelector("[data-squad-arcade]");
for (const image of home.querySelectorAll("img[src]")) {
  image.src = imageUrls[`../tests/arcade-port/${image.getAttribute("src")}`];
}
document.querySelector("main").append(home);

const [{ mountLauncherArcade }] = await Promise.all([
  import("../tests/arcade-port/squad-arcade.js"),
  import("../tests/arcade-port/ipc.js"),
]);
await mountLauncherArcade();
