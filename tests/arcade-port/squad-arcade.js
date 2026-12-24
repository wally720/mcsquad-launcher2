import * as anime from "animejs";
import { localize, t } from "../../src/i18n.js";
import fixture from "../arcade-visual-fixture.txt?raw";
import { setServerIcon } from "./server-icon.js";
import { mountLaunchProgress } from "./launch-progress.js";

const backgrounds = Object.values(
  import.meta.glob("./assets/images/backgrounds/*.jpg", {
    eager: true,
    query: "?url",
    import: "default",
  }),
);
const background = backgrounds[Math.floor(Math.random() * backgrounds.length)];
document.body.style.setProperty("--arcade-background", `url("${background}")`);

localize(document);
const root = document.querySelector("[data-squad-arcade]");
const motionPreference = window.matchMedia("(prefers-reduced-motion: reduce)");
const activeAnimations = new Map();
let reducedMotion = motionPreference.matches;
const themes = {
  overworld: "Overworld Daybreak",
  creeper: "Creeper Circuit",
  nether: "Nether Forge",
  ender: "Ender Rift",
};
const get = (selector) => root.querySelector(selector);
const getAll = (selector) => Array.from(root.querySelectorAll(selector));
const playButton = get("[data-sa-play]");
const playReadyDetail = get("[data-sa-play-ready-detail]");
const liveRegion = get("[data-sa-live]");
const themeDialog = get("[data-sa-theme-dialog]");
let saveTheme;
let savingTheme = false;
let onThemeChanged;
const themeTrigger = get("[data-sa-theme-trigger]");
const versionLabel = get("[data-sa-version]");
function stopAnimation(name) {
  const animation = activeAnimations.get(name);
  if (animation != null) {
    animation.cancel();
    activeAnimations.delete(name);
  }
}

function rememberAnimation(name, animation) {
  activeAnimations.set(name, animation);
  return animation;
}

function animateOnce(name, targets, parameters) {
  if (reducedMotion) {
    return null;
  }
  stopAnimation(name);
  let animation;
  const onComplete = parameters.onComplete;
  animation = anime.animate(targets, {
    ...parameters,
    onComplete: () => {
      if (activeAnimations.get(name) === animation) {
        activeAnimations.delete(name);
      }
      onComplete?.();
    },
  });
  return rememberAnimation(name, animation);
}

function createSequence(name, parameters = {}) {
  if (reducedMotion) {
    return null;
  }
  stopAnimation(name);
  let timeline;
  timeline = anime.createTimeline({
    ...parameters,
    onComplete: () => {
      if (activeAnimations.get(name) === timeline) {
        activeAnimations.delete(name);
      }
    },
  });
  return rememberAnimation(name, timeline);
}

function runEntrance() {
  const timeline = createSequence("entrance", { defaults: { ease: "out(4)" } });
  if (timeline == null) {
    return;
  }
  timeline
    .add(get(".sa-marquee"), { opacity: [0, 1], y: [-58, 0], duration: 430 }, 0)
    .add(
      getAll(".sa-brand, .sa-marquee nav button, .sa-theme-trigger"),
      { opacity: [0, 1], y: [-18, 0], scale: [0.72, 1], delay: anime.stagger(42), duration: 360 },
      90,
    )
    .add(
      get(".sa-cartridge"),
      { opacity: [0, 1], y: [-42, 0], scale: [0.9, 1], rotate: [-1.5, 0], duration: 520 },
      150,
    )
    .add(
      get(".sa-server-icon-stage"),
      { opacity: [0, 1], scale: [0.28, 1.08, 1], rotate: [-14, 3, 0], duration: 560 },
      270,
    )
    .add(get(".sa-server-copy"), { opacity: [0, 1], x: [-26, 0], duration: 390 }, 330)
    .add(get(".sa-player"), { opacity: [0, 1], x: [45, 0], scale: [0.88, 1], duration: 470 }, 260)
    .add(
      playButton,
      { opacity: [0, 1], y: [38, 0], scale: [0.78, 1], delay: anime.stagger(85), duration: 480 },
      420,
    )
    .add(get(".sa-footer"), { opacity: [0, 1], y: [24, 0], duration: 320 }, 560);
}
function runThemePulse() {
  animateOnce("themePulse", get(".sa-theme-pulse"), {
    opacity: [0, 0.58, 0],
    scale: [0.72, 1.12],
    duration: 520,
    ease: "out(3)",
  });
  animateOnce("themeFrame", get(".sa-cartridge"), {
    scale: [0.985, 1.008, 1],
    duration: 460,
    ease: "out(4)",
  });
}
function runPlayImpact() {
  const timeline = createSequence("playImpact", { defaults: { ease: "out(6)" } });
  if (timeline == null) {
    return;
  }
  timeline
    .add(playButton, { scale: [1, 0.9, 1.035, 1], y: [0, 7, -2, 0], duration: 360 }, 0)
    .add(
      get(".sa-play-shockwave"),
      { opacity: [0, 0.9, 0], scale: [0.75, 1.22], duration: 390 },
      20,
    )
    .add(get(".sa-play-icon"), { x: [0, 13, -2, 0], scale: [1, 1.45, 1], duration: 330 }, 25);
}
function setText(selector, value, fallback = "--") {
  const element = get(selector);
  if (element != null) {
    element.textContent = value == null || value === "" ? fallback : value;
  }
}

function announce(message) {
  if (liveRegion != null) {
    liveRegion.textContent = message;
  }
}

function syncThemeControls(theme) {
  getAll("[data-sa-theme]").forEach((option) => {
    option.setAttribute("aria-checked", String(option.dataset.saTheme === theme));
  });
  themeTrigger.setAttribute("aria-label", t("theme.current", { theme: themes[theme] }));
}

function applyTheme(theme, notify = true) {
  const sanitizedTheme = Object.prototype.hasOwnProperty.call(themes, theme) ? theme : "overworld";
  const changed = root.dataset.theme !== sanitizedTheme;
  root.dataset.theme = sanitizedTheme;
  onThemeChanged?.(sanitizedTheme);
  syncThemeControls(sanitizedTheme);
  if (changed && notify) {
    runThemePulse();
  }
  if (notify) {
    announce(t("theme.applied", { theme: themes[sanitizedTheme] }));
  }
}
const scenario = new URLSearchParams(location.search).get("state");
const signedOut = scenario === "signed-out";
const [name, description] = fixture.split(/\r?\n/);
const server =
  scenario === "unavailable"
    ? null
    : {
        id: "AxiosMC-1.21.1",
        name,
        description,
        minecraftVersion: "1.21.1",
        version: "5.1",
      };

function render() {
  document.title += ` · ${t(reducedMotion ? "home.reducedMotion" : "home.normalMotion")}`;
  versionLabel.textContent = "QA";
  setText("[data-sa-server-id]", server?.id, t("home.noSelection"));
  setText("[data-sa-server-name]", server?.name.replace(/^AxiosMC/, "AXIOSMC"), t("home.noServer"));
  setText("[data-sa-server-description]", server?.description, t("home.choose"));
  setText("[data-sa-minecraft-version]", server?.minecraftVersion);
  setText("[data-sa-pack-version]", server?.version);
  setText("[data-sa-status]", t(server ? "home.online" : "home.noServer"));
  setText("[data-sa-players]", server ? "0/20" : null);
  setText("[data-sa-account-name]", signedOut ? null : "ArcadeQA", t("home.noAccount"));
  playButton.disabled = signedOut || !server;
  playReadyDetail.textContent = t(playButton.disabled ? "home.waitServer" : "home.ready");
  document.querySelector("#signed-out").hidden = !signedOut;
  root.hidden = signedOut;
}

themeTrigger.addEventListener("click", () => {
  themeDialog.showModal();
  get(`[data-sa-theme='${root.dataset.theme}']`)?.focus();
});
getAll("[data-sa-theme]").forEach((option) => {
  option.addEventListener("click", async () => {
    const theme = option.dataset.saTheme;
    if (!saveTheme) {
      applyTheme(theme);
      return;
    }
    if (savingTheme || root.dataset.theme === theme) return;
    savingTheme = true;
    try {
      applyTheme(await saveTheme(theme));
    } catch {
      announce(t("theme.failed"));
    } finally {
      savingTheme = false;
    }
  });
});
getAll("[data-sa-theme-close]").forEach((button) => {
  button.addEventListener("click", () => {
    themeDialog.close();
    themeTrigger.focus();
  });
});
themeDialog.addEventListener("click", (event) => {
  if (event.target === themeDialog) {
    themeDialog.close();
    themeTrigger.focus();
  }
});
themeDialog.addEventListener("close", () => themeTrigger.focus());

// No external navigation, session, or game launch in the isolated build.
root
  .querySelectorAll("a")
  .forEach((link) => link.addEventListener("click", (event) => event.preventDefault()));
motionPreference.addEventListener("change", (event) => {
  reducedMotion = event.matches;
  if (reducedMotion) {
    activeAnimations.forEach((animation) => animation.complete(true));
    activeAnimations.clear();
  }
});
applyTheme("overworld", false);
if (import.meta.env.MODE === "arcade-ipc") {
  const { mountIpcHome } = await import("./ipc.js");
  let cancelLaunch;
  const launchProgress = mountLaunchProgress(root, () => cancelLaunch?.() ?? false);
  await mountIpcHome({
    root,
    play: playButton,
    preferences(theme, save, onTheme) {
      onThemeChanged = onTheme;
      applyTheme(theme, false);
      saveTheme = save;
    },
    renderServer(server) {
      setServerIcon(get("[data-sa-server-icon]"), server?.icon);
      setText("[data-sa-server-id]", server?.id, t("home.noSelection"));
      setText("[data-sa-server-name]", server?.name, t("home.noServer"));
      setText("[data-sa-server-description]", server?.description, t("home.choose"));
      setText("[data-sa-minecraft-version]", server?.minecraftVersion);
      setText("[data-sa-pack-version]", server?.version);
      setText("[data-sa-status]", t(server ? "home.unchecked" : "home.noServer"));
      setText("[data-sa-players]", null);
      playReadyDetail.textContent = t(server ? "home.ready" : "home.waitServer");
      this.renderModules?.(server);
    },
    renderAccount(name) {
      setText("[data-sa-account-name]", name, t("home.noAccount"));
    },
    showLaunchProgress: launchProgress.update,
    bindLaunchCancellation(callback) {
      cancelLaunch = callback;
    },
    launching(active) {
      launchProgress.setActive(active);
      if (active) runPlayImpact();
    },
  });
  versionLabel.textContent = "QA";
  const observer = new MutationObserver(() => {
    if (!root.hidden) {
      observer.disconnect();
      runEntrance();
    }
  });
  observer.observe(root, { attributeFilter: ["hidden"] });
} else {
  playButton.addEventListener("click", () => {
    runPlayImpact();
    announce(t("home.simulated"));
  });
  render();
  if (!signedOut) runEntrance();
}
