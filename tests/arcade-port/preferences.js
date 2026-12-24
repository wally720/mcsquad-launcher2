import { t, localizeError } from "../../src/i18n.js";
import { Channel, invoke } from "@tauri-apps/api/core";
import { getName, getVersion } from "@tauri-apps/api/app";
import { mountSkin } from "./skin.js";
import introMarkup from "./intro.html?raw";
import { createIntro } from "./intro.js";
import { mountLauncherLinks } from "./links.js";
import "./squad-arcade-intro.css";
import "./workspace.css";
import "./squad-arcade-settings.css";
import "./squad-arcade-settings-mods.css";

export async function mountPreferences(home) {
  const flags = {
    showIntro: t("prefs.showIntro"),
    allowPrerelease: t("prefs.allowPrerelease"),
    fullscreen: t("prefs.fullscreen"),
    autoConnect: t("prefs.autoConnect"),
    launchDetached: t("prefs.launchDetached"),
  };

  const tabs = {
    Account: [t("prefs.account"), t("prefs.accountTitle"), t("prefs.accountDesc")],
    Minecraft: ["Minecraft", t("prefs.minecraftTitle"), t("prefs.minecraftDesc")],
    Mods: ["Mods", t("prefs.modsTitle"), t("prefs.modsDesc")],
    Java: ["Java", t("prefs.javaTitle"), t("prefs.javaDesc")],
    Launcher: ["Launcher", t("prefs.launcherTitle"), t("prefs.launcherDesc")],
    About: [t("prefs.about"), t("prefs.aboutTitle"), t("prefs.aboutDesc")],
    Update: [t("prefs.updates"), t("prefs.updatesTitle"), t("prefs.updatesDesc")],
  };

  const field = (name) => `
  <label class="settingsFieldContainer">
    <span>
      <span class="settingsFieldTitle"${name === "launchDetached" ? ' id="settings-field-launchDetached"' : ""}>${flags[name]}</span>
      ${name === "launchDetached" ? `<small class="settingsFieldDesc" id="settings-detached-detail">${t("prefs.launchDetachedDetail")}</small>` : ""}
    </span>
    ${toggle(name)}
  </label>`;
  const toggle = (name = "") => `
  <span class="toggleSwitch">
    <input type="checkbox" name="${name}" ${name === "launchDetached" ? 'aria-labelledby="settings-field-launchDetached" aria-describedby="settings-detached-detail"' : ""} />
    <span class="toggleSwitchSlider" aria-hidden="true"></span>
  </span>`;
  const panel = (id, content) => `
  <div id="settingsTab${id}" class="settingsTab${id === "Mods" ? " sa-module-bay is-squad-mods-ready" : ""}"
    role="tabpanel" aria-labelledby="settingsNav${id}" tabindex="0" hidden>
    <header class="settingsTabHeader">
      <h2 class="settingsTabHeaderText">${tabs[id][1]}</h2>
      <p class="settingsTabHeaderDesc">${tabs[id][2]}</p>
    </header>
    ${content}
  </div>`;

  const section = document.querySelector("#accounts");
  section.insertAdjacentHTML(
    "beforeend",
    `<form id="settingsContainer" class="is-squad-settings-ready arcade-workspace" aria-label="${t("prefs.settings")}" hidden novalidate>
      <div id="settingsContainerLeft">
        <div id="settingsNavContainer">
          <header id="settingsNavHeader" data-sa-kicker="SQUAD ARCADE" data-sa-title="${t("prefs.settingsLauncher")}">
            <span id="settingsNavHeaderText">${t("prefs.settings")}</span>
          </header>
          <div id="settingsNavItemsContainer">
            <div id="settingsNavItemsContent">
              <div class="squadSettingsTabList" role="tablist" aria-label="${t("prefs.settingsSections")}" aria-orientation="vertical">
                ${Object.entries(tabs)
                  .map(
                    ([id, [name, title]], i) => `
                  ${id === "About" ? '<div class="settingsNavSpacer" aria-hidden="true"></div>' : ""}
                  <button type="button" class="settingsNavItem" id="settingsNav${id}" role="tab" data-sa-index="0${i + 1}"
                    aria-selected="false" tabindex="-1" ${title ? `aria-controls="settingsTab${id}"` : `disabled title="${t("prefs.notAvailableQa")}"`}>${name}</button>
                `,
                  )
                  .join("")}
              </div>
              <div id="settingsNavContentBottom">
                <button id="settingsNavDone" type="submit">${t("prefs.done")}</button>
              </div>
            </div>
          </div>
        </div>
      </div>
      <div id="settingsContainerRight">
        ${panel(
          "Account",
          `
          <section class="settingsAuthAccountTypeContainer">
            <header class="settingsAuthAccountTypeHeader">
              <span><i class="arcade-microsoft-mark" aria-hidden="true"></i> Microsoft</span>
              <button type="button" id="settingsAddMicrosoftAccount">${t("prefs.addMicrosoft")}</button>
            </header>
            <div class="settingsAccountCard">
              <img alt="" width="116" height="116" />
              <canvas width="16" height="32" aria-hidden="true" hidden></canvas>
              <div>${t("prefs.username")} <strong id="settingsAccountName"></strong></div>
              <button type="button" id="settingsManageAccounts" aria-haspopup="dialog">${t("prefs.manageAccounts")}</button>
            </div>
          </section>`,
        )}
        ${panel(
          "Minecraft",
          `
          <div id="settingsGameResolutionContainer">
            <strong class="settingsFieldTitle">${t("prefs.gameResolution")}</strong>
            <div id="settingsGameResolutionContent">
              <input type="number" name="width" aria-label="${t("prefs.resolutionWidth")}" min="1" max="4294967295" required />
              <span aria-hidden="true">✖</span>
              <input type="number" name="height" aria-label="${t("prefs.resolutionHeight")}" min="1" max="4294967295" required />
            </div>
          </div>
          ${["fullscreen", "autoConnect", "launchDetached"].map(field).join("")}`,
        )}
        ${panel(
          "Mods",
          `
          <div class="sa-equipment-server">
            <img class="serverListingImg" alt="" />
            <div class="settingsSelServContent">
              <strong class="serverListingName"></strong>
              <small class="serverListingDescription"></small>
              <small class="serverListingInfo"><span class="workspace-minecraft-version" hidden></span> <span class="workspace-pack-version" hidden></span></small>
            </div>
            <button type="button" class="settingsSwitchServerButton" aria-haspopup="dialog">${t("prefs.change")}</button>
          </div>
          <div id="settingsModsContainer" class="sa-equipment-rack" data-sa-label="${t("prefs.packRack")}">
            <div class="sa-equipment-panel sa-equipment-panel-external">
              <h3 class="settingsModsHeader sa-rack-heading">${t("prefs.additionalMods")}</h3>
              <button type="button" id="settingsDropinFileSystemButton" data-content-folder="mods" aria-describedby="workspace-local-mods" disabled>${t("prefs.addMods")}</button>
              <p id="workspace-local-mods">${t("prefs.localModsBefore")}<button type="button" id="workspace-import-mod" disabled>${t("prefs.importJar")}</button>${t("prefs.localModsAfter")}</p>
              <div id="settingsDropinModsContent"></div>
            </div>
            <div class="sa-mod-bank" data-sa-required-lock-slot>
              <h3 class="settingsModsHeader sa-rack-heading">${t("prefs.requiredMods")}</h3>
              <div id="settingsReqModsContent" data-required></div>
            </div>
            <div class="sa-mod-bank">
              <h3 class="settingsModsHeader sa-rack-heading">${t("prefs.optionalMods")}</h3>
              <div id="settingsOptModsContent" data-optional></div>
            </div>
            <div id="settingsShadersContainer" class="sa-equipment-panel sa-equipment-panel-shaders" data-sa-rack="shaderpacks">
              <h3 class="settingsModsHeader sa-rack-heading">Shaderpacks</h3>
              <div id="settingsShaderpackWrapper">
                <button type="button" id="settingsShaderpackButton" data-content-folder="shaderpacks" aria-label="${t("prefs.addShader")}" disabled>+</button>
                <select id="settingsShadersSelected" class="settingsSelectContainer" aria-label="${t("prefs.selectShader")}" disabled>
                  <option value="">${t("prefs.disabled")}</option>
                </select>
              </div>
            </div>
          </div>`,
        )}
        ${panel(
          "Java",
          `<div class="settingsSelServContainer workspace-java-server">
            <strong id="workspace-java-server"></strong>
            <button class="settingsSwitchServerButton" type="button" aria-haspopup="dialog">${t("prefs.change")}</button>
          </div>
          <section id="settingsMemoryContainer">
            <h3 id="settingsMemoryTitle">${t("prefs.memory")}</h3>
            <p id="workspace-java-memory">${t("prefs.noMemoryRecommendation")}</p>
            <fieldset id="workspace-heap" aria-describedby="workspace-heap-limit" disabled>
              <legend>${t("prefs.serverJavaMemory")}</legend>
              <label><input type="checkbox" id="workspace-heap-custom" /> ${t("prefs.customize")}</label>
              <div id="workspace-heap-values" hidden>
                <label>${t("prefs.initialMib")} <input type="number" id="workspace-heap-initial" min="512" required /></label>
                <label>${t("prefs.maximumMib")} <input type="number" id="workspace-heap-maximum" min="512" required /></label>
              </div>
              <p id="workspace-heap-limit"></p>
            </fieldset>
          </section>
          <section class="settingsFileSelContainer">
            <h3 class="settingsFieldTitle">${t("prefs.javaInstallation")}</h3>
            <p id="workspace-java-range"></p>
            <p id="workspace-java-runtime" role="status"></p>
            <div class="workspace-java-actions">
              <button type="button" id="workspace-java-choose" disabled>${t("prefs.chooseExecutable")}</button>
              <button type="button" id="workspace-java-auto" disabled>${t("prefs.useAutomatic")}</button>
            </div>
            <p>${t("prefs.javaSavedImmediately")}</p>
          </section>
          <section id="settingsJVMOptsContainer">
            <h3 id="settingsJVMOptsTitle">${t("prefs.jvmOptions")}</h3>
            <label>${t("prefs.garbageCollection")}
              <select id="workspace-g1-mode" aria-describedby="workspace-g1-note" disabled>
                <option value="automatic">${t("prefs.automatic")}</option>
                <option value="g1" disabled>${t("prefs.customG1")}</option>
              </select>
            </label>
            <div id="workspace-g1-values" hidden>
              <label>${t("prefs.targetPause")} <input type="number" id="workspace-g1-pause" min="1" max="1000" required /></label>
              <label>${t("prefs.g1Reserve")} <input type="number" id="workspace-g1-reserve" min="1" max="50" required /></label>
            </div>
            <p id="workspace-g1-note">${t("prefs.g1Note")}</p>
          </section>`,
        )}
        ${panel(
          "Launcher",
          `${field("showIntro")}
          ${field("allowPrerelease")}
          <p id="workspace-prerelease-note">${t("prefs.prereleaseNote")}</p>
          <section class="settingsFileSelContainer" id="workspace-data-directory" hidden>
            <h3 class="settingsFieldTitle">${t("prefs.dataDirectory")}</h3>
            <p id="workspace-data-current" role="status"></p>
            <div class="workspace-java-actions">
              <button type="button" id="workspace-data-choose" aria-describedby="workspace-data-note">${t("prefs.chooseFolder")}</button>
              <button type="button" id="workspace-data-reset">${t("prefs.useDefaultFolder")}</button>
            </div>
            <p id="workspace-data-note">${t("prefs.dataNote")}</p>
          </section>`,
        )}
        ${panel(
          "About",
          `<section id="settingsAboutCurrentContainer">
            <div id="settingsAboutCurrentHeadline">
              <img id="settingsAboutLogo" alt="" width="64" height="64" />
              <div>
                <h3 id="settingsAboutTitle">MCSquad Launcher Arcade</h3>
                <p>${t("prefs.version")} <strong id="settingsAboutCurrentVersionValue">${t("prefs.checking")}</strong></p>
              </div>
            </div>
            <div id="settingsAboutButtons">
              <a href="#" class="settingsAboutButton" data-open-launcher-link="source">${t("prefs.source")}</a>
              <a href="#" class="settingsAboutButton" data-open-launcher-link="support">${t("prefs.support")}</a>
            </div>
          </section>
          <section class="settingsChangelogContainer">
            <h3>${t("prefs.releaseNotes")}</h3>
            <p>${t("prefs.noReleaseNotes")}</p>
          </section>`,
        )}
        ${panel(
          "Update",
          `<section id="settingsUpdateStatusContainer" class="settingsChangelogContainer">
            <h3 id="settingsUpdateTitle">${t("prefs.squadUpdates")}</h3>
            <p>${t("prefs.installedVersion")} <strong id="settingsUpdateVersionValue">${t("prefs.checking")}</strong></p>
            <p id="settingsUpdateStatus" role="status"></p>
            <p id="settingsUpdateNotes" hidden></p>
            <div id="settingsUpdateActionContainer">
              <button type="button" id="settingsUpdateActionButton">${t("prefs.checkUpdates")}</button>
              <button type="button" id="settingsInstallUpdate" hidden>${t("prefs.installUpdate")}</button>
            </div>
          </section>`,
        )}
        <p class="workspace-status" role="status"></p>
      </div>
    </form>`,
  );
  mountLauncherLinks(section, invoke);
  const form = section.querySelector("#settingsContainer");
  const checkUpdate = form.querySelector("#settingsUpdateActionButton");
  const installUpdate = form.querySelector("#settingsInstallUpdate");
  const updateStatus = form.querySelector("#settingsUpdateStatus");
  const updateNotes = form.querySelector("#settingsUpdateNotes");
  form.elements.allowPrerelease.setAttribute("aria-describedby", "workspace-prerelease-note");
  let updateVersion;
  let updateGeneration = 0;
  function clearUpdate() {
    updateGeneration++;
    installUpdate.hidden = true;
    updateVersion = undefined;
    updateNotes.hidden = true;
    updateStatus.textContent = "";
  }
  form.elements.allowPrerelease.addEventListener("change", clearUpdate);
  checkUpdate.addEventListener("click", async () => {
    if (form.elements.allowPrerelease.checked !== preferences?.allowPrerelease) {
      clearUpdate();
      updateStatus.textContent = t("prefs.saveBeforeUpdate");
      return;
    }
    checkUpdate.disabled = true;
    clearUpdate();
    const generation = updateGeneration;
    updateStatus.textContent = t("prefs.checkingUpdates");
    try {
      const result = await invoke("check_launcher_update");
      if (generation !== updateGeneration) return;
      if (result.status === "available") {
        updateVersion = result.version;
        updateStatus.textContent = t("prefs.updateAvailable", { version: updateVersion });
        updateNotes.textContent = result.notes;
        updateNotes.hidden = !result.notes;
        installUpdate.hidden = false;
      } else {
        updateStatus.textContent =
          result.status === "disabled" ? t("prefs.noUpdateChannel") : t("prefs.upToDate");
      }
    } catch (error) {
      if (generation !== updateGeneration) return;
      updateStatus.textContent =
        typeof error === "string" ? localizeError(error) : t("prefs.updateCheckError");
    } finally {
      checkUpdate.disabled = false;
    }
  });
  installUpdate.addEventListener("click", async () => {
    if (!updateVersion || checkUpdate.disabled) return;
    const restoreFocus = document.activeElement === installUpdate;
    checkUpdate.disabled = true;
    installUpdate.disabled = true;
    updateStatus.textContent = t("prefs.downloadingUpdate");
    try {
      await invoke("install_launcher_update", { version: updateVersion });
    } catch (error) {
      updateStatus.textContent =
        typeof error === "string" ? localizeError(error) : t("prefs.updateInstallError");
      installUpdate.hidden = true;
      updateVersion = undefined;
    } finally {
      checkUpdate.disabled = false;
      installUpdate.disabled = false;
      if (restoreFocus && installUpdate.hidden && document.activeElement === document.body) {
        checkUpdate.focus();
      }
    }
  });
  const mods = form.querySelector("#settingsTabMods");
  const status = form.querySelector(".workspace-status");
  const localMods = mods.querySelector("#settingsDropinModsContent");
  const shaderPack = mods.querySelector("#settingsShadersSelected");
  let shaderRequest = 0;
  async function refreshShaders() {
    const request = ++shaderRequest;
    const serverId = mods.dataset.serverId;
    shaderPack.disabled = true;
    shaderPack.replaceChildren(new Option(t("prefs.disabled"), ""));
    delete shaderPack.dataset.saved;
    if (!serverId) return;
    try {
      const result = await invoke("list_arcade_shaders", { serverId });
      if (request !== shaderRequest || mods.hidden || form.hidden) return;
      for (const pack of result.packs) shaderPack.add(new Option(pack, pack));
      if (result.selected && !result.packs.includes(result.selected)) {
        const missing = new Option(t("prefs.shaderMissing"), result.selected);
        missing.disabled = true;
        shaderPack.add(missing);
      }
      shaderPack.value = result.selected ?? "";
      shaderPack.dataset.saved = shaderPack.value;
      shaderPack.disabled = !result.supported;
    } catch (error) {
      if (request === shaderRequest && !mods.hidden && !form.hidden)
        status.textContent =
          typeof error === "string" ? localizeError(error) : t("prefs.shaderLoadError");
    }
  }
  shaderPack.addEventListener("change", async () => {
    const request = shaderRequest;
    const pack = shaderPack.value;
    shaderPack.disabled = true;
    try {
      await invoke("save_arcade_shader", { serverId: mods.dataset.serverId, pack: pack || null });
      if (request === shaderRequest) {
        shaderPack.dataset.saved = pack;
        status.textContent = t("prefs.selectionSaved");
      }
    } catch (error) {
      if (request === shaderRequest) {
        shaderPack.value = shaderPack.dataset.saved;
        status.textContent =
          typeof error === "string" ? localizeError(error) : t("prefs.shaderSaveError");
      }
    } finally {
      if (request === shaderRequest) {
        shaderPack.disabled = false;
        if (!form.hidden && !mods.hidden && document.activeElement === document.body)
          shaderPack.focus();
      }
    }
  });
  let localRequest = 0;
  let renderedMods = [];
  async function refreshLocalMods() {
    const request = ++localRequest;
    const serverId = mods.dataset.serverId;
    if (localMods.dataset.serverId !== serverId) {
      localMods.dataset.serverId = serverId;
      renderedMods = [];
      localMods.replaceChildren();
    }
    if (!serverId) return;
    try {
      const files = await invoke("list_arcade_local_mods", { serverId });
      if (request !== localRequest || mods.hidden || form.hidden) return;
      // Returning from Explorer must not replace the checkbox receiving the first click.
      if (
        files.length === renderedMods.length &&
        files.every((file, i) => file.filename === renderedMods[i].filename)
      )
        return;
      renderedMods = files;
      localMods.replaceChildren();
      for (const file of files) {
        const row = document.createElement("div");
        row.className = "settingsBaseMod settingsMod";
        const label = document.createElement("label");
        const name = document.createElement("span");
        name.className = "settingsModName";
        name.textContent = file.name;
        const remove = document.createElement("button");
        remove.type = "button";
        remove.className = "settingsDropinRemoveButton";
        remove.textContent = t("prefs.remove");
        remove.setAttribute("aria-label", t("prefs.trashLabel", { name: file.name }));
        label.append(name);
        label.insertAdjacentHTML("beforeend", toggle());
        row.append(remove, label);
        const input = row.querySelector("input");
        input.checked = file.enabled;
        row.toggleAttribute("enabled", file.enabled);
        remove.addEventListener("click", async () => {
          if (!window.confirm(t("prefs.trashConfirm", { name: file.name }))) return;
          remove.disabled = input.disabled = true;
          try {
            await invoke("recycle_arcade_local_mod", { serverId, filename: file.filename });
            if (!row.isConnected) return;
            status.textContent = t("prefs.modTrashed");
            await refreshLocalMods();
            if (!mods.hidden && !form.hidden)
              (localMods.querySelector("button") ?? importMod).focus();
          } catch (error) {
            if (row.isConnected)
              status.textContent =
                typeof error === "string" ? localizeError(error) : t("prefs.modTrashError");
          } finally {
            remove.disabled = input.disabled = false;
          }
        });
        input.addEventListener("change", async () => {
          remove.disabled = input.disabled = true;
          try {
            Object.assign(
              file,
              await invoke("toggle_arcade_local_mod", {
                serverId,
                filename: file.filename,
                enabled: input.checked,
              }),
            );
            if (row.isConnected) status.textContent = t("prefs.selectionSaved");
          } catch (error) {
            if (row.isConnected)
              status.textContent =
                typeof error === "string" ? localizeError(error) : t("prefs.localModChangeError");
          } finally {
            input.checked = file.enabled;
            row.toggleAttribute("enabled", file.enabled);
            remove.disabled = input.disabled = false;
            if (
              row.isConnected &&
              !form.hidden &&
              !mods.hidden &&
              document.activeElement === document.body
            )
              input.focus();
          }
        });
        localMods.append(row);
      }
    } catch (error) {
      if (request === localRequest && !mods.hidden && !form.hidden) {
        renderedMods = [];
        localMods.replaceChildren();
        status.textContent =
          typeof error === "string" ? localizeError(error) : t("prefs.localModsReadError");
      }
    }
  }
  const refreshMods = () => {
    if (!mods.hidden && !form.hidden) {
      void refreshLocalMods();
      void refreshShaders();
    }
  };
  window.addEventListener("focus", refreshMods);
  const importMod = mods.querySelector("#workspace-import-mod");
  const dropZone = mods.querySelector("#settingsDropinFileSystemButton");
  const drops = new Channel(({ position, drop_id }) => {
    const over =
      !importMod.disabled &&
      position &&
      document.elementFromPoint(position.x / devicePixelRatio, position.y / devicePixelRatio) ===
        dropZone;
    dropZone.toggleAttribute("drag", Boolean(over && drop_id === null));
    if (over && drop_id !== null) void importLocalMod(drop_id);
  });
  void invoke("watch_mod_drops", { channel: drops })
    .then(() => {
      dropZone.textContent = t("prefs.dropJar");
    })
    .catch(() => {
      // The native file picker still works without drag-and-drop.
    });
  importMod.addEventListener("click", () => importLocalMod(null));
  async function importLocalMod(dropId) {
    const serverId = mods.dataset.serverId;
    const visible = () => !form.hidden && !mods.hidden && mods.dataset.serverId === serverId;
    importMod.disabled = true;
    status.textContent = "";
    try {
      if ((await invoke("import_arcade_local_mod", { serverId, dropId })) && visible()) {
        status.textContent = t("prefs.modImported");
        await refreshLocalMods();
      }
    } catch (error) {
      if (visible())
        status.textContent =
          typeof error === "string" ? localizeError(error) : t("prefs.modImportError");
    } finally {
      importMod.disabled = !mods.dataset.serverId;
      if (visible() && document.activeElement === document.body) importMod.focus();
    }
  }
  const contentFolders = [...mods.querySelectorAll("[data-content-folder]")];
  for (const button of contentFolders) {
    button.addEventListener("click", async () => {
      status.textContent = "";
      try {
        await invoke("open_arcade_content_folder", {
          serverId: mods.dataset.serverId,
          content: button.dataset.contentFolder,
        });
      } catch (error) {
        status.textContent =
          typeof error === "string" ? localizeError(error) : t("prefs.folderOpenError");
      }
    });
  }
  const saveButton = form.querySelector('[type="submit"]');
  const settingsTrigger = home.root.querySelector('[data-sa-open="settings"]');
  const modsTrigger = home.root.querySelector('[data-sa-open="mods"]');
  const save = async (change) => {
    preferences = await invoke("save_arcade_preferences", { change });
    return preferences;
  };
  let preferences;
  let origin;
  const tablist = form.querySelector("[role=tablist]");
  const available = [...tablist.querySelectorAll("button:not(:disabled)")];
  const javaPanel = form.querySelector("#settingsTabJava");
  const switchers = [...form.querySelectorAll(".settingsSwitchServerButton")];
  const javaServer = javaPanel.querySelector("#workspace-java-server");
  const javaMemory = javaPanel.querySelector("#workspace-java-memory");
  const javaRange = javaPanel.querySelector("#workspace-java-range");
  const javaRuntime = javaPanel.querySelector("#workspace-java-runtime");
  const chooseJava = javaPanel.querySelector("#workspace-java-choose");
  const autoJava = javaPanel.querySelector("#workspace-java-auto");
  const heap = javaPanel.querySelector("#workspace-heap");
  const heapCustom = heap.querySelector("#workspace-heap-custom");
  const heapValues = heap.querySelector("#workspace-heap-values");
  const heapInitial = heap.querySelector("#workspace-heap-initial");
  const heapMaximum = heap.querySelector("#workspace-heap-maximum");
  const heapLimit = heap.querySelector("#workspace-heap-limit");
  const g1Mode = form.querySelector("#workspace-g1-mode");
  const g1Values = form.querySelector("#workspace-g1-values");
  const g1Pause = form.querySelector("#workspace-g1-pause");
  const g1Reserve = form.querySelector("#workspace-g1-reserve");
  const ownServerSetting = (map) =>
    Object.hasOwn(map ?? {}, javaServerId) ? map[javaServerId] : undefined;
  const savedHeap = () => ownServerSetting(preferences?.javaMemory);
  const savedG1 = () => ownServerSetting(preferences?.javaG1);
  let supportsG1 = false;
  let javaServerId;
  let javaRequest = 0;

  function syncHeapControls() {
    const limit = preferences?.javaMemoryLimitMib;
    heapValues.hidden = !heapCustom.checked;
    heapInitial.disabled = heapMaximum.disabled = !heapCustom.checked || !limit;
  }
  function resetHeap() {
    const memory = savedHeap();
    const limit = preferences?.javaMemoryLimitMib;
    heap.disabled = !javaServerId || (!limit && !memory);
    heapCustom.checked = Boolean(memory);
    heapCustom.disabled = !limit && !memory;
    heapInitial.value = memory?.initial_mib ?? "";
    heapMaximum.value = memory?.maximum_mib ?? "";
    for (const input of [heapInitial, heapMaximum]) {
      input.min = "512";
      input.max = limit ?? "";
    }
    heapLimit.textContent = limit ? t("prefs.heapLimit", { limit }) : t("prefs.heapLimitError");
    syncHeapControls();
  }
  heapCustom.addEventListener("change", syncHeapControls);

  function syncG1() {
    g1Mode.disabled = !javaServerId || !preferences;
    g1Mode.options[1].disabled = !supportsG1;
    g1Values.hidden = g1Mode.value !== "g1";
    g1Pause.disabled = g1Reserve.disabled = g1Values.hidden || !supportsG1;
  }
  function resetG1() {
    const saved = savedG1();
    supportsG1 = false;
    g1Mode.value = saved ? "g1" : "automatic";
    g1Pause.value = saved?.pause_millis ?? 50;
    g1Reserve.value = saved?.reserve_percent ?? 20;
    syncG1();
  }
  g1Mode.addEventListener("change", syncG1);
  form.querySelector("#settingsAboutLogo").src = new URL(
    "./assets/images/SealCircle.png",
    import.meta.url,
  ).href;
  Promise.all([getName(), getVersion()]).then(
    ([name, version]) => {
      form.querySelector("#settingsAboutTitle").textContent = name;
      form.querySelector("#settingsAboutCurrentVersionValue").textContent = version;
      form.querySelector("#settingsUpdateVersionValue").textContent = version;
      home.root.querySelector("[data-sa-version]").textContent = `v${version}`;
    },
    () => {
      form.querySelector("#settingsAboutCurrentVersionValue").textContent = t("prefs.unavailable");
      form.querySelector("#settingsUpdateVersionValue").textContent = t("prefs.unavailable");
    },
  );
  const accountName = form.querySelector("#settingsAccountName");
  home.manageAccounts = form.querySelector("#settingsManageAccounts");
  home.addMicrosoftAccount = form.querySelector("#settingsAddMicrosoftAccount");
  const placeholder = form.querySelector(".settingsAccountCard img");
  const card = form.querySelector(".settingsAccountCard canvas");
  const skin = mountSkin(
    home.root,
    (account) => invoke("active_skin", { account }),
    (portrait) => {
      card.hidden = !portrait;
      placeholder.hidden = !!portrait;
      const ctx = card.getContext("2d");
      ctx.clearRect(0, 0, 16, 32);
      if (portrait) ctx.drawImage(portrait, 0, 0);
    },
  );
  const renderAccount = home.renderAccount.bind(home);
  home.renderAccount = (name) => {
    renderAccount(name);
    void skin(name ? section.querySelector("#account").value : "");
    accountName.textContent = name;
    if (!name && !form.hidden) closeWorkspace();
  };
  placeholder.src = new URL("../../src/art/player.svg", import.meta.url).href;
  mods.querySelector(".serverListingImg").src = new URL(
    "./assets/images/SealCircle.png",
    import.meta.url,
  ).href;

  home.renderModules = (server) => {
    const changed = mods.dataset.serverId !== (server?.id ?? "");
    mods.dataset.serverId = server?.id ?? "";
    for (const button of contentFolders) button.disabled = !server;
    importMod.disabled = !server;
    if (changed) refreshMods();
    if (javaServerId !== server?.id) {
      javaServerId = server?.id;
      javaServer.textContent = server?.name || t("prefs.noServer");
      resetHeap();
      resetG1();
      if (!form.hidden && !javaPanel.hidden) void refreshJava();
    }
    mods.querySelector(".serverListingName").textContent = server?.name || t("prefs.noServer");
    mods.querySelector(".serverListingDescription").textContent = server?.description || "";
    for (const [selector, version] of [
      [".workspace-minecraft-version", server?.minecraftVersion],
      [".workspace-pack-version", server?.version],
    ]) {
      const badge = mods.querySelector(selector);
      badge.textContent = version ?? "";
      badge.hidden = !version;
    }
    for (const required of [true, false]) {
      const list = mods.querySelector(required ? "[data-required]" : "[data-optional]");
      list.replaceChildren(
        ...(server?.mods ?? [])
          .filter((mod) => mod.required === required)
          .map((mod) => {
            const row = document.createElement(mod.id ? "label" : "div");
            row.className = "settingsBaseMod settingsMod";
            row.toggleAttribute("enabled", mod.enabled);
            const name = document.createElement("span");
            name.className = "settingsModName";
            name.textContent =
              required || mod.id || mod.enabled
                ? mod.name
                : t("prefs.inactiveMod", { name: mod.name });
            row.append(name);
            if (mod.id) {
              row.insertAdjacentHTML("beforeend", toggle());
              const input = row.querySelector("input");
              input.checked = mod.enabled;
              input.value = mod.id;
              input.addEventListener("change", async () => {
                const controls = mods.querySelectorAll("input");
                controls.forEach((control) => (control.inert = true));
                switchers.forEach((button) => (button.disabled = true));
                saveButton.disabled = true;
                status.textContent = "";
                try {
                  const updated = await invoke("save_arcade_mod", {
                    serverId: server.id,
                    moduleId: mod.id,
                    enabled: input.checked,
                  });
                  home.renderModules(updated);
                  void refreshShaders();
                  if (!form.hidden && !mods.hidden && document.activeElement === document.body) {
                    [...mods.querySelectorAll("input")]
                      .find((control) => control.value === mod.id)
                      ?.focus();
                  }
                  status.textContent = t("prefs.selectionSaved");
                } catch (error) {
                  input.checked = mod.enabled;
                  status.textContent =
                    typeof error === "string"
                      ? localizeError(error)
                      : t("prefs.selectionSaveError");
                } finally {
                  controls.forEach((control) => (control.inert = false));
                  switchers.forEach((button) => (button.disabled = home.openServer.disabled));
                  saveButton.disabled = false;
                  if (!form.hidden && !mods.hidden && document.activeElement === document.body)
                    input.focus();
                }
              });
            }
            return row;
          }),
      );
    }
  };

  async function refreshJava() {
    const request = ++javaRequest;
    javaMemory.textContent = t("prefs.noMemoryRecommendation");
    javaRange.textContent = "";
    javaRuntime.textContent = javaServerId ? t("prefs.checkingJava") : t("prefs.selectServer");
    chooseJava.disabled = autoJava.disabled = !javaServerId;
    if (!javaServerId) return;
    try {
      const result = await invoke("get_arcade_java");
      if (request !== javaRequest) return;
      if (javaServerId !== result.serverId) {
        javaRuntime.textContent = t("prefs.reopenJava");
        return;
      }
      supportsG1 = result.supportsG1;
      syncG1();
      javaRange.textContent = t("prefs.javaRange", {
        range: result.range,
        major: result.suggestedMajor,
      });
      if (result.minimumMib != null) {
        javaMemory.textContent = t("prefs.minimumMemory", { memory: result.minimumMib });
        if (result.recommendedMib != null)
          javaMemory.textContent += t("prefs.recommendedMemory", { memory: result.recommendedMib });
        const minimum = Math.max(result.minimumMib, 512);
        heapInitial.min = heapMaximum.min = minimum;
        const limit = preferences?.javaMemoryLimitMib;
        if (!savedHeap() && limit >= minimum) {
          // Do not overwrite a draft when re-entering Java.
          if (!heapInitial.value) heapInitial.value = minimum;
          if (!heapMaximum.value && result.recommendedMib != null)
            heapMaximum.value = Math.min(limit, result.recommendedMib);
        }
      }
      const { kind, major } = result.runtime;
      javaRuntime.textContent = {
        local: t(result.configured ? "prefs.javaLocalManual" : "prefs.javaLocalInstall", { major }),
        managed: t("prefs.javaManaged", { major }),
        installTemurin: t("prefs.javaInstallTemurin", { major }),
        unavailable: result.configured
          ? t("prefs.javaChosenUnavailable")
          : t("prefs.javaUnavailable"),
      }[kind];
    } catch (error) {
      if (request === javaRequest) {
        supportsG1 = false;
        syncG1();
        javaRuntime.textContent =
          typeof error === "string" ? localizeError(error) : t("prefs.javaCheckError");
      }
    }
  }

  for (const [button, action] of [
    [chooseJava, "choose"],
    [autoJava, "automatic"],
  ]) {
    button.addEventListener("click", async () => {
      if (saveButton.disabled || !javaServerId) return;
      chooseJava.disabled = autoJava.disabled = saveButton.disabled = true;
      switchers.forEach((switcher) => (switcher.disabled = true));
      status.textContent = "";
      try {
        if (await invoke("set_arcade_java_executable", { serverId: javaServerId, action })) {
          await refreshJava();
        }
      } catch (error) {
        status.textContent =
          typeof error === "string" ? localizeError(error) : t("prefs.javaChangeError");
      } finally {
        chooseJava.disabled = autoJava.disabled = !javaServerId;
        switchers.forEach((switcher) => (switcher.disabled = home.openServer.disabled));
        saveButton.disabled = false;
        if (!form.hidden && !javaPanel.hidden && document.activeElement === document.body)
          button.focus();
      }
    });
  }

  const dataDirectory = form.querySelector("#workspace-data-directory");
  const resetDirectory = form.querySelector("#workspace-data-reset");
  function renderDirectory() {
    dataDirectory.hidden = !preferences?.canChooseDirectory;
    if (dataDirectory.hidden) return;
    const name = preferences.dataDirectoryName;
    form.querySelector("#workspace-data-current").textContent =
      name === null ? t("prefs.defaultFolder") : t("prefs.selectedFolder", { name });
    resetDirectory.disabled = name === null;
  }
  for (const button of dataDirectory.querySelectorAll("button")) {
    button.addEventListener("click", async () => {
      if (saveButton.disabled) return;
      form.inert = saveButton.disabled = true;
      status.textContent = "";
      try {
        const saved = await invoke("set_arcade_data_directory", {
          reset: button === resetDirectory,
        });
        if (saved) {
          preferences = saved;
          renderDirectory();
          status.textContent = t("prefs.directorySaved");
        }
      } catch (error) {
        status.textContent =
          typeof error === "string" ? localizeError(error) : t("prefs.directoryChangeError");
      } finally {
        form.inert = saveButton.disabled = false;
        (button.disabled ? form.querySelector("#workspace-data-choose") : button).focus();
      }
    });
  }

  function selectTab(tab) {
    for (const button of available) {
      const active = button === tab;
      button.toggleAttribute("selected", active);
      button.setAttribute("aria-selected", String(active));
      button.tabIndex = active ? 0 : -1;
      const content = form.querySelector(`#${button.getAttribute("aria-controls")}`);
      content.hidden = !active;
      if (active) content.scrollTop = 0;
    }
    tab.focus();
    if (tab.id === "settingsNavJava") void refreshJava();
    if (tab.id === "settingsNavMods") refreshMods();
  }
  tablist.addEventListener("keydown", (event) => {
    const index = available.indexOf(event.target);
    const next = {
      ArrowUp: (index + available.length - 1) % available.length,
      ArrowDown: (index + 1) % available.length,
      Home: 0,
      End: available.length - 1,
    }[event.key];
    if (index === -1 || next === undefined) return;
    event.preventDefault();
    selectTab(available[next]);
  });
  for (const tab of available) tab.addEventListener("click", () => selectTab(tab));
  for (const button of switchers) button.addEventListener("click", () => home.showServers(button));
  form.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && !saveButton.disabled) closeWorkspace();
  });

  try {
    preferences = await invoke("get_arcade_preferences");
    home.preferences(
      preferences.theme,
      async (theme) => (await save({ theme })).theme,
      (theme) => {
        form.dataset.theme = theme;
      },
    );
    if (preferences.showIntro) mountIntro(home, save);
  } catch {
    // Account and catalog controls do not depend on stored preferences.
  }
  function openWorkspace(button, tab) {
    if (home.play.hasAttribute("aria-busy")) return;
    origin = button;
    switchers.forEach((button) => (button.disabled = home.openServer.disabled));
    const { game, showIntro } = preferences ?? {};
    if (game) {
      form.elements.width.value = game.width;
      form.elements.height.value = game.height;
      form.elements.showIntro.checked = showIntro;
      form.elements.allowPrerelease.checked = preferences.allowPrerelease;
      form.elements.fullscreen.checked = game.fullscreen;
      form.elements.autoConnect.checked = game.auto_connect;
      form.elements.launchDetached.checked = game.launch_detached;
    }
    for (const input of form.querySelectorAll("[name]:not([name=''])")) input.disabled = !game;
    resetHeap();
    resetG1();
    renderDirectory();
    status.textContent = game ? "" : t("prefs.settingsLoadError");
    home.root.inert = true;
    home.root.classList.add("workspace-open");
    form.hidden = false;
    selectTab(form.querySelector(`#settingsNav${tab}`));
  }
  function closeWorkspace() {
    javaRequest++;
    form.hidden = true;
    home.root.classList.remove("workspace-open");
    home.root.inert = false;
    origin.focus();
  }
  home.openAccountView = () => openWorkspace(home.openAccount, "Account");
  home.openAccount.removeAttribute("aria-haspopup");
  for (const [button, tab] of [
    [settingsTrigger, "Minecraft"],
    [modsTrigger, "Mods"],
  ]) {
    button.removeAttribute("aria-disabled");
    button.addEventListener("click", () => openWorkspace(button, tab));
  }
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (saveButton.disabled) return;
    if (!preferences) {
      closeWorkspace();
      return;
    }
    const invalid = [form.elements.width, form.elements.height].find(
      (input) => !input.validity.valid,
    );
    if (invalid) {
      selectTab(form.querySelector("#settingsNavMinecraft"));
      invalid.reportValidity();
      return;
    }
    const { game, showIntro } = preferences;
    const previous = {
      width: game.width,
      height: game.height,
      showIntro,
      allowPrerelease: preferences.allowPrerelease,
      fullscreen: game.fullscreen,
      autoConnect: game.auto_connect,
      launchDetached: game.launch_detached,
    };
    const change = {};
    for (const [name, value] of Object.entries(previous)) {
      const input = form.elements[name];
      const next = input.type === "checkbox" ? input.checked : input.valueAsNumber;
      if (value !== next) change[name] = next;
    }
    const saved = savedHeap();
    if (!heap.disabled && heapCustom.checked && !heapInitial.disabled) {
      const initial = heapInitial.valueAsNumber;
      const maximum = heapMaximum.valueAsNumber;
      if (saved?.initial_mib !== initial || saved?.maximum_mib !== maximum) {
        const invalidHeap = [heapInitial, heapMaximum].find((input) => !input.validity.valid);
        if (invalidHeap || initial > maximum) {
          selectTab(form.querySelector("#settingsNavJava"));
          if (invalidHeap) invalidHeap.reportValidity();
          else {
            status.textContent = t("prefs.heapInvalid");
            heapInitial.focus();
          }
          return;
        }
        change.javaMemory = {
          serverId: javaServerId,
          preference: { mode: "manual", limits: { initial_mib: initial, maximum_mib: maximum } },
        };
      }
    } else if (!heapCustom.checked && saved) {
      change.javaMemory = { serverId: javaServerId, preference: { mode: "automatic" } };
    }
    const savedProfile = savedG1();
    if (!g1Pause.disabled) {
      const pause = g1Pause.valueAsNumber;
      const reserve = g1Reserve.valueAsNumber;
      if (savedProfile?.pause_millis !== pause || savedProfile?.reserve_percent !== reserve) {
        const invalidG1 = [g1Pause, g1Reserve].find((input) => !input.validity.valid);
        if (invalidG1) {
          selectTab(form.querySelector("#settingsNavJava"));
          invalidG1.reportValidity();
          return;
        }
        change.javaG1 = {
          serverId: javaServerId,
          preference: { mode: "g1", settings: { pause_millis: pause, reserve_percent: reserve } },
        };
      }
    } else if (g1Mode.value === "automatic" && savedProfile) {
      change.javaG1 = { serverId: javaServerId, preference: { mode: "automatic" } };
    }
    if (!Object.keys(change).length) {
      closeWorkspace();
      return;
    }
    form.inert = true;
    saveButton.disabled = true;
    try {
      await save(change);
      if ("allowPrerelease" in change) clearUpdate();
      closeWorkspace();
    } catch (error) {
      status.textContent =
        typeof error === "string" ? localizeError(error) : t("prefs.settingsSaveError");
      queueMicrotask(() => saveButton.focus());
    } finally {
      form.inert = saveButton.disabled = false;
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
        document.querySelector("#account-status").textContent = t("prefs.introSaveError");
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
