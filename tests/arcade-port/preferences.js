import { invoke } from "@tauri-apps/api/core";
import introMarkup from "./intro.html?raw";
import { createIntro } from "./intro.js";
import "./squad-arcade-intro.css";

const flags = {
  showIntro: "Mostrar introducción al iniciar",
  fullscreen: "Pantalla completa",
  autoConnect: "Conectar automáticamente",
  launchDetached: "Mantener Minecraft abierto al cerrar el launcher",
};

export async function mountPreferences(home) {
  const section = document.querySelector("#accounts");
  section.insertAdjacentHTML(
    "beforeend",
    `<dialog id="arcade-preferences" aria-labelledby="arcade-preferences-title">
      <form>
        <h3 id="arcade-preferences-title">Ajustes</h3>
        <label>Ancho de ventana <input type="number" name="width" min="1" max="4294967295" required /></label>
        <label>Alto de ventana <input type="number" name="height" min="1" max="4294967295" required /></label>
        ${Object.entries(flags)
          .map(([key, label]) => `<label><input type="checkbox" name="${key}" /> ${label}</label>`)
          .join("")}
        <p role="status"></p>
        <button type="button">Cancelar</button>
        <button type="submit">Guardar ajustes</button>
      </form>
    </dialog>
    <dialog id="arcade-mods" aria-labelledby="arcade-mods-title">
      <form method="dialog">
        <h3 id="arcade-mods-title" tabindex="-1" autofocus>Mods del catálogo</h3>
        <p></p>
        <h4>Requeridos</h4><ul data-required></ul>
        <h4>Opcionales</h4><ul data-optional></ul>
        <p role="status"></p>
        <button type="submit">Cerrar</button>
      </form>
    </dialog>`,
  );
  const settings = section.querySelector("#arcade-preferences");
  const mods = section.querySelector("#arcade-mods");
  const form = settings.querySelector("form");
  const status = form.querySelector("[role=status]");
  const modsStatus = mods.querySelector("[role=status]");
  const cancel = form.querySelector('[type="button"]');
  const saveButton = form.querySelector('[type="submit"]');
  const settingsTrigger = home.root.querySelector('[data-sa-open="settings"]');
  const modsTrigger = home.root.querySelector('[data-sa-open="mods"]');
  const save = async (change) => {
    preferences = await invoke("save_arcade_preferences", { change });
    return preferences;
  };
  let preferences;

  home.renderModules = (server) => {
    mods.querySelector("p").textContent = server ? server.name : "Sin servidor seleccionado";
    for (const required of [true, false]) {
      const list = mods.querySelector(required ? "[data-required]" : "[data-optional]");
      list.replaceChildren(
        ...(server?.mods ?? [])
          .filter((mod) => mod.required === required)
          .map((mod) => {
            const row = document.createElement("li");
            if (mod.id) {
              const label = document.createElement("label");
              const input = document.createElement("input");
              input.type = "checkbox";
              input.checked = mod.enabled;
              input.value = mod.id;
              input.addEventListener("change", async () => {
                const controls = mods.querySelectorAll("input");
                controls.forEach((control) => (control.disabled = true));
                modsStatus.textContent = "";
                try {
                  const updated = await invoke("save_arcade_mod", {
                    serverId: server.id,
                    moduleId: mod.id,
                    enabled: input.checked,
                  });
                  home.renderModules(updated);
                  if (mods.open) {
                    [...mods.querySelectorAll("input")]
                      .find((control) => control.value === mod.id)
                      ?.focus();
                  }
                  modsStatus.textContent = "Selección guardada.";
                } catch (error) {
                  input.checked = mod.enabled;
                  modsStatus.textContent =
                    typeof error === "string" ? error : "No se pudo guardar la selección.";
                  if (mods.open) input.focus();
                } finally {
                  controls.forEach((control) => (control.disabled = false));
                }
              });
              label.append(input, ` ${mod.name}`);
              row.append(label);
            } else {
              row.textContent = required || mod.enabled ? mod.name : `${mod.name} (inactivo)`;
            }
            return row;
          }),
      );
      if (!list.children.length) {
        const row = document.createElement("li");
        row.textContent = "No hay módulos";
        list.append(row);
      }
    }
  };

  modsTrigger.removeAttribute("aria-disabled");
  modsTrigger.setAttribute("aria-haspopup", "dialog");
  modsTrigger.addEventListener("click", () => {
    modsStatus.textContent = "";
    mods.showModal();
  });
  mods.addEventListener("close", () => modsTrigger.focus());

  try {
    preferences = await invoke("get_arcade_preferences");
  } catch {
    return;
  }
  home.preferences(preferences.theme, async (theme) => (await save({ theme })).theme);
  if (preferences.showIntro) mountIntro(home, save);
  settingsTrigger.removeAttribute("aria-disabled");
  settingsTrigger.setAttribute("aria-haspopup", "dialog");
  settingsTrigger.addEventListener("click", () => {
    if (home.play.hasAttribute("aria-busy")) return;
    const { game, showIntro } = preferences;
    form.elements.width.value = game.width;
    form.elements.height.value = game.height;
    form.elements.showIntro.checked = showIntro;
    form.elements.fullscreen.checked = game.fullscreen;
    form.elements.autoConnect.checked = game.auto_connect;
    form.elements.launchDetached.checked = game.launch_detached;
    status.textContent = "";
    settings.showModal();
  });
  cancel.addEventListener("click", () => settings.close());
  settings.addEventListener("cancel", (event) => {
    if (saveButton.disabled) event.preventDefault();
  });
  settings.addEventListener("close", () => settingsTrigger.focus());
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (saveButton.disabled) return;
    cancel.disabled = saveButton.disabled = true;
    const fields = new FormData(form);
    try {
      await save({
        width: Number(fields.get("width")),
        height: Number(fields.get("height")),
        ...Object.fromEntries(Object.keys(flags).map((key) => [key, fields.has(key)])),
      });
      settings.close();
    } catch (error) {
      status.textContent =
        typeof error === "string" ? error : "No se pudieron guardar los ajustes.";
    } finally {
      cancel.disabled = saveButton.disabled = false;
    }
  });
}

function mountIntro(home, save) {
  const main = document.querySelector("main");
  const startup = document.querySelector("#startupSurface");
  main.inert = true;
  startup.hidden = true;
  document.body.insertAdjacentHTML("beforeend", introMarkup);
  const intro = document.querySelector("#welcomeContainer");
  intro.querySelector(".sai-seal").src = new URL(
    "./assets/images/SealCircle.png",
    import.meta.url,
  ).href;
  const audio = intro.querySelector("[data-sai-audio]");
  audio.src = new URL("./assets/audio/intro-tormenta-arcade.wav", import.meta.url).href;
  audio.volume = 0.2;

  function restoreMain() {
    intro.remove();
    main.inert = false;
  }

  let controller;
  let pendingSave;
  const finished = new Promise((resolve) => {
    controller = createIntro(intro, resolve, () => {
      pendingSave = save({ showIntro: false }).catch(() => {
        document.querySelector("#account-status").textContent =
          "No se pudo guardar la preferencia de introducción.";
      });
    });
  });
  home.beforeAccounts = async () => {
    controller.setRuntimeReady();
    await finished;
    await pendingSave;
    restoreMain();
  };
  home.startupFailed = () => {
    controller.cancelForFatal();
    restoreMain();
  };
  controller.start();
}
