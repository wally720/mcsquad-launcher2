import shell from "../../index.html?raw";
import { startLauncher } from "../../src/startup.js";
import { mountAccess } from "./access.js";
import { mountPreferences } from "./preferences.js";
import startupMarkup from "./startup.html?raw";
import frameMarkup from "./window-frame.html?raw";
import "../../src/style.css";
import "./ipc.css";
import "./squad-arcade-startup.css";

export async function mountIpcHome(home) {
  const page = new DOMParser().parseFromString(shell, "text/html");
  const section = page.querySelector("#accounts");
  const prototype = section.querySelector(".arcade");
  const serverSelect = prototype.querySelector("#arcade-server");
  prototype.replaceWith(home.root);
  home.openAccount = home.root.querySelector('[data-sa-open="account"]');
  home.openServer = home.root.querySelector("[data-sa-select-server]");
  for (const button of [home.openAccount, home.openServer]) {
    button.removeAttribute("aria-disabled");
    button.setAttribute("aria-haspopup", "dialog");
  }
  const serverDialog = document.createElement("dialog");
  home.serverDialog = serverDialog;
  serverDialog.innerHTML = `<form method="dialog">
    <label for="arcade-server">Seleccionar servidor</label>
    <button type="submit">Cerrar</button>
  </form>`;
  serverDialog.setAttribute("aria-label", "Seleccionar servidor");
  serverDialog.querySelector("label").after(serverSelect);
  section.append(serverDialog);
  home.openServer.addEventListener("click", () => {
    serverDialog.showModal();
    serverSelect.focus();
  });
  serverDialog.addEventListener("close", () => home.openServer.focus());
  document.querySelector(".titlebar").outerHTML = frameMarkup;
  document.querySelector("main").replaceWith(page.querySelector("main"));
  document.body.classList.add("port-ipc");
  document.querySelector('#startup-status > [role="status"]').outerHTML = startupMarkup;
  mountAccess(home);
  await mountPreferences(home);
  startLauncher(home);
}
