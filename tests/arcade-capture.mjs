// Capture an already running Windows QA WebView2 with its native viewport.
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const [endpoint, output, state = "ready"] = process.argv.slice(2);
assert(endpoint && output, "Usage: node tests/arcade-capture.mjs <CDP HTTP URL> <output> [state]");
const targets = await (await fetch(new URL("/json/list", endpoint))).json();
const target = targets.find(({ type, url }) => type === "page" && url.includes("tauri.localhost"));
assert(target, "Tauri QA window unavailable");
const [title, description] = (
  await readFile(new URL("arcade-visual-fixture.txt", import.meta.url), "utf8")
).split(/\r?\n/);
const socket = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
  socket.addEventListener("open", resolve, { once: true });
  socket.addEventListener("error", reject, { once: true });
});
let requestId = 0;

function request(method, params) {
  const id = ++requestId;
  return new Promise((resolve, reject) => {
    function receive(event) {
      const message = JSON.parse(event.data);
      if (message.id !== id) return;
      clearTimeout(timeout);
      socket.removeEventListener("message", receive);
      if (message.error) reject(new Error(message.error.message));
      else resolve(message.result);
    }
    const timeout = setTimeout(() => {
      socket.removeEventListener("message", receive);
      reject(new Error(`Timed out: ${method}`));
    }, 5000);
    socket.addEventListener("message", receive);
    socket.send(JSON.stringify({ id, method, params }));
  });
}

async function evaluate(expression) {
  const response = await request("Runtime.evaluate", { expression, returnByValue: true });
  assert(!response.exceptionDetails, JSON.stringify(response.exceptionDetails));
  return response.result.value;
}

try {
  await mkdir(output, { recursive: true });
  for (const motion of ["no-preference", "reduce"]) {
    await request("Emulation.setEmulatedMedia", {
      features: [{ name: "prefers-reduced-motion", value: motion }],
    });
    const metrics = await evaluate(`(() => {
      const find = (selector) => document.querySelector(selector);
      const box = (selector) => {
        const { x, y, width, height } = find(selector).getBoundingClientRect();
        return [x, y, width, height];
      };
      const text = (selector) => find(selector).textContent;
      const imageLoaded = (selector) => find(selector).complete && find(selector).naturalWidth > 0;
      return {
        viewport: [innerWidth, innerHeight, devicePixelRatio],
        scroll: [document.documentElement.scrollWidth, document.documentElement.scrollHeight],
        marquee: box(".arcade-header"),
        game: box(".arcade-game"),
        player: box(".arcade-player"),
        play: box("#play"),
        footer: box(".arcade-footer"),
        arcadeHidden: find(".arcade").hidden,
        loginHidden: find(".arcade-login").hidden,
        playDisabled: find("#play").disabled,
        unavailable: !find("#arcade-game-unavailable").hidden,
        title: text("#arcade-game-title"),
        description: text("#arcade-game-description"),
        artworkLoaded: imageLoaded(".arcade-server-art") && imageLoaded(".arcade-portrait img") &&
          performance.getEntriesByType("resource").some(({ name }) => /\\/scene-.*\\.svg$/.test(name)),
      };
    })()`);
    assert.equal(metrics.arcadeHidden, state === "signed-out");
    assert.equal(metrics.loginHidden, state !== "signed-out");
    assert.equal(metrics.playDisabled, state !== "ready");
    assert.equal(metrics.unavailable, state === "unavailable");
    assert.deepEqual(metrics.viewport, [980, 552, 1.25], "Use native Windows scaling at 125%");
    assert.deepEqual(metrics.scroll, metrics.viewport.slice(0, 2));
    if (state !== "signed-out") {
      assert(metrics.artworkLoaded, "Provisional images must load under the native CSP");
      for (const [actual, expected] of metrics.play.map((actual, index) => [
        actual,
        [22, 420, 936, 84][index],
      ])) {
        assert(Math.abs(actual - expected) <= 1, `Play rectangle: ${metrics.play}`);
      }
      assert.equal(metrics.marquee[2], metrics.viewport[0]);
      assert.equal(metrics.footer[2], metrics.viewport[0]);
      assert.equal(metrics.footer[1] + metrics.footer[3], metrics.viewport[1]);
    }
    if (state === "ready") {
      assert.equal(metrics.title, title);
      assert.equal(metrics.description, description);
    }
    const { data } = await request("Page.captureScreenshot", { format: "png" });
    const filename = join(output, `${state}-${motion}`);
    await writeFile(`${filename}.png`, Buffer.from(data, "base64"));
    await writeFile(`${filename}.json`, JSON.stringify(metrics, null, 2));
  }

  if (state === "ready") {
    const key = async (key, code) => {
      const params = { key, code: key, windowsVirtualKeyCode: code };
      await request("Input.dispatchKeyEvent", {
        ...params,
        type: "keyDown",
        ...(key === "Enter" && { text: "\r" }),
      });
      await request("Input.dispatchKeyEvent", { ...params, type: "keyUp" });
    };
    await evaluate('document.querySelector("#arcade-server").focus()');
    await key("Tab", 9);
    assert.equal(await evaluate("document.activeElement.id"), "open-account");
    await evaluate('document.querySelector("#open-account").click()');
    assert.equal(await evaluate('document.querySelector("#account-dialog").open'), true);
    assert.equal(await evaluate("document.activeElement.id"), "account");
    await evaluate('document.querySelector("#account-dialog").close()');
    assert.equal(await evaluate('document.querySelector("#account-dialog").open'), false);
    assert.equal(await evaluate("document.activeElement.id"), "open-account");
    await key("Tab", 9);
    assert.equal(await evaluate("document.activeElement.id"), "play");
    assert.equal(await evaluate('document.querySelector("#play").matches(":focus-visible")'), true);
    const { result } = await request("Runtime.evaluate", {
      expression: `new Promise((resolve) => {
        const select = document.querySelector("#arcade-server");
        select.value = "arcade-qa-alternate";
        select.dispatchEvent(new Event("change"));
        const deadline = Date.now() + 3000;
        const timer = setInterval(() => {
          const outcome = {
            server: select.value,
            title: document.querySelector("#arcade-game-title").textContent,
            blocked: document.querySelector("#play").disabled,
          };
          if (outcome.blocked && Date.now() < deadline) return;
          clearInterval(timer);
          resolve(outcome);
        }, 25);
      })`,
      awaitPromise: true,
      returnByValue: true,
    });
    assert.deepEqual(result.value, {
      server: "arcade-qa-alternate",
      title: "Servidor alternativo QA",
      blocked: false,
    });
    await writeFile(join(output, "keyboard-and-selection.json"), JSON.stringify(result.value));
  }
} finally {
  socket.close();
}
