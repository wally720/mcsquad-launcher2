function drawPortrait(canvas, skin) {
  const ctx = canvas.getContext("2d");
  ctx.clearRect(0, 0, 16, 32);
  const part = (u, v, x, y, w, h) => ctx.drawImage(skin, u, v, w, h, x, y, w, h);
  part(8, 8, 4, 0, 8, 8);
  part(20, 20, 4, 8, 8, 12);
  part(44, 20, 0, 8, 4, 12);
  part(4, 20, 4, 20, 4, 12);
  if (skin.height === 64) {
    part(36, 52, 12, 8, 4, 12);
    part(20, 52, 8, 20, 4, 12);
    part(20, 36, 4, 8, 8, 12);
    part(44, 36, 0, 8, 4, 12);
    part(52, 52, 12, 8, 4, 12);
    part(4, 36, 4, 20, 4, 12);
    part(4, 52, 8, 20, 4, 12);
  } else {
    part(44, 20, 12, 8, 4, 12);
    part(4, 20, 8, 20, 4, 12);
  }
  part(40, 8, 4, 0, 8, 8);
}

export function mountSkin(root, fetchSkin, onPortrait) {
  const portrait = root.querySelector("[data-sa-skin]");
  const panel = root.querySelector(".sa-skin-view");
  const template = panel.querySelector("canvas");
  const motion = matchMedia("(prefers-reduced-motion: reduce)");
  let viewer,
    walk,
    current,
    request = 0;

  function sync() {
    if (!viewer) return;
    const active =
      !root.closest("[inert]") && !document.hidden && panel.clientWidth && panel.clientHeight;
    const animate = active && !motion.matches && document.hasFocus();
    const next = animate ? walk : null;
    if (viewer.animation !== next) {
      const angle = viewer.playerObject.rotation.y;
      viewer.animation = next;
      viewer.playerObject.rotation.y = angle;
    }
    viewer.renderPaused = !animate;
    if (!active) return;
    if (viewer.width !== panel.clientWidth || viewer.height !== panel.clientHeight)
      viewer.setSize(panel.clientWidth, panel.clientHeight);
    viewer.render();
  }

  function dispose() {
    panel.hidden = true;
    viewer?.dispose();
    viewer = walk = null;
    panel.replaceChildren();
  }

  new ResizeObserver(sync).observe(panel);
  const observer = new MutationObserver(sync);
  for (const element of [root, root.closest("main")]) {
    if (element) observer.observe(element, { attributeFilter: ["inert", "hidden"] });
  }
  motion.addEventListener("change", sync);
  document.addEventListener("visibilitychange", sync);
  window.addEventListener("focus", sync);
  window.addEventListener("blur", sync);
  panel.addEventListener("keydown", (event) => {
    if (!viewer || !["ArrowLeft", "ArrowRight"].includes(event.key)) return;
    event.preventDefault();
    viewer.playerObject.rotation.y += event.key === "ArrowLeft" ? -0.2 : 0.2;
    viewer.render();
  });

  return async (account) => {
    if (current === account) return;
    current = account;
    const ticket = ++request;
    dispose();
    portrait.hidden = true;
    portrait.getContext("2d").clearRect(0, 0, 16, 32);
    onPortrait(null);
    if (!account) return;
    let skin;
    try {
      const bytes = await fetchSkin(account);
      if (!bytes || ticket !== request) return;
      skin = await createImageBitmap(new Blob([new Uint8Array(bytes)], { type: "image/png" }));
      if (ticket !== request) return;
      drawPortrait(portrait, skin);
      onPortrait(portrait);
      portrait.hidden = false;
      const { SkinViewer, WalkingAnimation } = await import("skinview3d");
      if (ticket !== request) return;
      const canvas = template.cloneNode(false);
      panel.replaceChildren(canvas);
      viewer = new SkinViewer({ canvas, renderPaused: true, pixelRatio: 1.5 });
      viewer.loadSkin(skin);
      viewer.playerObject.rotation.y = -Math.PI / 6;
      walk = new WalkingAnimation();
      walk.speed = 0.65;
      viewer.controls.enableZoom = false;
      viewer.controls.addEventListener("change", () => viewer?.render());
      canvas.addEventListener(
        "webglcontextlost",
        () => {
          if (ticket !== request) return;
          dispose();
          portrait.hidden = false;
        },
        { once: true },
      );
      panel.hidden = false;
      sync();
      portrait.hidden = true;
    } catch {
      if (ticket === request) {
        dispose();
        portrait.hidden = !skin;
      }
    } finally {
      skin?.close();
    }
  };
}
