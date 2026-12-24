import { t, localizeError } from "./i18n.js";

export async function showAccounts(invoke, { server, servers }, home) {
  const section = document.querySelector("#accounts");
  const arcade = home?.root ?? section.querySelector(".arcade");
  const themeButton = section.querySelector("#open-theme");
  const themeDialog = section.querySelector("#theme-dialog");
  const theme = section.querySelector("#arcade-theme");
  const actions = section.querySelector(".account-actions");
  const account = section.querySelector("#account");
  const forget = section.querySelector("#forget-account");
  const play = home?.play ?? section.querySelector("#play");
  const signIn = section.querySelector("#sign-in");
  const login = section.querySelector(".arcade-login");
  const openAccount = home?.openAccount ?? section.querySelector("#open-account");
  const openSavedAccounts = section.querySelector("#open-saved-accounts");
  const accountDialog = section.querySelector("#account-dialog");
  const closeAccount = section.querySelector("#close-account-dialog");
  const addAccount = section.querySelector("#add-account");
  const feedback = section.querySelector("#account-feedback");
  const cancel = section.querySelector("#cancel-sign-in");
  const status = section.querySelector("#account-status");
  cancel.setAttribute("aria-describedby", status.id);
  const serverSelect = section.querySelector("#arcade-server");
  const controls = [signIn, addAccount, closeAccount, account, forget, play, serverSelect];
  if (home) controls.push(openAccount, home.openServer);
  if (home?.manageAccounts) controls.push(home.manageAccounts);
  if (home?.addMicrosoftAccount) controls.push(home.addMicrosoftAccount);

  const display = (value) => value.trim() || t("account.notAvailable");
  function renderServer() {
    serverSelect.value = server?.id ?? "";
    if (home) {
      home.renderServer(server);
      return;
    }
    const description = section.querySelector("#arcade-game-description");
    const versions = section.querySelector("#arcade-game-versions");
    section.querySelector("#arcade-server-id").textContent = server?.id ?? "";
    section.querySelector("#arcade-game-state").hidden = !server;
    section.querySelector("#arcade-game-title").textContent = server
      ? display(server.name)
      : t("account.serverUnavailable");
    section.querySelector("#arcade-game-unavailable").hidden = Boolean(server);
    description.textContent = server ? display(server.description) : "";
    versions.textContent = server
      ? `Minecraft: ${display(server.minecraftVersion)} · Pack: ${display(server.version)}`
      : "";
    description.hidden = versions.hidden = !server;
  }
  const placeholder = new Option(t("account.selectServer"), "");
  placeholder.disabled = true;
  serverSelect.replaceChildren(
    placeholder,
    ...servers.map(({ id, name, description, icon }) => {
      const option = new Option(name.trim() || id, id);
      option.dataset.description = description ?? "";
      if (icon) option.dataset.icon = icon;
      return option;
    }),
  );
  renderServer();

  function unlock() {
    controls.forEach((control) => (control.disabled = false));
    const hasActiveAccount = !actions.hidden && Boolean(account.value);
    arcade.hidden = !hasActiveAccount;
    login.hidden = hasActiveAccount;
    openSavedAccounts.hidden = actions.hidden;
    const name = hasActiveAccount ? account.selectedOptions[0].textContent : "";
    if (home) home.renderAccount(name);
    else section.querySelector("#arcade-player-name").textContent = name;
    play.disabled = !hasActiveAccount || !server;
    forget.disabled = !hasActiveAccount;
    serverSelect.disabled = !servers.length;
    if (home) home.openServer.disabled = serverSelect.disabled;
  }

  themeButton?.addEventListener("click", () => themeDialog.showModal());
  theme?.addEventListener("change", () => {
    arcade.dataset.theme = theme.value;
  });

  let accountOrigin;
  function openAccountDialog(event) {
    accountOrigin = event.currentTarget;
    accountDialog.querySelector("form").append(feedback);
    accountDialog.showModal();
    (actions.hidden ? addAccount : account).focus();
  }
  openAccount.addEventListener("click", home?.openAccountView ?? openAccountDialog);
  openSavedAccounts.addEventListener("click", openAccountDialog);
  home?.manageAccounts?.addEventListener("click", openAccountDialog);
  home?.addMicrosoftAccount?.addEventListener("click", (event) => {
    openAccountDialog(event);
    addAccount.click();
  });
  accountDialog.addEventListener("cancel", (event) => {
    if (closeAccount.disabled) event.preventDefault();
  });
  accountDialog.addEventListener("close", () => {
    accountDialog.before(feedback);
    (arcade.hidden
      ? openSavedAccounts.hidden
        ? signIn
        : openSavedAccounts
      : accountOrigin
    ).focus();
  });

  async function refresh() {
    try {
      const { profiles, selected } = await invoke("list_accounts");
      const placeholder = new Option(t("account.selectAccount"), "");
      placeholder.disabled = true;
      account.replaceChildren(
        placeholder,
        ...Object.values(profiles).map(({ id, name }) => new Option(name, id)),
      );
      account.value = selected ?? "";
      actions.hidden = account.options.length === 1;
    } catch (error) {
      actions.hidden = true;
      throw error;
    }
  }

  function report(error) {
    status.textContent =
      typeof error === "string" ? localizeError(error) : t("account.operationFailed");
  }

  let signInAttempt;
  async function run(command, args) {
    controls.forEach((control) => (control.disabled = true));
    const signingIn = command === "sign_in_microsoft";
    const playing = command === "launch_game";
    if (signingIn) {
      signInAttempt = {};
      home?.signingIn?.(true);
    }
    if (playing) home?.launching(true);
    cancel.hidden = !signingIn;
    cancel.removeAttribute("aria-disabled");
    status.textContent = signingIn
      ? t("account.completeSignIn")
      : playing
        ? t("account.preparingOrRunning")
        : "";
    if (signingIn) cancel.focus();
    let failed = false;
    let detached = false;
    try {
      detached = await invoke(command, args);
    } catch (error) {
      failed = true;
      report(error);
    }
    cancel.hidden = true;
    if (signingIn) {
      signInAttempt = undefined;
      home?.signingIn?.(false);
    }
    try {
      await refresh();
      if (!failed) {
        status.textContent = playing
          ? detached
            ? t("account.minecraftStarted")
            : t("account.minecraftClosed")
          : "";
      }
    } catch (error) {
      if (!failed) report(error);
    }
    if (playing) home?.launching(false);
    unlock();
    if (accountDialog.open) {
      if (actions.hidden) accountDialog.close();
      else if (signingIn) addAccount.focus();
      else account.focus();
      return;
    }
    if (playing && !play.disabled && document.activeElement === document.body) play.focus();
    if (signingIn && document.activeElement === document.body) {
      (arcade.hidden ? signIn : play.disabled ? openAccount : play).focus();
    }
    if (command === "forget_account" && arcade.hidden && document.activeElement === document.body) {
      signIn.focus();
    }
  }

  signIn.addEventListener("click", () => run("sign_in_microsoft"));
  addAccount.addEventListener("click", () => run("sign_in_microsoft"));
  async function cancelSignIn() {
    const attempt = signInAttempt;
    if (!attempt || cancel.getAttribute("aria-disabled") === "true") return;
    cancel.setAttribute("aria-disabled", "true");
    status.textContent = t("account.cancellingSignIn");
    try {
      await invoke("cancel_account_operation");
    } catch (error) {
      if (signInAttempt !== attempt) return;
      report(error);
      cancel.removeAttribute("aria-disabled");
    }
  }
  cancel.addEventListener("click", cancelSignIn);
  feedback.addEventListener("keydown", (event) => {
    if (event.key !== "Escape" || !signInAttempt) return;
    event.preventDefault();
    void cancelSignIn();
  });
  account.addEventListener("change", () => run("select_account", { account: account.value }));
  serverSelect.addEventListener(home?.serverChoiceEvent ?? "change", async () => {
    const id = serverSelect.value;
    const restoreFocus =
      document.activeElement === serverSelect || document.activeElement === home?.openServer;
    controls.forEach((control) => (control.disabled = true));
    status.textContent = "";
    try {
      server = await invoke("select_server", { id });
      status.textContent = t("account.serverSelected", { name: display(server.name) });
    } catch (error) {
      report(error);
    } finally {
      renderServer();
      unlock();
      if (restoreFocus && document.activeElement === document.body) {
        (home && !home.serverDialog.open ? home.openServer : serverSelect).focus();
      }
    }
  });
  forget.addEventListener("click", () => run("forget_account", { account: account.value }));
  play.addEventListener("click", () => {
    if (!play.disabled) void run("launch_game");
  });

  signIn.disabled = true;
  section.hidden = false;
  try {
    await refresh();
  } catch (error) {
    report(error);
  }
  unlock();
}
