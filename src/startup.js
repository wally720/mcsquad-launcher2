import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { showAccounts } from "./accounts.js";

export function startLauncher(home) {
  const minimize = document.querySelector("#minimize");
  const maximize = document.querySelector("#maximize");
  const closeButtons = document.querySelectorAll("[data-close]");
  const status = document.querySelector("#startup-status");
  const statusHeading = status.querySelector("h1, [role='heading']");
  const startupError = document.querySelector(".startup-error");
  const errorClose = startupError.querySelector("[data-close]");

  function showError() {
    home?.startupFailed?.();
    status.hidden = true;
    startupError.hidden = false;
    errorClose.focus();
  }

  if (isTauri()) {
    startupError.hidden = true;
    status.hidden = false;

    const invokeAccountAction = async (command, args) => {
      if (command !== "launch_game") return invoke(command, args);
      const progress = new Channel(home?.showLaunchProgress);
      home?.bindLaunchCancellation?.(() =>
        invoke("cancel_game_preparation", { progressId: progress.id }),
      );
      try {
        return await invoke(command, { ...args, progress });
      } finally {
        progress.onmessage = () => {};
        home?.bindLaunchCancellation?.(null);
      }
    };

    invoke("initialize_launcher")
      .then(async (result) => {
        if (result.status === "ready") {
          if (home?.beforeAccounts) await home.beforeAccounts();
          statusHeading.textContent = "Launcher listo";
          void showAccounts(invokeAccountAction, result, home);
        } else showError();
      })
      .catch((error) => {
        const [message, distributionAdvice] = startupError.querySelectorAll("p");
        startupError.querySelector("h1").textContent = "No se pudo iniciar el launcher";
        message.textContent = typeof error === "string" ? error : "Vuelve a abrir el launcher.";
        distributionAdvice.hidden = true;
        showError();
      })
      .finally(() => {
        status.querySelector(".sa-startup")?.setAttribute("aria-busy", "false");
      });

    const appWindow = getCurrentWindow();
    const arcadeFrame = maximize.hasAttribute("data-arcade-maximize");
    let pendingMaximizeState = 0;
    function syncMaximize() {
      if (!arcadeFrame) return;
      const revision = ++pendingMaximizeState;
      void appWindow
        .isMaximized()
        .then((maximized) => {
          if (revision !== pendingMaximizeState) return;
          maximize.toggleAttribute("data-maximized", maximized);
          maximize.setAttribute("aria-label", maximized ? "Restaurar" : "Maximizar");
        })
        .catch(() => {});
    }
    if (arcadeFrame) {
      window.addEventListener("resize", syncMaximize);
      syncMaximize();
    }
    minimize.addEventListener("click", () => appWindow.minimize());
    maximize.addEventListener("click", () => appWindow.toggleMaximize().then(syncMaximize));
    closeButtons.forEach((button) => {
      button.addEventListener("click", () => invoke("close_launcher"));
    });
  } else {
    [minimize, maximize, ...closeButtons].forEach((button) => {
      button.disabled = true;
    });
  }
}
