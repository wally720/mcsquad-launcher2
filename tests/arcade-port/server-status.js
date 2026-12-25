import { invoke } from "@tauri-apps/api/core";
import { t } from "../../src/i18n.js";

export function mountServerStatus(
  home,
  request = (serverId) => invoke("get_server_status", { serverId }),
) {
  const status = home.root.querySelector("[data-sa-status]");
  const players = home.root.querySelector("[data-sa-players]");
  const render = home.renderServer.bind(home);
  let revision = 0;
  let current;
  let pending;

  function display(text, count = "--") {
    status.textContent = text;
    players.textContent = count;
  }

  async function refresh() {
    if (!current || pending === revision || document.hidden) return;
    const token = revision;
    pending = token;
    const result = await request(current).catch(() => null);
    if (token === revision) {
      pending = undefined;
      if (result) display(t("account.online"), `${result.online}/${result.max}`);
      else display(t("account.offline"));
    }
  }

  home.renderServer = (server) => {
    render(server);
    current = server?.id;
    revision++;
    display(t(current ? "account.checking" : "account.noServer"));
    void refresh();
  };
  setInterval(refresh, 300_000);
  document.addEventListener("visibilitychange", refresh);
}
