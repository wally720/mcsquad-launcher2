import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { showAccounts } from "./accounts.js";
import "./style.css";

const minimize = document.querySelector("#minimize");
const maximize = document.querySelector("#maximize");
const closeButtons = document.querySelectorAll("[data-close]");
const status = document.querySelector("#startup-status");
const statusHeading = status.querySelector("h1");
const startupError = document.querySelector(".startup-error");

if (isTauri()) {
  startupError.hidden = true;
  status.hidden = false;

  invoke("initialize_launcher")
    .then((result) => {
      if (result.status === "ready") {
        statusHeading.textContent = "Launcher listo";
        void showAccounts(invoke, result.server);
      } else {
        status.hidden = true;
        startupError.hidden = false;
      }
    })
    .catch((error) => {
      statusHeading.textContent =
        typeof error === "string" ? error : "No se pudo iniciar el launcher.";
    });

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
