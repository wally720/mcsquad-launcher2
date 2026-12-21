export async function showAccounts(invoke) {
  const section = document.querySelector("#accounts");
  const actions = section.querySelector(".account-actions");
  const account = section.querySelector("#account");
  const forget = section.querySelector("#forget-account");
  const signIn = section.querySelector("#sign-in");
  const cancel = section.querySelector("#cancel-sign-in");
  const status = section.querySelector("#account-status");
  const controls = [signIn, account, forget];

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
    cancel.hidden = !signingIn;
    cancel.disabled = false;
    status.textContent = signingIn ? "Completa el inicio de sesión en el navegador." : "";
    let failed = false;
    try {
      await invoke(command, args);
    } catch (error) {
      failed = true;
      report(error);
    }
    cancel.hidden = true;
    try {
      await refresh();
      if (!failed) status.textContent = "";
    } catch (error) {
      if (!failed) report(error);
    }
    controls.forEach((control) => (control.disabled = false));
    forget.disabled = !account.value;
    if (signingIn && document.activeElement === document.body) signIn.focus();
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

  signIn.disabled = true;
  section.hidden = false;
  try {
    await refresh();
  } catch (error) {
    report(error);
  }
  signIn.disabled = false;
  forget.disabled = !account.value;
}
