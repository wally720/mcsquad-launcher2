import assert from "node:assert/strict";
import { execFile, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, readFile, stat, writeFile } from "node:fs/promises";
import { createServer as createHttpServer } from "node:http";
import { createServer } from "node:net";
import { basename, dirname, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";

const [, , destination, mode = "", requestedSuite = "all", installed, signedUpdate, phase, candidate = "0.0.1"] =
  process.argv;
const suffix = mode.startsWith("-") ? mode : "";
const suite = mode && !suffix ? mode : requestedSuite;
const recovery = phase === "recovery";
assert(!phase || ((recovery || phase === "install") && signedUpdate && suite === "updater"));
assert(["0.0.1", "0.0.1-1"].includes(candidate));
const previewInstall = candidate === "0.0.1-1";
if (signedUpdate) {
  assert.equal(suite, "updater");
  assert.match(suffix, /^-updater-[a-f0-9]+$/);
  assert.equal(basename(installed), "mcsquad-arcade-updater-qa.exe");
} else if (installed) {
  assert.equal(suffix, "-windows-package");
  assert.equal(suite, "launch-progress");
  assert.equal(basename(installed), "mcsquad-arcade-windows-qa.exe");
}
const launcher = resolve(installed ?? "src-tauri/target/debug/mcsquad-arcade-visual-qa.exe");
assert(destination && process.env.LOCALAPPDATA, "Pass an output directory on Windows");
assert(/^(?:-[a-z0-9-]+)?$/.test(suffix), "Invalid QA profile suffix");
assert(
  [
    "all",
    "intro",
    "access",
    "themes",
    "server",
    "workspace",
    "errors",
    "settings-recovery",
    "info",
    "picker",
    "status-live",
    "launch-progress",
    "updater",
    "channels",
    "channels-preview",
    "performance",
  ].includes(suite),
  "Invalid visual suite",
);
const output = resolve(destination);
const profile = join(process.env.LOCALAPPDATA, `com.mcsquad.arcade-visual-qa${suffix}`);
const endpoint = "http://127.0.0.1:8451/json/list";
assert(!(await fetch(endpoint).catch(() => null)), "QA debug port already in use");
if (!recovery) {
  await mkdir(profile);
  await mkdir(join(profile, "catalog"));
}
await mkdir(output, { recursive: true });
const distro = JSON.parse(await readFile("docs/fixtures/distribution-v1.0.116.sanitized.json"));
const [name, description] = (await readFile("tests/arcade-visual-fixture.txt", "utf8"))
  .trim()
  .split(/\r?\n/);
Object.assign(distro.servers[0], { id: "AxiosMC-1.21.1", name, description });
if (suite === "server") distro.servers[0].address = "127.0.0.1:25565";
if (!recovery && suite !== "errors" && suite !== "status-live") {
  await writeFile(join(profile, "catalog/distribution.json"), JSON.stringify(distro));
}
const id = "b3a37f0bbcf040748735545b92c062c4";
const registry = join(profile, "accounts-c758efe5-f006-4e45-9d7c-ace227457a97.json");
const instanceOptions = join(profile, "game/instances", distro.servers[0].id, "options.txt");
const savedGame = join(dirname(instanceOptions), "saves/mcsquad-qa/level.dat");
const savedGameFixture = "Synthetic save; do not change during settings recovery.\n";
if (suite === "settings-recovery") {
  await mkdir(dirname(savedGame), { recursive: true });
  await writeFile(savedGame, savedGameFixture);
}
const updateProfile = [
  "settings.toml",
  "accounts-c758efe5-f006-4e45-9d7c-ace227457a97.json",
  `game/instances/${distro.servers[0].id}/options.txt`,
];
const connections = new Set();
const proxy = createServer((client) => {
  connections.add(client);
  client.on("error", () => {});
  client.on("close", () => connections.delete(client));
});
await new Promise((done) => proxy.listen(0, "127.0.0.1", done));
const proxyUrl = `http://127.0.0.1:${proxy.address().port}`;
const updateNotes = "<b>Notas de QA sin HTML.</b>";
let publishedVersion = "0.0.0";
let previewRequests = 0;
const previewVersion = "0.0.2-beta.1";
let packageRequests = 0;
let deliverSignedPackage = false;
const signedBytes = signedUpdate && (await readFile(signedUpdate));
const signedSignature = signedUpdate && (await readFile(`${signedUpdate}.sig`, "utf8")).trim();
const updateServer =
  suite === "updater" || suite.startsWith("channels")
    ? createHttpServer((req, res) => {
        const preview = req.url === "/prerelease.json";
        if (preview || req.url === "/latest.json") {
          if (preview) previewRequests++;
          res.setHeader("Content-Type", "application/json");
          res.end(
            JSON.stringify({
              version: previewInstall
                ? (preview !== recovery ? publishedVersion : "0.0.0")
                : preview ? previewVersion : publishedVersion,
              notes: updateNotes,
              platforms: {
                "windows-x86_64": {
                  url: "http://127.0.0.1:8453/update.exe",
                  signature: deliverSignedPackage ? signedSignature : "bm90IGEgc2lnbmF0dXJl",
                },
              },
            }),
          );
        } else if (req.url === "/update.exe") {
          packageRequests++;
          res.end(
            deliverSignedPackage
              ? signedBytes
              : "Not an installer: intentionally unsigned QA bytes.",
          );
        } else {
          res.writeHead(404).end();
        }
      })
    : null;

async function until(probe, description) {
  for (let i = 0; i < 160; i++) {
    const result = await probe();
    if (result) return result;
    await delay(60);
  }
  throw new Error(`Timed out: ${description}`);
}

async function withGameLock(check) {
  const lock = spawn(
    "powershell.exe",
    [
      "-NoProfile",
      "-Command",
      "$f=[IO.File]::Open($env:ARCADE_QA_LOCK,'OpenOrCreate','ReadWrite','ReadWrite'); " +
        "$f.Lock(0,1); [Console]::WriteLine('locked'); [Console]::ReadLine() > $null; $f.Dispose()",
    ],
    { env: { ...process.env, ARCADE_QA_LOCK: join(profile, "game.lock") }, windowsHide: true },
  );
  const lockExit = new Promise((resolve) => lock.once("close", resolve));
  try {
    for await (const reply of lock.stdout) {
      assert.match(reply.toString(), /locked/);
      break;
    }
    assert.equal(lock.exitCode, null);
    await check();
  } finally {
    lock.stdin.end("\n");
    await lockExit;
  }
}

async function captureSuite(state) {
  const serverId = "qa-secondary";
  const cancelling = state.startsWith("launch-cancel-");
  const settings = join(profile, "settings.toml");
  const fakeJava = async (home, major) => {
    const arch = { x64: "amd64", arm64: "aarch64" }[process.arch];
    assert(arch, "Windows QA requires x64 or ARM64");
    await mkdir(join(home, "bin"), { recursive: true });
    await writeFile(join(home, "bin/java.exe"), "Not executable: metadata-only QA fixture.");
    await writeFile(
      join(home, "release"),
      `JAVA_VERSION="${major}.0.1"\nOS_NAME="Windows"\nOS_ARCH="${arch}"\nJVM_VARIANT="HotSpot"\n`,
    );
  };
  const javaHome = join(profile, "qa-local-java");
  const pickedJava = join(profile, "qa-picked-java");
  const wrongJava = join(profile, "qa-wrong-java");
  if (state === "picker") {
    await fakeJava(pickedJava, 21);
    await fakeJava(wrongJava, 25);
    await writeFile(join(pickedJava, "bin/javaw.exe"), "Not executable: native picker fixture.");
  }
  if (state === "info") await fakeJava(javaHome, 21);
  if (state === "workspace") {
    distro.servers[0].modules.push({
      id: "generated.forgemod:iris:1.8.14@jar",
      name: "Iris",
      type: "ForgeMod",
      artifact: { size: 1, url: "https://example.invalid" },
    });
    await writeFile(join(profile, "catalog/distribution.json"), JSON.stringify(distro));
  }
  if (state === "server-flow" || state === "info") {
    distro.servers.push({
      ...distro.servers[0],
      id: serverId,
      name: "QA secondary",
      description: "Secondary server description",
      mainServer: false,
      ...(state === "info" && {
        javaOptions: { supported: ">=25 <26", suggestedMajor: 25, ram: { minimum: 1024 } },
      }),
    });
    await writeFile(join(profile, "catalog/distribution.json"), JSON.stringify(distro));
  }
  if (!recovery && !state.endsWith("-restart")) {
    const chosen = state === "server-flow" ? 'selected_server = "AxiosMC-1.21.1"\n' : "";
    const detached = state.endsWith("-detached") ? "launch_detached = true\n" : "";
    await writeFile(
      settings,
      state === "startup-rejected" || (suite === "settings-recovery" && state !== "unbacked")
        ? "[malformed"
        : `${chosen}[game]\nauto_connect = false\n${detached}[launcher]\nshow_intro = ${state.startsWith("intro")}\n${previewInstall ? "allow_prerelease = true\n" : ""}`,
    );
    if (state === "startup-rejected" || (suite === "settings-recovery" && state !== "unbacked")) {
      await writeFile(
        `${settings}.bak`,
        state === "restored" ? "[launcher]\nshow_intro = false\n" : "[bad backup",
      );
    }
    const signedIn =
      ["ready", "info", "picker", "status-live", "updater", "themes"].includes(state) ||
      /^(server|workspace|launch-)/.test(state);
    await writeFile(
      registry,
      JSON.stringify(
        signedIn || state === "keyboard"
          ? { profiles: { [id]: { id, name: "ArcadeQA" } }, ...(signedIn && { selected: id }) }
          : { profiles: {} },
      ),
    );
  }
  const started = performance.now();
  const app = spawn(
    launcher,
    state === "fatal" && suite !== "errors" ? ["--preview-startup-error"] : [],
    {
      env: {
        ...(/^(info|picker)/.test(state)
          ? Object.fromEntries(
              Object.entries(process.env).filter(([key]) => !/^(path|java_home)$/i.test(key)),
            )
          : process.env),
        ...(/^(info|picker)/.test(state) && { JAVA_HOME: javaHome, Path: join(javaHome, "bin") }),
        ...(state !== "status-live" && {
          HTTPS_PROXY: state === "ready" || cancelling ? proxyUrl : "http://127.0.0.1:9",
        }),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: [
          "--remote-debugging-port=8451",
          state === "intro-normal" ? "" : "--force-prefers-reduced-motion",
          suite === "intro" ? "--mute-audio" : "",
        ]
          .filter(Boolean)
          .join(" "),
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
  const evaluate = async (expression, awaitPromise = false) =>
    (await request("Runtime.evaluate", { expression, returnByValue: true, awaitPromise })).result
      .value;
  const click = (selector) =>
    evaluate(`document.querySelector(${JSON.stringify(selector)}).click()`);
  const key = async (key, windowsVirtualKeyCode) => {
    const params = { key, code: key === " " ? "Space" : key, windowsVirtualKeyCode };
    await request("Input.dispatchKeyEvent", {
      ...params,
      type: "keyDown",
      ...(key === "Enter" && { text: "\r" }),
    });
    await request("Input.dispatchKeyEvent", { ...params, type: "keyUp" });
  };
  async function capture(screen, selector, viewport = [980, 552, 1.25]) {
    const target = JSON.stringify(selector);
    await until(() => evaluate(`document.querySelector(${target})?.checkVisibility()`), screen);
    await evaluate("document.fonts.ready.then(() => true)", true);
    const metrics = await evaluate(`(() => {
      const pick = (value) => document.querySelector(value);
      const box = (value) => {
        const {x,y,width,height} = pick(value).getBoundingClientRect();
        return [x,y,width,height];
      };
      const textBox = (value) => {
        const range = document.createRange();
        range.selectNodeContents(pick(value).firstChild);
        const {x,y,width,height} = range.getBoundingClientRect();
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
      if (${JSON.stringify(screen)} === "signed-out") {
        result.heading = box(".arcade-access h2");
        result.microsoft = box("#sign-in");
        result.savedVisible = pick("#open-saved-accounts").checkVisibility();
        result.frameBackground = getComputedStyle(pick(".arcade-frame")).backgroundColor;
      }
      if (${JSON.stringify(screen)}.startsWith("intro")) {
        result.seal = box(".sai-seal");
        result.brand = [textBox("#saiTitle"), textBox("#saiTitle span")];
        result.continue = box("[data-sai-continue]");
        result.optOut = box(".sai-opt-out");
        result.frameTitle = textBox(".arcade-frame .title");
        result.frameButtons = box(".arcade-frame .window-actions");
        result.frameBackground = getComputedStyle(pick(".arcade-frame")).backgroundColor;
      }
      if (${JSON.stringify(screen)}.startsWith("theme-")) {
        result.play = box(".sa-play");
        result.badge = pick("[data-sa-version]").textContent;
      }
      if (pick(${target}).matches(".arcade-servers")) {
        result.shadow = getComputedStyle(pick(${target})).boxShadow;
        result.backdropTop = getComputedStyle(pick(${target}), "::backdrop").top;
      }
      if (pick(${target}).matches(".startup-error")) {
        result.close = box(".startup-error:not([hidden]) button");
        result.text = [...pick(${target}).querySelectorAll("h1, p:not([hidden]), button")].map(
          (element) => element.innerText.trim());
      }
      return result;
    })()`);
    assert.deepEqual(metrics.viewport, viewport);
    assert.deepEqual(metrics.scroll, metrics.viewport.slice(0, 2), `${screen}: document overflow`);
    if (screen === "startup") {
      assert.equal(
        metrics.surface[1],
        metrics.frame[1] + metrics.frame[3],
        "Loading panel must meet the frame",
      );
    }
    if (screen === "mods") assert.equal(metrics.surfaceScroll, 0, "Mods must open at the top");
    if (["account", "settings", "mods"].includes(screen) && suite === "workspace") {
      const reference = JSON.parse(await readFile(join(output, `electron-${screen}.json`), "utf8"));
      assert.deepEqual(metrics.viewport, reference.viewport);
      assert.deepEqual(metrics.surface, reference.surface);
    }
    if (screen === "server" && suite === "server") {
      const reference = JSON.parse(await readFile(join(output, "electron-server.json"), "utf8"));
      assert.deepEqual(metrics.viewport, reference.viewport);
      assert(
        metrics.surface.every((value, index) => Math.abs(value - reference.surface[index]) <= 1),
      );
      assert.equal(
        metrics.shadow,
        "none",
        "The provisional dialog shadow must not leak into Arcade",
      );
      assert.equal(metrics.backdropTop, "22px", "The selector must not blur the frame");
    }
    if (screen === "ready") {
      assert.equal(metrics.title.toLowerCase(), name.toLowerCase());
      assert.equal(metrics.description, description);
      assert.equal(metrics.playerName, "ArcadeQA");
    }
    if (screen === "signed-out") {
      assert.equal(metrics.savedVisible, false, "No saved-account action with an empty profile");
      assert.equal(
        metrics.frameBackground,
        "rgba(0, 0, 0, 0)",
        "Access already dims the background",
      );
      if (suite === "access") {
        const reference = JSON.parse(
          await readFile(join(output, "electron-signed-out.json"), "utf8"),
        );
        assert.deepEqual(metrics.viewport, reference.viewport);
        assert.deepEqual(metrics.surface, reference.surface, "Access must fill below the frame");
        assert(
          metrics.microsoft.every(
            (value, index) => Math.abs(value - reference.microsoft[index]) <= 1,
          ),
        );
        assert(Math.abs(metrics.heading[1] - reference.heading[1]) <= 1, "Heading alignment");
      }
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
    if (suite === "performance") {
      await until(
        () => evaluate('document.querySelector("#sign-in:enabled")?.checkVisibility()'),
        "interactive sign-in",
      );
      const readyMs = Math.round(performance.now() - started);
      const modules = await evaluate(`Object.fromEntries(performance.getEntriesByType("resource")
        .flatMap(({ name, startTime }) => {
          const chunk = new URL(name).pathname.match(/\\/(ipc|squad-arcade)-[^/]+\\.js$/)?.[1];
          return chunk ? [[chunk, Math.round(startTime)]] : [];
        }))`);
      assert(Number.isFinite(modules.ipc) && Number.isFinite(modules["squad-arcade"]));
      await delay(2000);
      const { stdout } = await promisify(execFile)(
        "powershell.exe",
        [
          "-NoProfile",
          "-Command",
          `$tree = @(Get-CimInstance Win32_Process); $ids = @(${app.pid}); ` +
            "for ($i = 0; $i -lt $ids.Count; $i++) { " +
            "$ids += @($tree | Where-Object ParentProcessId -eq $ids[$i] | ForEach-Object ProcessId) }; " +
            "$processes = @(Get-Process -Id $ids -ErrorAction Stop); " +
            "[pscustomobject]@{count=$processes.Count; " +
            "workingSet=($processes | Measure-Object WorkingSet64 -Sum).Sum; " +
            "privateBytes=($processes | Measure-Object PrivateMemorySize64 -Sum).Sum} | ConvertTo-Json -Compress",
        ],
        { windowsHide: true },
      );
      const memory = JSON.parse(stdout);
      assert(memory.count > 1, "Include WebView2 in the launcher process tree");
      console.log(JSON.stringify({ readyMs, modules, ...memory }));
    } else if (state === "package-signed-out") {
      await capture("signed-out", ".arcade-login");
    } else if (suite === "launch-progress") {
      const play = "[data-sa-play]";
      const cancel = "[data-sa-cancel-preparation]";
      const workspaceDisabled = () =>
        evaluate(`["settings", "mods"].map(name =>
          document.querySelector('nav [data-sa-open="' + name + '"]').disabled)`);
      if (cancelling) {
        // Fail requests during startup so it uses the cached fixture, then stall the preparation.
        rejectProxy = setInterval(() => connections.forEach((client) => client.destroy()), 30);
      }
      await until(
        () =>
          evaluate(
            `document.querySelector('${play}')?.checkVisibility() && !document.querySelector('${play}').disabled`,
          ),
        "playable QA fixture with synthetic account metadata",
      );
      clearInterval(rejectProxy);
      assert.deepEqual(await workspaceDisabled(), [false, false]);
      await evaluate(`(() => {
        const detail = document.querySelector("[data-sa-play-detail]");
        window.qaProgress = [];
        new MutationObserver(records => {
          for (const record of records) for (const node of record.addedNodes)
            window.qaProgress.push(node.textContent);
        }).observe(detail, {childList: true});
      })()`);
      await click(play);
      if (cancelling) {
        await until(
          () => evaluate(`document.querySelector('${cancel}').checkVisibility()`),
          "cancel available",
        );
        await until(() => connections.size > 0, "metadata request pending");
        assert.deepEqual(await workspaceDisabled(), [true, true]);
        await click(cancel);
        await until(
          () =>
            evaluate(
              `document.querySelector("[data-sa-play-detail]").textContent === "Cancelando preparación…"`,
            ),
          "cancellation requested",
        );
        // Reject retries too, not just the connection pending at cancellation.
        rejectProxy = setInterval(() => connections.forEach((client) => client.destroy()), 30);
      }
      const message = cancelling
        ? "Se canceló la preparación de Minecraft."
        : "No se pudo preparar Minecraft.";
      await until(
        () =>
          evaluate(`!document.querySelector('${play}').disabled &&
          document.querySelector('${cancel}').hidden &&
          !document.querySelector("[data-squad-arcade]").hasAttribute("data-launching")`),
        "Jugar restored after preparation stopped",
      );
      assert.equal(
        await evaluate('document.querySelector("#account-status").textContent'),
        message,
      );
      assert.deepEqual(await workspaceDisabled(), [false, false]);
      assert.deepEqual(await evaluate("window.qaProgress"), [
        "Consultando la versión de Minecraft",
        ...(cancelling ? ["Cancelando preparación…"] : []),
      ]);
      console.log(
        `PASS WebView2 ${state}: Play restored after ${cancelling ? "cancellation" : "failure"}.`,
      );
    } else if (state === "status-live") {
      const status = () => evaluate('document.querySelector("[data-sa-status]")?.textContent');
      await until(
        async () => ["En línea", "Sin conexión"].includes(await status()),
        "server status from the live catalog",
      );
      assert.match(
        await evaluate('document.querySelector("[data-sa-server-name]").textContent'),
        /AxiosMC/i,
      );
      assert.equal(await status(), "En línea", "The live server did not return a status response");
      assert.match(
        await evaluate('document.querySelector("[data-sa-players]").textContent'),
        /^\d+\/\d+$/,
      );
      const loadedIcon = (selector) =>
        until(
          () =>
            evaluate(`(() => { const img = document.querySelector(${JSON.stringify(selector)});
            return img?.complete && img.naturalWidth > 0 && img.currentSrc.startsWith("https://storage.googleapis.com/") && img.currentSrc })()`),
          `catalog icon in ${selector}`,
        );
      const homeIcon = await loadedIcon("[data-sa-server-icon]");
      await click("[data-sa-select-server]");
      assert.equal(await loadedIcon(".arcade-servers[open] .arcade-server-card img"), homeIcon);
      await key("Escape", 27);
      console.log(
        "PASS WebView2: live status, player count and catalog icon in Home and the server selector.",
      );
    } else if (state === "ready") {
      await capture("startup", "#startupSurface[aria-busy=true]");
      rejectProxy = setInterval(() => connections.forEach((client) => client.destroy()), 50);
      await capture("ready", ".squad-arcade");
      await click("[data-sa-select-server]");
      await capture("server", ".arcade-servers[open]");
      await key("Escape", 27);
    } else if (state.startsWith("picker")) {
      const trigger = "nav [data-sa-open=settings]";
      await until(
        () => evaluate(`document.querySelector('${trigger}')?.checkVisibility()`),
        "Home ready",
      );
      await click(trigger);
      await click("#settingsNavJava");
      const chooser = "#workspace-java-choose";
      const runtime = () =>
        evaluate('document.querySelector("#workspace-java-runtime").textContent');
      const finished = () =>
        until(
          () => evaluate('!document.querySelector("#settingsNavDone").disabled'),
          "native picker or reset completed",
        );
      async function pick(selection, kind = "java") {
        const mod = kind === "mod";
        const directory = kind === "directory";
        const button = directory
          ? "#workspace-data-choose"
          : mod
            ? "#workspace-import-mod"
            : chooser;
        await click(button);
        try {
          await promisify(execFile)(
            join(process.env.SystemRoot, "System32/WindowsPowerShell/v1.0/powershell.exe"),
            [
              "-NoProfile",
              "-File",
              resolve("tests/arcade-java-dialog.ps1"),
              "-AppId",
              String(app.pid),
              ...(mod ? ["-Mod"] : []),
              ...(directory ? ["-Directory"] : []),
              ...(selection ? ["-Selection", selection] : []),
            ],
            { timeout: 20000, windowsHide: true },
          );
        } catch {
          throw new Error("The Windows file picker could not complete the requested action.");
        }
        if (mod)
          await until(
            () => evaluate(`!document.querySelector("${button}").disabled`),
            "import completed",
          );
        else await finished();
      }
      if (state === "picker") {
        const before = await readFile(settings, "utf8");
        await pick();
        assert.equal(await readFile(settings, "utf8"), before);
        await pick(join(wrongJava, "bin/java.exe"));
        assert.equal(await readFile(settings, "utf8"), before);
        assert.match(
          await evaluate('document.querySelector(".workspace-status").textContent'),
          /compatible/,
        );
        await pick(join(pickedJava, "bin/javaw.exe"));
        assert.equal(await runtime(), "Java 21 · elección manual");
        assert.match(await readFile(settings, "utf8"), /qa-picked-java.*java\.exe/);
        assert.doesNotMatch(await readFile(settings, "utf8"), /qa-picked-java.*javaw\.exe/);
        await capture("picker", "#settingsTabJava");
        await click("#settingsNavMods");
        await until(
          () =>
            evaluate(
              'document.querySelector("#settingsDropinFileSystemButton").textContent.includes("suelta un JAR")',
            ),
          "native drop channel registered",
        );
        assert(
          await evaluate(
            `window.__TAURI_INTERNALS__.invoke("import_arcade_local_mod",
              {serverId: ${JSON.stringify(distro.servers[0].id)}, dropId: 42})
              .then(() => false, error => String(error).includes("caducó"))`,
            true,
          ),
          "A drop cannot be imported without a matching Windows event",
        );
        const source = join(profile, "qa-local.jar");
        const target = join(
          profile,
          "game/instances",
          distro.servers[0].id,
          "mods/qa-local.jar.disabled",
        );
        await pick(null, "mod");
        await assert.rejects(stat(target), { code: "ENOENT" });
        await writeFile(source, "not a mod");
        await pick(source, "mod");
        await assert.rejects(stat(target), { code: "ENOENT" });
        assert.match(
          await evaluate('document.querySelector(".workspace-status").textContent'),
          /descriptor/,
        );
        await promisify(execFile)(
          "powershell.exe",
          [
            "-NoProfile",
            "-Command",
            "Add-Type -AssemblyName System.IO.Compression.FileSystem; " +
              "$z=[IO.Compression.ZipFile]::Open($env:QA_JAR,'Create'); " +
              "$null=$z.CreateEntry('META-INF/neoforge.mods.toml'); $z.Dispose()",
          ],
          { windowsHide: true, env: { ...process.env, QA_JAR: join(profile, "mod.jar") } },
        );
        const jar = join(profile, "mod.jar");
        await pick(jar, "mod");
        const imported = join(dirname(target), "mod.jar.disabled");
        assert.deepEqual(await readFile(imported), await readFile(jar));
        assert(
          await evaluate(
            'document.querySelector("#settingsDropinModsContent input")?.checked === false',
          ),
        );
        await evaluate(`(() => {
          window.qaImported = document.querySelector("#settingsDropinModsContent input");
          window.qaImported.focus();
          window.dispatchEvent(new Event("focus"));
        })()`);
        await until(
          () =>
            evaluate(
              'document.querySelector("#settingsShadersSelected").hasAttribute("data-saved")',
            ),
          "focus refresh",
        );
        assert(
          await evaluate(
            "window.qaImported.isConnected && document.activeElement === window.qaImported",
          ),
        );
        await pick(jar, "mod");
        assert.match(
          await evaluate('document.querySelector(".workspace-status").textContent'),
          /no se reemplazó/,
        );
        assert.deepEqual(await readFile(imported), await readFile(jar));
        await capture("mod-picker", "#settingsTabMods");
        const remove = "#settingsDropinModsContent button";
        await evaluate("window.confirm = () => false");
        await click(remove);
        assert.deepEqual(await readFile(imported), await readFile(jar));
        await evaluate("window.confirm = () => true");
        await withGameLock(async () => {
          await click(remove);
          await until(
            () =>
              evaluate(
                'document.querySelector(".workspace-status").textContent.includes("Minecraft")',
              ),
            "active game blocks recycling",
          );
          assert.deepEqual(await readFile(imported), await readFile(jar));
        });
        await click(remove);
        await until(
          () => evaluate('!document.querySelector("#settingsDropinModsContent").childElementCount'),
          "local mod removed from the list",
        );
        await assert.rejects(stat(imported), { code: "ENOENT" });
        const { stdout } = await promisify(execFile)(
          "powershell.exe",
          [
            "-NoProfile",
            "-Command",
            "$bin=(New-Object -ComObject Shell.Application).Namespace(10); " +
              "foreach ($item in $bin.Items()) { " +
              "if ($item.ExtendedProperty('System.Recycle.DeletedFrom') -eq $env:QA_MOD_DIR) { " +
              "(Get-FileHash -LiteralPath $item.Path).Hash } }",
          ],
          { windowsHide: true, env: { ...process.env, QA_MOD_DIR: dirname(imported) } },
        );
        assert.equal(
          stdout.trim().toLowerCase(),
          createHash("sha256")
            .update(await readFile(jar))
            .digest("hex"),
        );
        console.log("PASS WebView2 recycle: cancel, game lock, refresh and matching bin copy.");
        console.log("PASS WebView2 mod import: cancel, invalid JAR, disabled copy, duplicate.");
      } else {
        await until(
          async () => (await runtime()) === "Java 21 · elección manual",
          "runtime persisted",
        );
        await click("#workspace-java-auto");
        await finished();
        assert.doesNotMatch(await readFile(settings, "utf8"), /\[java_executable\]/);
        assert.notEqual(await runtime(), "Java 21 · elección manual");
      }
      await click("#settingsNavLauncher");
      const folder = join(profile, "qa-games");
      const current = () =>
        evaluate('document.querySelector("#workspace-data-current").textContent');
      if (state === "picker") {
        await mkdir(folder);
        const before = await readFile(settings, "utf8");
        await pick(null, "directory");
        assert.equal(await readFile(settings, "utf8"), before);
        await pick(pickedJava, "directory");
        assert.equal(await readFile(settings, "utf8"), before);
        assert.match(
          await evaluate('document.querySelector(".workspace-status").textContent'),
          /vacía/,
        );
        await pick(folder, "directory");
        assert.equal(await current(), "Carpeta seleccionada: qa-games");
        assert.match(await readFile(settings, "utf8"), /data_directory = .*qa-games/);
        await capture("data-directory", "#settingsTabLauncher");
      } else {
        assert.equal(await current(), "Carpeta seleccionada: qa-games");
        await click("#workspace-data-reset");
        await finished();
        assert.equal(await current(), "Carpeta predeterminada");
        assert.doesNotMatch(await readFile(settings, "utf8"), /data_directory/);
      }
      await key("Escape", 27);
      assert(await evaluate(`document.activeElement.matches('${trigger}')`));
      console.log(
        `PASS WebView2 ${state}: Java and game directory selection, persistence or reset.`,
      );
    } else if (state.startsWith("info")) {
      const english = (await evaluate("document.documentElement.lang")) === "en";
      const message = (es, en) => (english ? en : es);
      const trigger = "nav [data-sa-open=settings]";
      const open = async (tab) => {
        await until(
          () => evaluate(`document.querySelector('${trigger}')?.checkVisibility()`),
          "Home ready",
        );
        await click(trigger);
        if (tab) await click(tab);
      };
      const done = async () => {
        await click("#settingsNavDone");
        await until(
          () => evaluate('document.querySelector("#settingsContainer").hidden'),
          "preferences saved",
        );
      };
      const limits = () =>
        evaluate(`[
          document.querySelector("#workspace-heap-custom").checked,
          document.querySelector("#workspace-heap-initial").valueAsNumber,
          document.querySelector("#workspace-heap-maximum").valueAsNumber
      ]`);
      const setLimits = (initial, maximum) =>
        evaluate(`
        document.querySelector("#workspace-heap-initial").value = ${initial};
        document.querySelector("#workspace-heap-maximum").value = ${maximum};
      `);
      const g1 = () =>
        evaluate(`[
        document.querySelector("#workspace-g1-mode").value,
        document.querySelector("#workspace-g1-pause").valueAsNumber,
        document.querySelector("#workspace-g1-reserve").valueAsNumber
      ]`);
      const setG1 = (mode, pause = 50, reserve = 20) =>
        evaluate(`(() => {
        const select = document.querySelector("#workspace-g1-mode");
        select.value = ${JSON.stringify(mode)};
        select.dispatchEvent(new Event("change"));
        document.querySelector("#workspace-g1-pause").value = ${pause};
        document.querySelector("#workspace-g1-reserve").value = ${reserve};
      })()`);
      const waitForG1 = () =>
        until(
          () => evaluate('!document.querySelector("#workspace-g1-mode").options[1].disabled'),
          "HotSpot G1 available",
        );
      if (state === "info-restart") {
        await open("#settingsNavJava");
        assert.deepEqual(await limits(), [true, 1024, 2048]);
        assert.deepEqual(await g1(), ["g1", 90, 10]);
        await setG1("automatic");
        await click("#workspace-heap-custom");
        await done();
        const persisted = await readFile(settings, "utf8");
        assert.match(
          persisted,
          /\[java_memory\."AxiosMC-1\.21\.1"\]\r?\ninitial_mib = 2048\r?\nmaximum_mib = 3072/,
        );
        assert.doesNotMatch(persisted, /\[java_memory\.qa-secondary\]/);
        assert.match(
          persisted,
          /\[java_g1\."AxiosMC-1\.21\.1"\]\r?\npause_millis = 65\r?\nreserve_percent = 15/,
        );
        assert.doesNotMatch(persisted, /\[java_g1\.qa-secondary\]/);
        console.log(
          "PASS WebView2 restart: per-server heap persisted; automatic resets only the selected server.",
        );
      } else {
        await open();
        await key("End", 35);
        assert.equal(await evaluate("document.activeElement.id"), "settingsNavUpdate");
        await click("#settingsUpdateActionButton");
        await until(
          () =>
            evaluate(
              `document.querySelector("#settingsUpdateStatus").textContent === ${JSON.stringify(
                message(
                  "Esta compilación no tiene un canal de actualizaciones.",
                  "This build has no update channel.",
                ),
              )}`,
            ),
          "native updater disabled without configured channel",
        );
        assert(await evaluate('document.querySelector("#settingsInstallUpdate").hidden'));
        await click("#settingsNavAbout");
        assert.equal(await evaluate("document.activeElement.id"), "settingsNavAbout");
        const tauri = JSON.parse(await readFile("src-tauri/tauri.conf.json", "utf8"));
        const cargo = await readFile("src-tauri/Cargo.toml", "utf8");
        const version = tauri.version ?? cargo.match(/^version = "(.*)"$/m)?.[1];
        assert(version);
        await until(
          () =>
            evaluate(
              `document.querySelector("#settingsAboutCurrentVersionValue").textContent === ${JSON.stringify(version)}`,
            ),
          "native app version",
        );
        assert.equal(
          await evaluate('document.querySelector("#settingsAboutTitle").textContent'),
          tauri.productName,
        );
        assert.deepEqual(
          await evaluate(
            '[...document.querySelectorAll("#settingsAboutButtons a")].map(a => [a.dataset.openLauncherLink, a.getAttribute("href")])',
          ),
          [
            ["source", "#"],
            ["support", "#"],
          ],
        );
        assert.equal(
          await evaluate(
            'window.__TAURI_INTERNALS__.invoke("open_launcher_link", {link: "notAnAllowedLink"}).then(() => false, () => true)',
            true,
          ),
          true,
          "Native IPC rejects identifiers outside the allowlist",
        );
        await capture("about", "#settingsTabAbout");
        await key("ArrowUp", 38);
        await key("ArrowUp", 38);
        assert.equal(await evaluate("document.activeElement.id"), "settingsNavJava");
        const runtime = () =>
          evaluate('document.querySelector("#workspace-java-runtime").textContent');
        const localJava = message("Java 21 · instalación local", "Java 21 · local installation");
        await until(async () => (await runtime()) === localJava, "local Java");
        assert.match(
          await evaluate('document.querySelector("#workspace-java-memory").textContent'),
          /2048 MiB.*4096 MiB/,
        );
        const before = await readFile(settings, "utf8");
        await click("#workspace-heap-custom");
        await setLimits(3072, 2048);
        await click("#settingsNavDone");
        assert.equal(await evaluate("document.activeElement.id"), "workspace-heap-initial");
        assert.equal(await readFile(settings, "utf8"), before);
        await setLimits(2048, 3072);
        await waitForG1();
        await setG1("g1", 0, 15);
        await click("#settingsNavDone");
        assert.equal(await evaluate("document.activeElement.id"), "workspace-g1-pause");
        assert.equal(await readFile(settings, "utf8"), before);
        await setG1("g1", 65, 15);
        await done();
        await open("#settingsNavJava");
        assert.deepEqual(await limits(), [true, 2048, 3072]);
        assert.deepEqual(await g1(), ["g1", 65, 15]);
        await until(async () => (await runtime()) === localJava, "local Java after save");
        await capture("java", "#settingsTabJava");
        await setLimits(2048, 4096);
        await setG1("g1", 300, 33);
        await click("#settingsTabJava .settingsSwitchServerButton");
        await key("ArrowDown", 40);
        await key("Tab", 9);
        await key("Enter", 13);
        await until(
          () =>
            evaluate(
              'document.querySelector("#workspace-java-server").textContent === "QA secondary"',
            ),
          "secondary server selection",
        );
        const provision = message(
          "Se instalará Temurin 25 al jugar.",
          "Temurin 25 will be installed when you play.",
        );
        await until(async () => (await runtime()) === provision, "Java plan changed");
        assert.equal(
          await evaluate('document.querySelector("#workspace-java-server").textContent'),
          "QA secondary",
        );
        assert.equal((await limits())[0], false, "Do not carry a heap draft to another server");
        assert.equal(
          await evaluate('document.querySelector("#workspace-java-memory").textContent'),
          message("Mínima: 1024 MiB", "Minimum: 1024 MiB"),
        );
        assert.equal(
          (await g1())[0],
          "automatic",
          "Do not carry a collector draft to another server",
        );
        assert.match(
          await evaluate('document.querySelector("#workspace-java-range").textContent'),
          />=25 <26/,
        );
        await assert.rejects(stat(join(profile, "runtimes")), { code: "ENOENT" });
        const architecture = process.arch === "arm64" ? "aarch64" : "x64";
        await fakeJava(join(profile, `runtimes/temurin-25-${architecture}`), 25);
        await click("#settingsNavAbout");
        await click("#settingsNavJava");
        await until(
          async () =>
            (await runtime()) ===
            message("Java 25 · Temurin gestionado", "Java 25 · managed Temurin"),
          "managed Java",
        );
        await key("Escape", 27);
        assert(await evaluate(`document.activeElement.matches('${trigger}')`));
        assert.match(await readFile(settings, "utf8"), /^maximum_mib = 3072$/m);
        assert.match(await readFile(settings, "utf8"), /^pause_millis = 65$/m);
        await open("#settingsNavJava");
        assert.equal((await limits())[0], false);
        await click("#workspace-heap-custom");
        await setLimits(1024, 2048);
        await waitForG1();
        await setG1("g1", 90, 10);
        await done();
        console.log(
          "PASS WebView2 information: Java plan, heap and G1 bounds, save and independent server selection.",
        );
      }
    } else if (suite.startsWith("channels")) {
      const trigger = "nav [data-sa-open=settings]";
      const toggle = '[name="allowPrerelease"]';
      const check = "#settingsUpdateActionButton";
      const install = "#settingsInstallUpdate";
      const open = async () => {
        await until(
          () => evaluate(`document.querySelector('${trigger}')?.checkVisibility()`),
          "Home ready",
        );
        await click(trigger);
        await click("#settingsNavLauncher");
      };
      const saveChoice = async () => {
        await click(toggle);
        await click("#settingsNavDone");
        await until(
          () => evaluate('document.querySelector("#settingsContainer").hidden'),
          "channel saved",
        );
      };
      const expectOffer = async (version) => {
        await click("#settingsNavUpdate");
        await click(check);
        await until(
          () => evaluate(`!document.querySelector("${check}").disabled`),
          "channel check",
        );
        const status = await evaluate(
          'document.querySelector("#settingsUpdateStatus").textContent',
        );
        assert(status.includes(version ? `${version} disponible` : "versión más reciente"), status);
        assert.equal(await evaluate(`document.querySelector("${install}").hidden`), !version);
      };
      await open();
      const restarted = state.endsWith("-restart");
      assert.equal(await evaluate(`document.querySelector('${toggle}').checked`), restarted);
      if (suite === "channels-preview") {
        await until(
          () =>
            evaluate(
              'document.querySelector("#settingsUpdateVersionValue").textContent === "0.0.1-beta.1"',
            ),
          "installed prerelease",
        );
        publishedVersion = "0.0.1";
        await expectOffer(previewVersion);
        assert.equal(previewRequests, 1);
      } else if (!restarted) {
        await capture("channel-settings", "#settingsTabLauncher");
        publishedVersion = "0.0.1-rc.1";
        await expectOffer(null);
        assert.equal(previewRequests, 0);
        await click("#settingsNavLauncher");
        await saveChoice();
        assert.match(await readFile(settings, "utf8"), /allow_prerelease = true/);
      } else {
        publishedVersion = "0.0.2";
        await expectOffer("0.0.2");
        publishedVersion = "0.0.1";
        await expectOffer(previewVersion);
        assert.equal(previewRequests, 2);
        await click("#settingsNavLauncher");
        await saveChoice();
        assert.equal(
          await evaluate(
            `window.__TAURI_INTERNALS__.invoke("install_launcher_update", {
            version: "${previewVersion}"
          }).then(() => false, error => String(error).includes("Vuelve a buscar"))`,
            true,
          ),
          true,
        );
        await open();
        assert(await evaluate(`document.querySelector("${install}").hidden`));
        await expectOffer("0.0.1");
        assert.equal(previewRequests, 2);
      }
      assert.equal(packageRequests, 0);
      console.log(
        `PASS WebView2 ${suite}/${state}: update channel policy without package downloads.`,
      );
    } else if (state === "updater") {
      if (!recovery && signedUpdate) {
        await mkdir(dirname(instanceOptions), { recursive: true });
        await writeFile(instanceOptions, "renderDistance:12\n");
        const files = await Promise.all(
          updateProfile.map(async (path) => [
            path,
            createHash("sha256")
              .update(await readFile(join(profile, path)))
              .digest("hex"),
          ]),
        );
        await writeFile(
          join(output, "expected-profile.json"),
          JSON.stringify(Object.fromEntries(files)),
        );
      }
      await until(
        () => evaluate('document.querySelector("[data-sa-open=settings]")?.checkVisibility()'),
        "Home ready",
      );
      await click("[data-sa-open=settings]");
      await click("#settingsNavUpdate");
      const readStatus = () =>
        evaluate('document.querySelector("#settingsUpdateStatus").textContent');
      const check = "#settingsUpdateActionButton";
      const install = "#settingsInstallUpdate";
      const installSigned = async (version) => {
        deliverSignedPackage = true;
        publishedVersion = version;
        await click(check);
        await until(
          async () => (await readStatus()).includes(`${version} disponible`),
          "signed update",
        );
        await click(install);
        await until(() => app.exitCode !== null, "launcher exit for NSIS");
        assert.equal(await exit, 0);
      };
      await click(check);
      await until(
        async () => (await readStatus()).includes("versión más reciente"),
        recovery ? "older version rejected" : "same version",
      );
      assert(await evaluate(`document.querySelector("${install}").hidden`));
      if (recovery) {
        await until(
          () =>
            evaluate(
              `document.querySelector("#settingsUpdateVersionValue").textContent === "${candidate}"`,
            ),
          "running the version to recover",
        );
        assert.equal(packageRequests, 0, "An older version must not be downloaded");
        await installSigned("0.0.2");
        assert.equal(packageRequests, 1);
        console.log(
          "PASS Windows updater: older version ignored; signed recovery offered at 0.0.2.",
        );
        return;
      }
      publishedVersion = candidate;
      await click(check);
      await until(async () => (await readStatus()).includes(`${candidate} disponible`), "new update");
      assert.equal(
        await evaluate('document.querySelector("#settingsUpdateNotes").textContent'),
        updateNotes,
      );
      assert.equal(
        await evaluate('document.querySelector("#settingsUpdateNotes").childElementCount'),
        0,
      );
      assert.equal(packageRequests, 0, "Checking must not download the update");
      await withGameLock(async () => {
        await click(install);
        await until(
          async () => (await readStatus()).includes("Cierra Minecraft"),
          "active game blocks update",
        );
        assert.equal(packageRequests, 0);
      });
      await click(check);
      await until(
        async () => (await readStatus()).includes(`${candidate} disponible`),
        "new update after game stops",
      );
      await click(install);
      await until(
        async () => (await readStatus()).includes("No se pudo verificar o instalar"),
        "unsigned update rejected",
      );
      assert.equal(packageRequests, 1);
      assert.equal(app.exitCode, null, "The launcher must survive a rejected update");
      assert(await evaluate(`document.querySelector("${install}").hidden`));
      console.log(
        "PASS Windows updater: same version, new version, explicit install and unsigned package rejection.",
      );
      if (signedUpdate) {
        await installSigned(candidate);
        assert.equal(packageRequests, 2);
      }
    } else if (state.startsWith("workspace")) {
      const workspace = "#settingsContainer";
      const active = () => evaluate("document.activeElement.id");
      const open = async (destination) => {
        const trigger = `[data-sa-open=${destination}]`;
        await until(
          () => evaluate(`document.querySelector('${trigger}')?.checkVisibility()`),
          "Home ready",
        );
        await evaluate(`document.querySelector('${trigger}').focus()`);
        await key("Enter", 13);
        assert(await evaluate(`!document.querySelector('${workspace}').hidden`));
      };
      const width = () => evaluate("document.querySelector('[name=width]').valueAsNumber");
      const optional = "input[type=checkbox][value]";
      const local = "#settingsDropinModsContent input";
      const instance = join(profile, "game", "instances", distro.servers[0].id);
      const modPath = join(instance, "mods");
      const config = join(instance, "config", "iris.properties");
      const shader = "#settingsShadersSelected";
      const shaderState = () => evaluate(`document.querySelector('${shader}').value`);
      const changeShader = (pack) =>
        evaluate(`(() => {
        const select = document.querySelector('${shader}');
        select.value = ${JSON.stringify(pack)};
        select.dispatchEvent(new Event("change"));
      })()`);
      if (state === "workspace-restart") {
        await open("settings");
        assert.equal(await width(), 1440);
        await key("Escape", 27);
        await open("mods");
        const persisted = JSON.parse(
          await readFile(join(output, "workspace-selection.json"), "utf8"),
        );
        assert.equal(
          await evaluate(
            `document.querySelector(${JSON.stringify(`${optional}[value="${persisted.id}"]`)}).checked`,
          ),
          persisted.enabled,
        );
        await until(
          () => evaluate(`document.querySelector('${local}')?.checked === false`),
          "local mod remained disabled after restart",
        );
        await until(async () => (await shaderState()) === "fixture.zip", "shader restored");
        await changeShader("");
        await until(
          async () => /enableShaders=false/.test(await readFile(config, "utf8")),
          "shaders disabled",
        );
        assert.match(await readFile(config, "utf8"), /shaderPack=fixture\.zip/);
        await key("Escape", 27);
        console.log("PASS WebView2 restart: window size and optional module persisted.");
      } else {
        const initialSettings = await readFile(settings, "utf8");
        await open("account");
        await capture("account", "#settingsTabAccount");
        assert.equal(await active(), "settingsNavAccount");
        assert.equal(
          await evaluate('document.querySelector("#settingsAccountName").textContent'),
          "ArcadeQA",
        );
        await click("#settingsManageAccounts");
        assert.equal(await active(), "account");
        await key("Escape", 27);
        await until(
          async () => (await active()) === "settingsManageAccounts",
          "account focus restored",
        );
        await key("Escape", 27);
        await until(
          () => evaluate('document.activeElement.matches("[data-sa-open=account]")'),
          "workspace returned focus to Account",
        );
        await open("settings");
        await capture("settings", "#settingsTabMinecraft");
        assert(
          await evaluate(`(() => {
            const input = document.querySelector('[name=launchDetached]');
            const hint = document.getElementById(input.getAttribute('aria-describedby'));
            const label = document.getElementById(input.getAttribute('aria-labelledby'));
            return hint.checkVisibility() && hint.getBoundingClientRect().top >=
              label.getBoundingClientRect().bottom;
          })()`),
          "Detached mode must explain the closing behavior below its label",
        );
        await key("End", 35);
        assert.equal(await active(), "settingsNavUpdate");
        await key("ArrowDown", 40);
        assert.equal(await active(), "settingsNavAccount");
        await evaluate("document.querySelector('[name=width]').value = 0");
        await click("#settingsNavDone");
        assert(await evaluate('document.activeElement.matches("[name=width]")'));
        assert.equal(await readFile(settings, "utf8"), initialSettings);
        await key("Escape", 27);
        assert(await evaluate('document.activeElement.matches("[data-sa-open=settings]")'));
        await open("settings");
        assert.notEqual(await width(), 0);
        await evaluate("document.querySelector('[name=width]').value = 1440");
        await click("#settingsNavDone");
        await until(
          () => evaluate('document.querySelector("#settingsContainer").hidden'),
          "settings saved",
        );
        assert.match(await readFile(settings, "utf8"), /^width = 1440$/m);
        await open("mods");
        assert.deepEqual(
          await evaluate(`[...document.querySelectorAll('.serverListingInfo span:not([hidden])')]
            .map(element => element.textContent)`),
          [distro.servers[0].minecraftVersion, distro.servers[0].version].filter(Boolean),
          "List Minecraft and pack versions separately",
        );
        assert.deepEqual(
          await evaluate(`[...document.querySelectorAll("#settingsTabMods [data-content-folder]")]
            .filter(button => !button.disabled).map(button => button.dataset.contentFolder)`),
          ["mods", "shaderpacks"],
        );
        for (const [serverId, content] of [
          ["stale-instance", "mods"],
          [distro.servers[0].id, "../common"],
        ]) {
          assert(
            await evaluate(
              `window.__TAURI_INTERNALS__.invoke("open_arcade_content_folder",
              ${JSON.stringify({ serverId, content })}).then(() => false, () => true)`,
              true,
            ),
          );
        }
        await assert.rejects(stat(join(profile, "game/instances")), { code: "ENOENT" });
        await mkdir(modPath, { recursive: true });
        await writeFile(join(modPath, "fixture.jar"), "synthetic fixture, never launched");
        await mkdir(join(instance, "shaderpacks"));
        await writeFile(
          join(instance, "shaderpacks", "fixture.zip"),
          "synthetic fixture, never launched",
        );
        await mkdir(join(instance, "config"));
        await writeFile(config, "colorSpace=SRGB\n");
        await evaluate('window.dispatchEvent(new Event("focus"))');
        await until(
          () => evaluate(`document.querySelector('${local}')?.checked`),
          "local mod control",
        );
        await until(
          () =>
            evaluate(`!!document.querySelector('${shader}:enabled option[value="fixture.zip"]')`),
          "Iris shader pack control",
        );
        await changeShader("fixture.zip");
        await until(
          async () => /enableShaders=true/.test(await readFile(config, "utf8")),
          "shader enabled",
        );
        assert.match(await readFile(config, "utf8"), /colorSpace=SRGB/);
        await click(local);
        await until(
          () => stat(join(modPath, "fixture.jar.disabled")).catch(() => false),
          "local mod disabled on disk",
        );
        await assert.rejects(stat(join(modPath, "fixture.jar")), { code: "ENOENT" });
        await capture("mods", "#settingsTabMods");
        await click(".settingsSwitchServerButton");
        assert(await evaluate('document.querySelector(".arcade-servers").open'));
        await key("Escape", 27);
        await until(
          () => evaluate('document.activeElement.matches(".settingsSwitchServerButton")'),
          "server picker focus restored within Mods",
        );
        const control = `#settingsOptModsContent ${optional}`;
        const selection = await evaluate(`(() => {
          const input = document.querySelector('${control}');
          input.focus();
          return {id: input.value, enabled: !input.checked};
        })()`);
        await key(" ", 32);
        await until(
          () =>
            evaluate(
              'document.querySelector(".workspace-status").textContent === "Selección guardada."',
            ),
          "mod saved",
        );
        assert.equal(await evaluate("document.activeElement.value"), selection.id);
        assert.equal(await evaluate("document.activeElement.checked"), selection.enabled);
        await writeFile(join(output, "workspace-selection.json"), JSON.stringify(selection));
        await key("Escape", 27);
        assert(await evaluate('document.activeElement.matches("[data-sa-open=mods]")'));
      }
    } else if (state.startsWith("themes")) {
      const panel = ".squad-arcade";
      const trigger = "[data-sa-theme-trigger]";
      const selected = () => evaluate('document.querySelector(".squad-arcade").dataset.theme');
      await until(
        () => evaluate('document.querySelector("[data-sa-play]:enabled")?.checkVisibility()'),
        "Home ready",
      );
      if (state === "themes-restart") {
        assert.equal(await selected(), "nether");
        console.log("PASS WebView2 themes: Nether restored after restarting.");
      } else {
        const tauri = JSON.parse(await readFile("src-tauri/tauri.conf.json", "utf8"));
        const cargo = await readFile("src-tauri/Cargo.toml", "utf8");
        const version = tauri.version ?? cargo.match(/^version = "(.*)"$/m)?.[1];
        assert(version);
        const colors = new Set();
        const getBackdrop = () => evaluate("getComputedStyle(document.body).backgroundImage");
        const backdrop = await getBackdrop();
        assert.match(backdrop, /url\(".*\.jpg"\)/);
        assert(await evaluate(`(async () => {
          const image = new Image();
          image.src = ${JSON.stringify(backdrop.slice(5, -2))};
          await image.decode();
          return image.naturalWidth > 0;
        })()`));
        assert.equal(await selected(), "overworld");
        for (const theme of ["creeper", "ender", "overworld", "nether"]) {
          const previous = await selected();
          await click(trigger);
          assert.equal(await evaluate("document.activeElement.dataset.saTheme"), previous);
          await click(`[data-sa-theme="${theme}"]`);
          await until(async () => (await selected()) === theme, `selected ${theme}`);
          assert.equal(await getBackdrop(), backdrop, "Changing themes keeps the startup background");
          colors.add(
            await evaluate(
              'getComputedStyle(document.querySelector(".squad-arcade")).getPropertyValue("--sa-primary")',
            ),
          );
          assert.equal(
            await evaluate(
              'document.querySelector("[data-sa-theme][aria-checked=true]").dataset.saTheme',
            ),
            theme,
          );
          await key("Escape", 27);
          await until(
            () => evaluate(`document.activeElement.matches('${trigger}')`),
            "focus returned from themes",
          );
          const screen = `theme-${theme}`;
          await capture(screen, panel);
          const metrics = JSON.parse(
            await readFile(join(output, `webview-${screen}.json`), "utf8"),
          );
          assert.equal(metrics.badge, `v${version}`);
          assert(
            metrics.play.every((value, index) => Math.abs(value - [22, 420, 936, 84][index]) <= 1),
          );
        }
        assert.equal(colors.size, 4, "Each theme must have a distinct primary color");
        assert.match(await readFile(settings, "utf8"), /^theme = "nether"$/m);
        console.log(
          "PASS WebView2 themes: four colors, keyboard focus, stable Play and native version badge.",
        );
      }
    } else if (state.startsWith("intro")) {
      const panel = "#welcomeContainer[data-final]:has([data-sai-continue]:enabled)";
      const normalMotion = state === "intro-normal";
      if (normalMotion) {
        await request("Emulation.setEmulatedMedia", {
          features: [{ name: "prefers-reduced-motion", value: "no-preference" }],
        });
      }
      await capture(state, panel);
      if (suite === "intro") {
        const checkIntro = async (screen) => {
          const metrics = JSON.parse(
            await readFile(join(output, `webview-${screen}.json`), "utf8"),
          );
          const [first, second] = metrics.brand;
          assert(second[1] - first[1] >= 24, "MCSQUAD and ARCADE must occupy separate lines");
          assert.equal(metrics.surface[1], 22, "The frame must not cover the intro");
          assert.equal(metrics.frameTitle[0], 12, "Frame title left inset");
          assert.equal(metrics.frameButtons[2], 117, "Three 39 px frame controls");
          assert.equal(metrics.frameBackground, "rgba(0, 0, 0, 0.5)", "Ready intro dims the frame");
          if (screen !== "intro-compact") {
            assert(metrics.continue[2] >= 190, "Match the reference's desktop Continue width");
          }
          assert(
            metrics.continue[1] + metrics.continue[3] < metrics.optOut[1],
            "Continue must not overlap the opt-out",
          );
        };
        await checkIntro(state);
        assert.equal(
          await evaluate('matchMedia("(prefers-reduced-motion: reduce)").matches'),
          !normalMotion,
        );
        if (!normalMotion) {
          await request("Emulation.setDeviceMetricsOverride", {
            width: 520,
            height: 400,
            deviceScaleFactor: 1.25,
            mobile: false,
          });
          await evaluate(
            "new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))",
            true,
          );
          await capture("intro-compact", panel, [520, 400, 1.25]);
          await checkIntro("intro-compact");
          await request("Emulation.clearDeviceMetricsOverride", {});
          await evaluate(
            "new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true))))",
            true,
          );
        }
        await click("[data-sai-opt-out]");
        await evaluate('document.querySelector("[data-sai-continue]").focus()');
        await key("Enter", 13);
        await until(
          () => evaluate('document.querySelector(".arcade-login").checkVisibility()'),
          "access after continuing",
        );
        assert.match(await readFile(settings, "utf8"), /^show_intro = false$/m);
        console.log(
          `PASS WebView2 ${state}: reference layout, Continue by keyboard and opt-out saved.`,
        );
      }
    } else if (state.startsWith("server")) {
      const opener = "[data-sa-select-server]";
      const modal = ".arcade-servers";
      const selected = () => evaluate(`document.querySelector('${modal} input:checked')?.value`);
      const open = async () => {
        await evaluate(`document.querySelector('${opener}').focus()`);
        await key("Enter", 13);
        assert(await evaluate(`document.querySelector('${modal}').open`));
      };
      await until(
        () => evaluate(`document.querySelector('${opener}')?.checkVisibility()`),
        "Home ready",
      );
      await open();
      if (state === "server") {
        await until(
          () =>
            evaluate(`(() => { const img = document.querySelector('${modal}[open] .arcade-server-card img');
            return img?.complete && img.naturalWidth > 0 && new URL(img.currentSrc).origin === location.origin })()`),
          "local icon fallback in server selector",
        );
        await capture("server", `${modal}[open]`);
      } else if (state === "server-restart") {
        assert.equal(await selected(), serverId);
        assert.equal(await evaluate("document.activeElement.value"), serverId);
        console.log("PASS WebView2 restart: saved server card selected and focused.");
      } else {
        const before = await readFile(settings, "utf8");
        const waitForFocus = () =>
          until(
            () =>
              evaluate(`!document.querySelector('${modal}').open &&
              document.activeElement === document.querySelector('${opener}')`),
            "focus back on server picker",
          );
        for (const cancel of ["button", "escape"]) {
          await key("ArrowDown", 40);
          assert.equal(await selected(), serverId);
          assert.equal(await readFile(settings, "utf8"), before);
          if (cancel === "button") await click(`${modal} [value=cancel]`);
          else await key("Escape", 27);
          await waitForFocus();
          assert.equal(await readFile(settings, "utf8"), before);
          await open();
          assert.equal(await selected(), "AxiosMC-1.21.1");
        }
        await key("ArrowDown", 40);
        assert.equal(await selected(), serverId);
        await key("Tab", 9);
        assert.equal(await evaluate("document.activeElement.value"), "confirm");
        await key("Enter", 13);
        await until(
          async () => /^selected_server = "qa-secondary"$/m.test(await readFile(settings, "utf8")),
          "confirmed server persisted",
        );
        await waitForFocus();
        assert.equal(
          await evaluate('document.querySelector("[data-sa-server-name]").textContent'),
          "QA secondary",
        );
        assert.deepEqual(
          await evaluate(
            `Promise.all(["AxiosMC-1.21.1", "qa-secondary"].map(serverId =>
              window.__TAURI_INTERNALS__.invoke("get_server_status", {serverId})
                .then(value => ["ok", value], () => ["rejected"])
            ))`,
            true,
          ),
          [["rejected"], ["ok", null]],
          "Native status rejects a stale selection and never connects to the fixture's local address",
        );
        await until(
          () =>
            evaluate('document.querySelector("[data-sa-status]").textContent === "Sin conexión"'),
          "offline server status",
        );
        assert.equal(
          await evaluate('document.querySelector("[data-sa-players]").textContent'),
          "--",
        );
        console.log(
          "PASS WebView2 server: draft and both cancels unchanged; confirm saved and restored focus.",
        );
      }
    } else if (state === "keyboard") {
      await until(
        () => evaluate('document.querySelector("#open-saved-accounts")?.checkVisibility()'),
        "saved accounts available",
      );
      const active = () => evaluate("document.activeElement.id");
      await evaluate('document.querySelector(".arcade-frame [data-close]").focus()');
      await key("Tab", 9);
      assert.equal(await active(), "sign-in");
      assert(await evaluate('document.activeElement.matches(":focus-visible")'));
      await key("Tab", 9);
      assert.equal(await active(), "open-saved-accounts");
      await key("Enter", 13);
      assert(await evaluate('document.querySelector("#account-dialog").open'));
      assert.equal(await active(), "account");
      await key("Escape", 27);
      await until(
        async () =>
          (await evaluate('!document.querySelector("#account-dialog").open')) &&
          (await active()) === "open-saved-accounts",
        "focus restored to saved accounts",
      );
      assert(await evaluate('document.querySelector(".arcade-access").checkVisibility()'));
      console.log(
        "PASS WebView2 keyboard: Tab Microsoft → saved accounts; Enter opened; Escape restored focus.",
      );
    } else if (state === "unbacked") {
      await capture(state, ".arcade-login");
      assert.equal(
        await readFile(settings, "utf8"),
        "[game]\nauto_connect = false\n[launcher]\nshow_intro = false\n",
      );
      assert.deepEqual(await readFile(`${settings}.bak`), await readFile(settings));
      assert(await evaluate('document.querySelector("#settings-recovery").hidden'));
    } else if (state === "startup-rejected" || suite === "settings-recovery") {
      const panel = "#settings-recovery";
      await capture(state, panel);
      const restored = state === "restored";
      const english = (await evaluate("document.documentElement.lang")) === "en";
      assert.equal(
        await evaluate('document.querySelector("#recovery-action").textContent'),
        restored
          ? english
            ? "Continue"
            : "Continuar"
          : english
            ? "Reset settings"
            : "Restablecer ajustes",
      );
      assert(
        await evaluate(
          `document.activeElement.matches("#settings-recovery ${restored ? "#recovery-action" : "[data-close]"}")`,
        ),
      );
      assert.equal(
        await readFile(settings, "utf8"),
        restored ? "[launcher]\nshow_intro = false\n" : "[malformed",
      );
      if (state === "startup-rejected" || state === "declined") {
        await key("Enter", 13);
      } else {
        const before = await readFile(registry);
        await click("#recovery-action");
        await until(
          () =>
            evaluate(
              `document.querySelector("${restored ? ".arcade-login" : "#welcomeContainer"}")?.checkVisibility()`,
            ),
          "startup resumed after settings recovery",
        );
        assert.deepEqual(await readFile(registry), before);
        assert.equal(
          await readFile(`${settings}.damaged.${restored ? 0 : 1}`, "utf8"),
          "[malformed",
        );
        if (!restored) {
          assert.equal(await readFile(`${settings}.bak.damaged.0`, "utf8"), "[bad backup");
          assert.deepEqual(await readFile(settings), await readFile(`${settings}.bak`));
        }
      }
    } else if (suite === "errors") {
      const modal = ".startup-error:not([hidden])";
      await capture(state, modal);
      assert(await evaluate('document.querySelector("#startup-status").hidden'));
      assert(await evaluate('document.activeElement.matches(".startup-error [data-close]")'));
      assert.equal(
        await evaluate('document.activeElement.getAttribute("aria-describedby")'),
        "error-heading error-diagnostic",
      );
      const metrics = JSON.parse(await readFile(join(output, `webview-${state}.json`), "utf8"));
      const reference = JSON.parse(await readFile(join(output, "electron-fatal.json"), "utf8"));
      assert.deepEqual(
        [metrics.text[0], metrics.text.slice(1, -1).join("\n\n"), metrics.text.at(-1)],
        reference.text,
      );
      for (const part of ["surface", "close"]) {
        assert(
          metrics[part].every((value, index) => Math.abs(value - reference[part][index]) <= 1),
          `Fatal screen ${part} must match the Electron reference within 1 CSS px`,
        );
      }
      await key("Enter", 13);
    } else {
      await capture(state, state === "fatal" ? ".startup-error" : ".arcade-login");
    }
    if (suite !== "errors" && state !== "declined")
      await click(".arcade-frame [data-close]").catch(() => {});
    assert.equal(await Promise.race([exit, delay(5000, "timeout", { ref: false })]), 0);
    if (state === "declined" || state === "startup-rejected") {
      assert.equal(await readFile(settings, "utf8"), "[malformed");
      assert.equal(await readFile(`${settings}.bak`, "utf8"), "[bad backup");
      await assert.rejects(stat(`${settings}.damaged.0`), { code: "ENOENT" });
    }
    if (suite === "settings-recovery") {
      assert.equal(await readFile(savedGame, "utf8"), savedGameFixture);
      console.log(`PASS WebView2 recovery: ${state}`);
    }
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
  if (updateServer) {
    await new Promise((resolve, reject) => {
      updateServer.once("error", reject);
      updateServer.listen(8453, "127.0.0.1", resolve);
    });
  }
  const states =
    suite === "picker"
      ? ["picker", "picker-restart"]
      : suite === "info"
        ? ["info", "info-restart"]
        : suite === "errors"
          ? ["fatal", "startup-rejected"]
          : suite === "workspace"
            ? ["workspace", "workspace-restart"]
            : suite === "server"
              ? ["server", "server-flow", "server-restart"]
              : suite === "access"
                ? ["signed-out", "keyboard"]
                : suite === "launch-progress"
                  ? [
                      "launch-supervised",
                      "launch-detached",
                      "launch-cancel-supervised",
                      "launch-cancel-detached",
                    ]
                  : suite === "status-live"
                    ? ["status-live"]
                    : ["ready", "signed-out", "intro", "fatal"];
  if (installed && !signedUpdate) await captureSuite("package-signed-out");
  const scenarios = {
    performance: Array(6).fill("signed-out"),
    intro: ["intro", "intro-normal"],
    themes: ["themes", "themes-restart"],
    "settings-recovery": ["unbacked", "declined", "restored", "reset"],
    updater: ["updater"],
    channels: ["updater", "updater-restart"],
    "channels-preview": ["updater"],
  };
  for (const state of scenarios[suite] ?? states) await captureSuite(state);
} finally {
  updateServer?.close();
  connections.forEach((connection) => connection.destroy());
  proxy.close();
}
