export function mountLauncherLinks(section, invoke) {
  for (const link of section.querySelectorAll("[data-open-launcher-link]")) {
    link.addEventListener("click", async (event) => {
      event.preventDefault();
      const status = section.querySelector(
        link.closest("#settingsContainer") ? ".workspace-status" : "#account-status",
      );
      status.textContent = "";
      try {
        await invoke("open_launcher_link", { link: link.dataset.openLauncherLink });
      } catch (error) {
        status.textContent =
          typeof error === "string" ? error : "No se pudo abrir el enlace en el navegador.";
      }
    });
  }
}
