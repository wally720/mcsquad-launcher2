import { invoke, isTauri } from "@tauri-apps/api/core";
import * as shell from "./locales/shell.js";
import * as accounts from "./locales/accounts.js";
import * as preferences from "./locales/preferences.js";
import { errors } from "./locales/errors.js";

export function languageFor(locale) {
  return /^en(?:[-_]|$)/i.test(locale) ? "en" : "es";
}

const native = isTauri() ? await invoke("launcher_language").catch(() => null) : null;
export const language = languageFor(native ?? navigator.language);
const messages = {
  __proto__: null,
  ...shell.es,
  ...accounts.es,
  ...preferences.es,
  ...(language === "en" && { ...shell.en, ...accounts.en, ...preferences.en }),
  ...shell.custom,
};

export function t(key, values = {}) {
  const text = messages[key] ?? key;
  return text.replace(/\{(\w+)\}/g, (token, name) => values[name] ?? token);
}

export function localizeError(error) {
  return language === "en" && Object.hasOwn(errors, error) ? errors[error] : error;
}

export function localize(root) {
  for (const node of root.querySelectorAll("[data-i18n]")) node.textContent = t(node.dataset.i18n);
  for (const node of root.querySelectorAll("[data-i18n-label]"))
    node.setAttribute("aria-label", t(node.dataset.i18nLabel));
  for (const node of root.querySelectorAll("[data-i18n-alt]")) node.alt = t(node.dataset.i18nAlt);
}

document.documentElement.lang = language;
for (const key of Object.keys(shell.es)) {
  if (key.startsWith("badge."))
    document.documentElement.style.setProperty(
      `--${key.replace(".", "-")}`,
      JSON.stringify(t(key)),
    );
}
