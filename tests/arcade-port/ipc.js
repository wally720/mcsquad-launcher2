import shell from "../../src/launcher-shell.html?raw";
import { localize } from "../../src/i18n.js";
import { startLauncher } from "../../src/startup.js";
import { mountAccess } from "./access.js";
import { mountPreferences } from "./preferences.js";
import { mountServerStatus } from "./server-status.js";
import startupMarkup from "./startup.html?raw";
import frameMarkup from "./window-frame.html?raw";
import "../../src/style.css";
import "./ipc.css";
import "./squad-arcade-startup.css";

export async function mountIpcHome(home) {
  mountServerStatus(home);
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
  serverDialog.append(serverSelect);
  section.append(serverDialog);
  document.querySelector(".titlebar").outerHTML = frameMarkup;
  document.querySelector("main").replaceWith(page.querySelector("main"));
  document.body.classList.add("port-ipc");
  document.querySelector('#startup-status > [role="status"]').outerHTML = startupMarkup;
  localize(document);
  mountAccess(home);
  home.prepare = () => mountPreferences(home);
  startLauncher(home);
}
