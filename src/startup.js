import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { showAccounts } from "./accounts.js";

export function startLauncher(home) {
  const minimize = document.querySelector("#minimize");
  const maximize = document.querySelector("#maximize");
  const closeButtons = document.querySelectorAll("[data-close]");
  const status = document.querySelector("#startup-status");
  const statusHeading = status.querySelector("h1, [role='heading']");
  const startupError = document.querySelector(".startup-error");

  if (isTauri()) {
    startupError.hidden = true;
    status.hidden = false;

    invoke("initialize_launcher")
      .then(async (result) => {
        if (result.status === "ready") {
          if (home?.beforeAccounts) await home.beforeAccounts();
          statusHeading.textContent = "Launcher listo";
          void showAccounts(invoke, result, home);
        } else {
          home?.startupFailed?.();
          status.hidden = true;
          startupError.hidden = false;
        }
      })
      .catch((error) => {
        home?.startupFailed?.();
        statusHeading.textContent =
          typeof error === "string" ? error : "No se pudo iniciar el launcher.";
      })
      .finally(() => {
        status.querySelector(".sa-startup")?.setAttribute("aria-busy", "false");
      });

    minimize.addEventListener("click", () => getCurrentWindow().minimize());
    maximize.addEventListener("click", () => getCurrentWindow().toggleMaximize());
    closeButtons.forEach((button) => {
      button.addEventListener("click", () => invoke("close_launcher"));
    });
  } else {
    [minimize, maximize, ...closeButtons].forEach((button) => {
      button.disabled = true;
    });
  }
}
