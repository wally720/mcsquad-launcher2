import { t } from "../../src/i18n.js";

const labels = new Map([
  ["metadata", "account.progressMetadata"],
  ["java", "account.progressJava"],
  ["base", "account.progressBase"],
  ["pack", "account.progressPack"],
  ["arguments", "account.progressArguments"],
  ["session", "account.progressSession"],
  ["starting", "account.progressStarting"],
  ["running", "account.progressRunning"],
]);

export function mountLaunchProgress(root, requestCancel) {
  const button = root.querySelector("[data-sa-play]");
  const workspace = root.querySelectorAll(
    'nav [data-sa-open="settings"], nav [data-sa-open="mods"]',
  );
  const detail = root.querySelector("[data-sa-play-detail]");
  const progress = root.querySelector("[data-sa-progress]");
  const track = root.querySelector("[data-sa-progress-track]");
  const label = root.querySelector("[data-sa-progress-label]");
  const live = root.querySelector("[data-sa-live]");
  const cancel = root.querySelector("[data-sa-cancel-preparation]");
  let cancelling = false;
  let generation = 0;

  function display(text, percent) {
    if (detail.textContent !== text) {
      detail.textContent = text;
      live.textContent = text;
    }
    const measured = Number.isInteger(percent) && percent >= 0 && percent <= 100;
    label.textContent = measured ? `${percent}%` : "";
    progress.style.width = measured ? `${percent}%` : "0%";
    if (measured) track.setAttribute("aria-valuenow", String(percent));
    else track.removeAttribute("aria-valuenow");
  }

  cancel.addEventListener("click", async () => {
    if (cancelling || cancel.hidden) return;
    cancelling = true;
    const token = generation;
    cancel.disabled = true;
    display(t("account.cancellingPreparation"), null);
    try {
      if (!(await requestCancel()) && token === generation) cancel.hidden = true;
    } catch {
      if (token === generation && root.hasAttribute("data-launching") && !cancel.hidden) {
        cancelling = false;
        cancel.disabled = false;
        display(t("account.cancellationFailed"), null);
      }
    }
  });

  return {
    setActive(active) {
      generation++;
      const cancelFocused = document.activeElement === cancel;
      cancel.hidden = true;
      cancel.disabled = false;
      cancelling = false;
      root.toggleAttribute("data-launching", active);
      for (const trigger of workspace) trigger.disabled = active;
      if (active) button.setAttribute("aria-busy", "true");
      else button.removeAttribute("aria-busy");
      display(active ? t("account.preparingGame") : "", null);
      if (!active && cancelFocused)
        queueMicrotask(() => {
          if (!button.disabled) button.focus();
        });
    },
    update({ phase, percent }) {
      const text = labels.get(phase);
      if (!root.hasAttribute("data-launching") || !text) return;
      if (phase === "starting" || phase === "running") {
        cancel.hidden = true;
      } else if (!cancelling) {
        if (cancel.hidden && requestCancel) {
          cancel.hidden = false;
          if ([button, document.body].includes(document.activeElement)) cancel.focus();
        }
      }
      if (!cancelling || cancel.hidden) display(t(text), percent);
    },
  };
}
