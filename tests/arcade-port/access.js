import { setServerIcon } from "./server-icon.js";
import { t } from "../../src/i18n.js";

export function mountAccess(home) {
  const login = document.querySelector(".arcade-login");
  login.classList.add("arcade-access");
  login.querySelector("h2").textContent = t("account.signInOptions");
  login
    .querySelector("#sign-in")
    .insertAdjacentHTML(
      "afterbegin",
      '<span class="arcade-microsoft-mark" aria-hidden="true"></span>',
    );
  login.insertAdjacentHTML(
    "afterend",
    `<section class="arcade-auth-wait" aria-labelledby="arcade-auth-heading" hidden>
      <div class="arcade-auth-spinner" aria-hidden="true"></div>
      <div class="arcade-auth-content">
        <h2 id="arcade-auth-heading">${t("account.waitingMicrosoft")}</h2>
      </div>
    </section>`,
  );
  const waiting = login.nextElementSibling;
  const content = waiting.querySelector(".arcade-auth-content");
  const feedback = document.querySelector("#account-feedback");
  const accountDialog = document.querySelector("#account-dialog");
  home.signingIn = (active) => {
    const show = active && !login.hidden && !accountDialog.open;
    if (show) content.append(feedback);
    else if (feedback.parentElement === content) waiting.after(feedback);
    waiting.hidden = !show;
    login.inert = show;
    login.classList.toggle("arcade-auth-pending", show);
  };

  const dialog = home.serverDialog;
  const select = dialog.querySelector("#arcade-server");
  select.hidden = true;
  dialog.classList.add("arcade-servers");
  dialog.setAttribute("aria-labelledby", "arcade-server-title");
  dialog.insertAdjacentHTML(
    "beforeend",
    `<form method="dialog">
      <h3 id="arcade-server-title">${t("account.availableServers")}</h3>
      <div class="arcade-server-cards" role="radiogroup" aria-labelledby="arcade-server-title"></div>
      <div class="arcade-server-actions">
        <button type="submit" value="confirm">${t("account.select")}</button>
        <button type="submit" value="cancel">${t("account.cancel")}</button>
      </div>
    </form>`,
  );
  const form = dialog.querySelector("form");
  const cards = form.querySelector(".arcade-server-cards");
  const confirm = form.querySelector('[value="confirm"]');

  home.serverChoiceEvent = "arcade-confirm-server";
  let origin;
  home.showServers = (trigger) => {
    origin = trigger;
    cards.replaceChildren(
      ...Array.from(select.options)
        .filter((option) => !option.disabled)
        .map((option) => serverCard(option, option.value === select.value)),
    );
    cards.scrollTop = 0;
    dialog.returnValue = "";
    confirm.disabled = !select.value;
    dialog.showModal();
    (cards.querySelector("input:checked") ?? cards.querySelector("input"))?.focus();
  };
  home.openServer.addEventListener("click", () => home.showServers(home.openServer));
  cards.addEventListener("change", () => (confirm.disabled = false));
  dialog.addEventListener("close", () => {
    origin.focus();
    const choice = cards.querySelector("input:checked")?.value;
    if (dialog.returnValue === "confirm" && choice && choice !== select.value) {
      select.value = choice;
      select.dispatchEvent(new Event(home.serverChoiceEvent));
    }
  });
}

function serverCard(option, current) {
  const card = document.createElement("label");
  card.className = "arcade-server-card";
  const radio = document.createElement("input");
  radio.type = "radio";
  radio.name = "server";
  radio.value = option.value;
  radio.checked = current;
  radio.setAttribute("aria-label", option.textContent);

  const emblem = document.createElement("img");
  emblem.alt = "";
  setServerIcon(emblem, option.dataset.icon);
  const text = document.createElement("span");
  const title = document.createElement("strong");
  title.textContent = option.textContent;
  const detail = document.createElement("small");
  detail.textContent = option.dataset.description;
  text.append(title, detail);
  card.append(radio, emblem, text);
  return card;
}
