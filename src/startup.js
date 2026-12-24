import { Channel, invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { showAccounts } from "./accounts.js";
import { localizeError, t } from "./i18n.js";

export function startLauncher(home) {
  const minimize = document.querySelector("#minimize");
  const maximize = document.querySelector("#maximize");
  const closeButtons = document.querySelectorAll("[data-close]");
  const status = document.querySelector("#startup-status");
  const statusHeading = status.querySelector("h1, [role='heading']");
  const startupError = document.querySelector("#error-heading").parentElement;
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

    async function initialize() {
      const state = await invoke("check_arcade_settings");
      if (state === "restored" || state === "damaged") {
        const damaged = state === "damaged";
        const panel = document.querySelector("#settings-recovery");
        const action = panel.querySelector("#recovery-action");
        panel.querySelector("h1").textContent = t(`recovery.${state}`);
        panel.querySelector("p").textContent = t(`recovery.${state}Detail`);
        action.textContent = t(damaged ? "recovery.reset" : "recovery.continue");
        status.hidden = true;
        panel.hidden = false;
        (damaged ? panel.querySelector("[data-close]") : action).focus();
        await new Promise((resolve) => action.addEventListener("click", resolve, { once: true }));
        panel.hidden = true;
        status.hidden = false;
        if (damaged) await invoke("reset_arcade_settings");
      }
      await home?.prepare?.();
      return invoke("initialize_launcher");
    }

    initialize()
      .then(async (result) => {
        if (result.status === "ready") {
          if (home?.beforeAccounts) await home.beforeAccounts();
          statusHeading.textContent = t("shell.ready");
          void showAccounts(invokeAccountAction, result, home);
        } else showError();
      })
      .catch((error) => {
        const [message, distributionAdvice] = startupError.querySelectorAll("p");
        startupError.querySelector("h1").textContent = t("shell.failed");
        message.textContent = typeof error === "string" ? localizeError(error) : t("shell.retry");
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
          maximize.setAttribute("aria-label", t(maximized ? "window.restore" : "window.maximize"));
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
