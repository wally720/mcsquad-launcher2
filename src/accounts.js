export async function showAccounts(invoke, server) {
  const section = document.querySelector("#accounts");
  const arcade = section.querySelector(".arcade");
  const themeButton = section.querySelector("#open-theme");
  const themeDialog = section.querySelector("#theme-dialog");
  const theme = section.querySelector("#arcade-theme");
  const actions = section.querySelector(".account-actions");
  const account = section.querySelector("#account");
  const forget = section.querySelector("#forget-account");
  const play = section.querySelector("#play");
  const signIn = section.querySelector("#sign-in");
  const cancel = section.querySelector("#cancel-sign-in");
  const status = section.querySelector("#account-status");
  const controls = [signIn, account, forget, play];

  if (server) {
    const description = section.querySelector("#arcade-game-description");
    const versions = section.querySelector("#arcade-game-versions");
    const display = (value) => value.trim() || "No disponible";
    section.querySelector("#arcade-game-title").textContent = display(server.name);
    section.querySelector("#arcade-game-unavailable").hidden = true;
    description.textContent = display(server.description);
    versions.textContent = `Minecraft: ${display(server.minecraftVersion)} · Pack: ${display(server.version)}`;
    description.hidden = versions.hidden = false;
  }

  function unlock() {
    controls.forEach((control) => (control.disabled = false));
    const hasActiveAccount = !actions.hidden && Boolean(account.value);
    arcade.hidden = actions.hidden;
    play.disabled = !hasActiveAccount || !server;
    forget.disabled = !hasActiveAccount;
  }

  themeButton.addEventListener("click", () => themeDialog.showModal());
  theme.addEventListener("change", () => {
    arcade.dataset.theme = theme.value;
  });

  async function refresh() {
    try {
      const { profiles, selected } = await invoke("list_accounts");
      const placeholder = new Option("Selecciona una cuenta", "");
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
    status.textContent = typeof error === "string" ? error : "No se pudo completar la operación.";
  }

  async function run(command, args) {
    controls.forEach((control) => (control.disabled = true));
    const signingIn = command === "sign_in_microsoft";
    const playing = command === "launch_game";
    cancel.hidden = !signingIn;
    cancel.disabled = false;
    status.textContent = signingIn
      ? "Completa el inicio de sesión en el navegador."
      : playing
        ? "Preparando o ejecutando Minecraft…"
        : "";
    let failed = false;
    let detached = false;
    try {
      detached = await invoke(command, args);
    } catch (error) {
      failed = true;
      report(error);
    }
    cancel.hidden = true;
    try {
      await refresh();
      if (!failed) {
        status.textContent = playing
          ? detached
            ? "Minecraft se inició."
            : "Minecraft se cerró."
          : "";
      }
    } catch (error) {
      if (!failed) report(error);
    }
    unlock();
    if (playing && !play.disabled && document.activeElement === document.body) play.focus();
    if (signingIn && document.activeElement === document.body) {
      (arcade.hidden ? signIn : play.disabled ? account : play).focus();
    }
    if (command === "forget_account" && arcade.hidden && document.activeElement === document.body) {
      signIn.focus();
    }
  }

  signIn.addEventListener("click", () => run("sign_in_microsoft"));
  cancel.addEventListener("click", async () => {
    cancel.disabled = true;
    try {
      await invoke("cancel_account_operation");
    } catch (error) {
      report(error);
      cancel.disabled = false;
    }
  });
  account.addEventListener("change", () => run("select_account", { account: account.value }));
  forget.addEventListener("click", () => run("forget_account", { account: account.value }));
  play.addEventListener("click", () => run("launch_game"));

  signIn.disabled = true;
  section.hidden = false;
  try {
    await refresh();
  } catch (error) {
    report(error);
  }
  unlock();
}
