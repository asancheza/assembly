import { spawnSync } from "node:child_process";
import { mkdir, readFile, copyFile, stat } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const manifest = await readFile(path.join(root, "Cargo.toml"), "utf8");
const pins = [...manifest.matchAll(/^resh-(?:core|web) = .*rev = "([a-f0-9]{40})"/gm)].map((m) => m[1]);
if (pins.length !== 2 || pins[0] !== pins[1]) throw new Error("Resh dependencies must share one immutable revision.");
const revision = pins[0];
const cache = path.join(root, ".cache", "resh");
const output = path.join(root, "web", "resh");

function run(program, args, cwd, capture = false) {
  const result = spawnSync(program, args, { cwd, encoding: "utf8", stdio: capture ? "pipe" : "inherit" });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error(`${program} failed (${result.status}): ${result.stderr || ""}`);
  return result.stdout?.trim();
}

await mkdir(path.dirname(cache), { recursive: true });
let exists;
try { exists = (await stat(cache)).isDirectory(); }
catch (error) { if (error.code !== "ENOENT") throw error; exists = false; }
if (!exists) {
  run("git", ["clone", "--filter=blob:none", "--no-checkout", "https://github.com/asancheza/resh.git", cache], root);
  run("git", ["checkout", "--detach", revision], cache);
}
if (run("git", ["rev-parse", "HEAD"], cache, true) !== revision) {
  throw new Error("Cached Resh revision differs from Cargo.toml. Move .cache/resh aside and rebuild.");
}
if (run("git", ["status", "--porcelain", "--untracked-files=normal"], cache, true)) {
  throw new Error("Cached Resh has local changes. Preserve them and move .cache/resh aside before rebuilding.");
}
run("npm", ["ci", "--no-audit", "--no-fund"], path.join(cache, "ui"));
run("npm", ["run", "build"], path.join(cache, "ui"));
await mkdir(output, { recursive: true });
for (const name of ["resh-ui.js", "resh-ui.js.LEGAL.txt", "resh-ui.css", "ghostty-vt.wasm", "Ghostty-LICENSE"]) {
  await copyFile(path.join(cache, "ui", "dist", name), path.join(output, name));
}
await copyFile(path.join(cache, "LICENSE"), path.join(output, "Resh-LICENSE"));
console.log(`Built local Resh assets from ${revision}. No terminal server was started.`);
