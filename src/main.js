import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./style.css";

const minimize = document.querySelector("#minimize");
const maximize = document.querySelector("#maximize");
const closeButtons = document.querySelectorAll("[data-close]");

if (isTauri()) {
  const window = getCurrentWindow();
  minimize.addEventListener("click", () => window.minimize());
  maximize.addEventListener("click", () => window.toggleMaximize());
  closeButtons.forEach((button) => {
    button.addEventListener("click", () => invoke("close_launcher"));
  });
} else {
  [minimize, maximize, ...closeButtons].forEach((button) => {
    button.disabled = true;
  });
}
