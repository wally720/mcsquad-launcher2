const { app, BrowserWindow } = require("electron");
const fs = require("node:fs");
const path = require("node:path");
const [source, destination] = process.argv.slice(2);
if (!source || !destination)
  throw new Error("Pass the clean Electron reference directory and output directory.");
const output = path.resolve(destination);
fs.mkdirSync(output, { recursive: true });
const scratch = path.resolve(__dirname, "../src-tauri/target");
fs.mkdirSync(scratch, { recursive: true });
const root = fs.mkdtempSync(path.join(scratch, "arcade-legacy-profile-"));
app.setPath("userData", root);
app.setPath("temp", root);
process.env.APPDATA = root;
process.env.HTTPS_PROXY = "http://127.0.0.1:9";
process.env.ELECTRON_IS_DEV = "1";
app.commandLine.appendSwitch("proxy-server", "http://127.0.0.1:9");
const repo = path.resolve(__dirname, "..");
const distro = JSON.parse(
  fs.readFileSync(path.join(repo, "docs/fixtures/distribution-v1.0.116.sanitized.json")),
);
const [name, description] = fs
  .readFileSync(path.join(repo, "tests/arcade-visual-fixture.txt"), "utf8")
  .trim()
  .split(/\r?\n/);
Object.assign(distro.servers[0], { id: "AxiosMC-1.21.1", name, description });
fs.writeFileSync(path.join(root, "distribution.json"), JSON.stringify(distro));
const uuid = "b3a37f0bbcf040748735545b92c062c4";
const expires = Date.now() + 86400000;
fs.writeFileSync(
  path.join(root, "config.json"),
  JSON.stringify({
    settings: { launcher: { showIntro: false, theme: "overworld" } },
    selectedServer: distro.servers[0].id,
    selectedAccount: uuid,
    authenticationDatabase: {
      [uuid]: {
        uuid,
        displayName: "ArcadeQA",
        username: "ArcadeQA",
        type: "microsoft",
        accessToken: "synthetic",
        expiresAt: expires,
        microsoft: { access_token: "synthetic", refresh_token: "synthetic", expires_at: expires },
      },
    },
  }),
);
require(path.resolve(source, "index.js"));
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
app
  .whenReady()
  .then(async () => {
    const win = BrowserWindow.getAllWindows()[0];
    win.setContentSize(980, 551);
    win.show();
    await delay(6500);
    const wc = win.webContents;
    wc.debugger.attach("1.3");
    const evalJS = (js) => wc.executeJavaScript(js);
    await evalJS(
      "document.body.style.backgroundImage = \"url('assets/images/backgrounds/0.jpg')\"",
    );
    for (const motion of ["no-preference", "reduce"]) {
      await wc.debugger.sendCommand("Emulation.setEmulatedMedia", {
        features: [{ name: "prefers-reduced-motion", value: motion }],
      });
      await delay(500);
      const metrics = await evalJS(`(() => {
      const box = s => { const {x,y,width,height} = document.querySelector(s).getBoundingClientRect(); return [x,y,width,height]; };
      return {viewport: [innerWidth,innerHeight,devicePixelRatio], marquee: box(".sa-marquee"), game: box(".sa-cartridge"), player: box(".sa-player"), play: box(".sa-play"), footer: box(".sa-footer"), title: document.querySelector("[data-sa-server-name]").textContent, description: document.querySelector("[data-sa-server-description]").textContent, playerName: document.querySelector("[data-sa-account-name]").textContent};
    })()`);
      if (
        metrics.title.toLowerCase() !== name.toLowerCase() ||
        metrics.description !== description ||
        metrics.playerName !== "ArcadeQA" ||
        metrics.play[2] !== 936 ||
        metrics.viewport.join() !== "980,552,1.25"
      )
        throw new Error(JSON.stringify(metrics));
      const shot = await wc.debugger.sendCommand("Page.captureScreenshot", { format: "png" });
      fs.writeFileSync(
        path.join(output, `electron-${motion}.png`),
        Buffer.from(shot.data, "base64"),
      );
      fs.writeFileSync(
        path.join(output, `electron-${motion}.json`),
        JSON.stringify(metrics, null, 2),
      );
    }
    app.quit();
  })
  .catch((e) => {
    console.error(e);
    app.exit(1);
  });
