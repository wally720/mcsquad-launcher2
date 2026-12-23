const labels = new Map([
  ["metadata", "Consultando la versión de Minecraft"],
  ["java", "Comprobando Java"],
  ["base", "Verificando archivos de Minecraft"],
  ["pack", "Verificando archivos del servidor"],
  ["arguments", "Preparando la ejecución"],
  ["session", "Renovando la sesión de Minecraft"],
  ["starting", "Iniciando Minecraft"],
  ["running", "Minecraft en ejecución"],
]);

export function mountLaunchProgress(root) {
  const button = root.querySelector("[data-sa-play]");
  const detail = root.querySelector("[data-sa-play-detail]");
  const progress = root.querySelector("[data-sa-progress]");
  const track = root.querySelector("[data-sa-progress-track]");
  const label = root.querySelector("[data-sa-progress-label]");
  const live = root.querySelector("[data-sa-live]");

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

  return {
    setActive(active) {
      root.toggleAttribute("data-launching", active);
      if (active) button.setAttribute("aria-busy", "true");
      else button.removeAttribute("aria-busy");
      display(active ? "Preparando partida" : "", null);
    },
    update({ phase, percent }) {
      const text = labels.get(phase);
      if (root.hasAttribute("data-launching") && text) display(text, percent);
    },
  };
}
