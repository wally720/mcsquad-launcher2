export function mountAccess(home) {
  const login = document.querySelector(".arcade-login");
  login.classList.add("arcade-access");
  login.querySelector("h2").textContent = "Opciones de Inicio de Sesión";
  login
    .querySelector("#sign-in")
    .insertAdjacentHTML(
      "afterbegin",
      '<span class="arcade-microsoft-mark" aria-hidden="true"></span>',
    );

  const dialog = home.serverDialog;
  const select = dialog.querySelector("#arcade-server");
  const form = dialog.querySelector("form");
  const close = form.querySelector('button[type="submit"]');
  const title = document.createElement("h3");
  title.id = "arcade-server-title";
  title.textContent = "Servidores disponibles";
  form.prepend(title);
  dialog.removeAttribute("aria-label");
  dialog.setAttribute("aria-labelledby", title.id);
  close.textContent = "Cancelar";
  close.value = "cancel";
  const confirm = document.createElement("button");
  confirm.type = "submit";
  confirm.value = "confirm";
  confirm.textContent = "Confirmar";
  form.append(confirm);

  home.serverChoiceEvent = "arcade-confirm-server";
  let initialChoice;
  home.openServer.addEventListener(
    "click",
    () => {
      initialChoice = select.value;
      dialog.returnValue = "";
      confirm.disabled = !select.value;
    },
    { capture: true },
  );
  select.addEventListener("change", () => {
    confirm.disabled = !select.value;
  });
  dialog.addEventListener("close", () => {
    if (dialog.returnValue !== "confirm") {
      select.value = initialChoice;
    } else if (select.value && select.value !== initialChoice) {
      select.dispatchEvent(new Event(home.serverChoiceEvent));
    }
  });
}
