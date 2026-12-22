import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:net";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const [, , destination, suffix = ""] = process.argv;
assert(destination && process.env.LOCALAPPDATA, "Pass an output directory on Windows");
assert(/^(?:-[a-z0-9-]+)?$/.test(suffix), "Invalid QA profile suffix");
const output = resolve(destination);
const profile = join(process.env.LOCALAPPDATA, `com.mcsquad.arcade-visual-qa${suffix}`);
const endpoint = "http://127.0.0.1:8451/json/list";
assert(!(await fetch(endpoint).catch(() => null)), "QA debug port already in use");
await mkdir(profile);
await mkdir(join(profile, "catalog"));
await mkdir(output, { recursive: true });
const distro = JSON.parse(await readFile("docs/fixtures/distribution-v1.0.116.sanitized.json"));
const [name, description] = (await readFile("tests/arcade-visual-fixture.txt", "utf8"))
  .trim()
  .split(/\r?\n/);
Object.assign(distro.servers[0], { id: "AxiosMC-1.21.1", name, description });
await writeFile(join(profile, "catalog/distribution.json"), JSON.stringify(distro));
const id = "b3a37f0bbcf040748735545b92c062c4";
const registry = join(profile, "accounts-c758efe5-f006-4e45-9d7c-ace227457a97.json");
const connections = new Set();
const proxy = createServer((client) => {
  connections.add(client);
  client.on("error", () => {});
  client.on("close", () => connections.delete(client));
});
await new Promise((done) => proxy.listen(0, "127.0.0.1", done));
const proxyUrl = `http://127.0.0.1:${proxy.address().port}`;

async function until(probe, description) {
  for (let i = 0; i < 160; i++) {
    const result = await probe();
    if (result) return result;
    await delay(60);
  }
  throw new Error(`Timed out: ${description}`);
}

async function captureSuite(state) {
  await writeFile(
    join(profile, "settings.toml"),
    `[game]\nauto_connect = false\n[launcher]\nshow_intro = ${state === "intro"}\n`,
  );
  await writeFile(
    registry,
    JSON.stringify(
      state === "ready"
        ? { profiles: { [id]: { id, name: "ArcadeQA" } }, selected: id }
        : { profiles: {} },
    ),
  );
  const app = spawn(
    resolve("src-tauri/target/debug/mcsquad-arcade-visual-qa.exe"),
    state === "fatal" ? ["--preview-startup-error"] : [],
    {
      env: {
        ...process.env,
        HTTPS_PROXY: state === "ready" ? proxyUrl : "http://127.0.0.1:9",
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:
          "--remote-debugging-port=8451 --force-prefers-reduced-motion",
      },
      stdio: "ignore",
    },
  );
  const exit = new Promise((done) => app.once("close", done));
  let socket;
  let requestId = 0;
  let rejectProxy;

  function request(method, params) {
    const request = ++requestId;
    return new Promise((done, fail) => {
      const response = ({ data }) => {
        const message = JSON.parse(data);
        if (message.id !== request) return;
        clearTimeout(timer);
        socket.removeEventListener("message", response);
        if (message.error || message.result.exceptionDetails) {
          fail(new Error(`CDP failed: ${method}`));
        } else {
          done(message.result);
        }
      };
      const timer = setTimeout(() => fail(new Error(`CDP timeout: ${method}`)), 3000);
      socket.addEventListener("message", response);
      socket.send(JSON.stringify({ id: request, method, params }));
    });
  }
  const evaluate = async (expression) =>
    (await request("Runtime.evaluate", { expression, returnByValue: true })).result.value;
  const click = (selector) =>
    evaluate(`document.querySelector(${JSON.stringify(selector)}).click()`);
  async function capture(screen, selector) {
    const target = JSON.stringify(selector);
    await until(() => evaluate(`document.querySelector(${target})?.checkVisibility()`), screen);
    const metrics = await evaluate(`(() => {
      const pick = (value) => document.querySelector(value);
      const box = (value) => {
        const {x,y,width,height} = pick(value).getBoundingClientRect();
        return [x,y,width,height];
      };
      const result = {
        viewport: [innerWidth,innerHeight,devicePixelRatio],
        scroll: [document.documentElement.scrollWidth, document.documentElement.scrollHeight],
        surface: box(${target}),
        frame: box(".arcade-frame"),
        surfaceScroll: pick(${target}).scrollTop,
      };
      if (${JSON.stringify(screen)} === "ready") {
        for (const key of ["marquee","game","player","play","footer"]) {
          result[key] = box(".sa-" + (key === "game" ? "cartridge" : key));
        }
        result.title = pick("[data-sa-server-name]").textContent;
        result.description = pick("[data-sa-server-description]").textContent;
        result.playerName = pick("[data-sa-account-name]").textContent;
      }
      return result;
    })()`);
    assert.deepEqual(metrics.viewport, [980, 552, 1.25]);
    assert.deepEqual(metrics.scroll, metrics.viewport.slice(0, 2), `${screen}: document overflow`);
    if (screen === "startup") {
      assert.equal(
        metrics.surface[1],
        metrics.frame[1] + metrics.frame[3],
        "Loading panel must meet the frame",
      );
    }
    if (screen === "mods") assert.equal(metrics.surfaceScroll, 0, "Mods must open at the top");
    if (screen === "ready") {
      assert.equal(metrics.title.toLowerCase(), name.toLowerCase());
      assert.equal(metrics.description, description);
      assert.equal(metrics.playerName, "ArcadeQA");
    }
    const { data } = await request("Page.captureScreenshot", { format: "png" });
    const base = join(output, `webview-${screen}`);
    await writeFile(`${base}.json`, JSON.stringify(metrics, null, 2));
    await writeFile(`${base}.png`, Buffer.from(data, "base64"));
    console.log(`PASS WebView2 ${screen}: ${metrics.surface.join(", ")}`);
  }

  try {
    const page = await until(async () => {
      const targets = await fetch(endpoint)
        .then((r) => r.json())
        .catch(() => []);
      return targets.find(
        (target) => target.type === "page" && target.url.includes("tauri.localhost"),
      );
    }, "WebView2 page");
    assert.equal(new URL(page.webSocketDebuggerUrl).hostname, "127.0.0.1");
    socket = new WebSocket(page.webSocketDebuggerUrl);
    await new Promise((done, fail) => {
      socket.addEventListener("open", done, { once: true });
      socket.addEventListener("error", fail, { once: true });
    });
    if (state === "ready") {
      await capture("startup", "#startupSurface[aria-busy=true]");
      rejectProxy = setInterval(() => connections.forEach((client) => client.destroy()), 50);
      await capture("ready", ".squad-arcade");
      for (const [screen, trigger, modal] of [
        ["server", "[data-sa-select-server]", '[aria-labelledby="arcade-server-title"]'],
        ["account", "[data-sa-open=account]", "#account-dialog"],
        ["settings", "nav [data-sa-open=settings]", "#arcade-preferences"],
        ["mods", "nav [data-sa-open=mods]", "#arcade-mods"],
      ]) {
        await click(trigger);
        await capture(screen, `${modal}[open]`);
        await evaluate(`document.querySelector(${JSON.stringify(modal)}).close()`);
        await delay(80);
      }
    } else if (state === "intro") {
      await capture("intro", "#welcomeContainer[data-final]:has([data-sai-continue]:enabled)");
    } else {
      await capture(state, state === "fatal" ? ".startup-error" : ".arcade-login");
    }
    await click(".arcade-frame [data-close]").catch(() => {});
    assert.equal(await Promise.race([exit, delay(5000, "timeout", { ref: false })]), 0);
  } finally {
    clearInterval(rejectProxy);
    socket?.close();
    if (app.exitCode === null) {
      app.kill();
      await exit;
    }
  }
}

try {
  for (const state of ["ready", "signed-out", "intro", "fatal"]) await captureSuite(state);
} finally {
  connections.forEach((connection) => connection.destroy());
  proxy.close();
}
