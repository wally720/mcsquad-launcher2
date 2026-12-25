import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const [reference, candidate] = process.argv.slice(2);
assert(reference, "Usage: node tests/arcade-port-baseline.mjs <reference-dir> [port-dir]");

const [title, description] = (
  await readFile(new URL("arcade-visual-fixture.txt", import.meta.url), "utf8")
).split(/\r?\n/);
const zones = ["marquee", "game", "player", "play", "footer"];

async function readCapture(directory, name) {
  const stem = join(directory, name);
  const view = JSON.parse(await readFile(stem + ".json", "utf8"));
  const png = await readFile(stem + ".png");
  assert.equal(png.subarray(0, 16).toString("hex"), "89504e470d0a1a0a0000000d49484452");
  assert.deepEqual([png.readUInt32BE(16), png.readUInt32BE(20)], [1225, 690], name);
  assert.deepEqual(view.viewport, [980, 552, 1.25], name);
  assert.equal(view.title.toLowerCase(), title.toLowerCase(), name);
  assert.equal(view.description, description, name);
  assert.equal(view.playerName, "ArcadeQA", name);
  for (const zone of zones) {
    const rect = view[zone];
    assert(
      Array.isArray(rect) && rect.length === 4 && rect.every(Number.isFinite),
      `${name}: invalid ${zone} rectangle`,
    );
    assert(rect[2] > 0 && rect[3] > 0, `${name}: empty ${zone} rectangle`);
  }
  assert(
    view.play.every((value, i) => Math.abs(value - [22, 420, 936, 84][i]) <= 1),
    `${name}: play rectangle ${view.play}`,
  );
  return view;
}

for (const motion of ["no-preference", "reduce"]) {
  const baseline = await readCapture(reference, `electron-${motion}`);
  if (!candidate) continue;
  const port = await readCapture(candidate, `ready-${motion}`);
  assert.deepEqual(port.scroll, port.viewport.slice(0, 2), motion);
  const deltas = Object.fromEntries(
    zones.map((zone) => [zone, port[zone].map((value, i) => value - baseline[zone][i])]),
  );
  console.log(JSON.stringify({ motion, deltas }));
}

console.log(
  candidate ? "Geometry check passed; visual review required." : "Reference fixture verified.",
);
