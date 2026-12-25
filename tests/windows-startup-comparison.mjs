import assert from "node:assert/strict";
import { execFile, spawn } from "node:child_process";
import { createWriteStream } from "node:fs";
import { mkdir, mkdtemp, writeFile, readFile, stat } from "node:fs/promises";
import { basename, resolve, join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";

const [, , reference, candidate, results, suffix] = process.argv;
assert(
  process.platform === "win32" &&
    reference &&
    candidate &&
    results &&
    /^-b8-[a-z0-9-]+$/.test(suffix),
);
assert.equal(
  basename(candidate),
  "mcsquad-arcade-visual-qa.exe",
  "Use the isolated Tauri QA build",
);
const output = await mkdtemp(resolve(results, "startup-"));
const profile = join(process.env.LOCALAPPDATA, `com.mcsquad.arcade-visual-qa${suffix}`);
const cdp = "http://127.0.0.1:8451/json/list";
const list = () =>
  fetch(cdp, { signal: AbortSignal.timeout(500) })
    .then((res) => res.json())
    .catch(() => null);
assert.equal(await list(), null, "QA port in use");
await mkdir(profile);
await mkdir(join(profile, "catalog"));
const catalog = JSON.parse(
  await readFile("docs/fixtures/distribution-v1.0.116.sanitized.json", "utf8"),
);
const [name, description] = (await readFile("tests/arcade-visual-fixture.txt", "utf8"))
  .trim()
  .split(/\r?\n/);
Object.assign(catalog.servers[0], { id: "AxiosMC-1.21.1", name, description });
await writeFile(join(profile, "catalog/distribution.json"), JSON.stringify(catalog));
await writeFile(
  join(profile, "settings.toml"),
  "[game]\nauto_connect = false\n[launcher]\nshow_intro = false\n",
);

async function until(probe, description) {
  const deadline = performance.now() + 25000;
  do {
    const found = await probe();
    if (found) return found;
    await delay(60);
  } while (performance.now() < deadline);
  throw new Error(`Timed out: ${description}`);
}

const flags = ["--remote-debugging-port=8451", "--force-prefers-reduced-motion", "--mute-audio"];
async function sample(engine, pair, state) {
  await until(async () => !(await list()), "previous renderer closed");
  const electron = engine === "Electron";
  const userData = join(output, `webview-${pair}`);
  if (!electron && state === "new") await mkdir(userData);
  const started = performance.now();
  const app = spawn(
    electron ? resolve(reference, "node_modules/electron/dist/electron.exe") : resolve(candidate),
    electron
      ? [
          resolve("tests/arcade-reference.cjs"),
          resolve(reference),
          output,
          "performance",
          `electron-${pair}`,
        ]
      : [],
    {
      env: {
        ...process.env,
        HTTP_PROXY: "http://127.0.0.1:9",
        HTTPS_PROXY: "http://127.0.0.1:9",
        NO_PROXY: "",
        ...(!electron && {
          WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: flags.join(" "),
          WEBVIEW2_USER_DATA_FOLDER: userData,
        }),
      },
      stdio: ["ignore", "ignore", "pipe"],
    },
  );
  app.stderr.pipe(createWriteStream(join(output, `${engine}-${pair}-${state}.log`)));
  const exit = new Promise((done, fail) => {
    app.once("error", fail);
    app.once("close", done);
  });
  let socket;
  try {
    const page = await Promise.race([
      until(
        async () =>
          (await list())?.find(
            ({ type, url }) =>
              type === "page" &&
              (electron ? url.endsWith("/app/app.ejs") : url.startsWith("http://tauri.localhost/")),
          ),
        engine,
      ),
      exit.then((code) => {
        throw new Error(`${engine} exited before ready: ${code}`);
      }),
    ]);
    assert.equal(new URL(page.webSocketDebuggerUrl).hostname, "127.0.0.1");
    socket = new WebSocket(page.webSocketDebuggerUrl);
    await new Promise((done, fail) => {
      socket.addEventListener("open", done, { once: true });
      socket.addEventListener("error", fail, { once: true });
    });
    let id = 0;
    const evaluate = async (expression) =>
      new Promise((done, fail) => {
        const thisId = ++id;
        const timeout = setTimeout(() => fail(new Error("Runtime.evaluate timeout")), 3000);
        function reply({ data }) {
          const result = JSON.parse(data);
          if (result.id !== thisId) return;
          clearTimeout(timeout);
          socket.removeEventListener("message", reply);
          if (result.error || result.result.exceptionDetails)
            fail(new Error("Runtime.evaluate failed"));
          else done(result.result.result.value);
        }
        socket.addEventListener("message", reply);
        socket.send(
          JSON.stringify({
            id: thisId,
            method: "Runtime.evaluate",
            params: { expression, returnByValue: true },
          }),
        );
      });
    const selector = electron ? "#loginOptionMicrosoft:enabled" : "#sign-in:enabled";
    await until(
      () =>
        evaluate(
          `document.querySelector(${JSON.stringify(selector)})?.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })`,
        ),
      `${engine} Microsoft ready`,
    );
    const readyMs = Math.round(performance.now() - started);
    const viewport = await evaluate("[innerWidth, innerHeight, devicePixelRatio]");
    await delay(2000);
    const { stdout } = await promisify(execFile)(
      "powershell.exe",
      [
        "-NoProfile",
        "-Command",
        `$tree = @(Get-CimInstance Win32_Process); $ids = @(${app.pid}); ` +
          "for ($i = 0; $i -lt $ids.Count; $i++) { $ids += @($tree | Where-Object ParentProcessId -eq $ids[$i] | ForEach-Object ProcessId) }; " +
          "$p = @(Get-Process -Id $ids -ErrorAction Stop); " +
          "@{count=$p.Count; workingSet=($p|Measure-Object WorkingSet64 -Sum).Sum; privateBytes=($p|Measure-Object PrivateMemorySize64 -Sum).Sum}|ConvertTo-Json -Compress",
      ],
      { windowsHide: true },
    );
    const memory = JSON.parse(stdout);
    assert(memory.count > 1);
    await evaluate(
      electron
        ? "setTimeout(() => window.close(), 50)"
        : "setTimeout(() => document.querySelector('.arcade-frame [data-close]').click(), 50)",
    );
    assert.equal(await Promise.race([exit, delay(5000, "timeout", { ref: false })]), 0);
    if (!electron)
      assert(
        (await stat(join(userData, "EBWebView"))).isDirectory(),
        "WebView2 ignored fresh profile",
      );
    return { engine, pair, state, readyMs, viewport, ...memory };
  } finally {
    socket?.close();
    if (app.exitCode === null && app.signalCode === null) app.kill();
  }
}

const rows = [];
console.log(output);
for (let pair = 1; pair <= 5; pair++) {
  for (const state of ["new", "reopen"]) {
    for (const engine of pair % 2 ? ["Electron", "Tauri"] : ["Tauri", "Electron"]) {
      const row = await sample(engine, pair, state);
      rows.push(row);
      console.log(JSON.stringify(row));
      await writeFile(join(output, "samples.json"), JSON.stringify(rows, null, 2));
    }
  }
}
