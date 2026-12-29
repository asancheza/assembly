import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import { once } from "node:events";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const root = fileURLToPath(new URL("../../", import.meta.url));

async function server(terminal = false) {
  const token = randomBytes(32).toString("hex");
  const process = spawn(path.join(root, "target/debug/assembly"),
    ["web", "--port", "0", "--workspace", root, ...(terminal ? ["--terminal"] : [])],
    { cwd: root, env: { ...globalThis.process.env, RESH_BEARER_TOKEN: token }, stdio: ["ignore", "pipe", "pipe"] });
  let errors = "";
  process.stderr.on("data", (chunk) => { errors += chunk; });
  const url = await new Promise((resolve, reject) => {
    const timer = setTimeout(() => { process.kill("SIGINT"); reject(new Error("Server startup timed out")); }, 10000);
    let output = "";
    process.stdout.on("data", (chunk) => {
      output += chunk;
      const match = output.match(/Assembly: (http:\/\/127\.0\.0\.1:\d+)/);
      if (match) { clearTimeout(timer); resolve(match[1]); }
    });
    process.once("error", (error) => { clearTimeout(timer); reject(error); });
    process.once("exit", () => { clearTimeout(timer); reject(new Error(`Server exited during startup: ${errors}`)); });
  });
  return { url, token, async close() {
    if (process.exitCode === null && process.signalCode === null) {
      const ended = once(process, "exit");
      process.kill("SIGINT");
      await ended;
    }
    assert.equal(errors, "");
  }};
}

test("C syntax preserves source while highlighting comments, literals, types and calls in both themes", async () => {
  const host = await server();
  const browser = await chromium.launch({ headless: true });
  const source = String.raw`#include "common.h"
/* "return 99" is a comment.
 * SYS_write(1) remains a comment across lines.
 */
#define LIMIT 0x10UL
static int example(int value2) {
    const char *label = "quote: \" <b>literal</b> & // text";
    char quote = '\'';
    double scale = .5e+2;
    // Continued comment \
    return 88;
    return syscall(SYS_write, 1U, label, LIMIT);
}
`;
  try {
    const page = await browser.newPage();
    await page.route("**/api/catalog", async (route) => {
      const response = await route.fetch();
      const data = await response.json();
      data.lessons[0].c_source = source;
      await route.fulfill({ response, json: data });
    });
    await page.goto(host.url);
    await page.locator("#commands a").last().waitFor();
    await page.locator("#tab-c").click();
    const rendered = await page.locator("#panel .code-line").evaluateAll((lines) =>
      lines.map((line) => [...line.childNodes].slice(1).map((node) => node.textContent).join("")).join("\n"));
    assert.equal(rendered, source.trimEnd());
    assert.deepEqual(await page.locator(".c-directive").allTextContents(), ["#include", "#define"]);
    assert.ok((await page.locator(".c-type").allTextContents()).includes("int"));
    assert.ok((await page.locator(".c-function").allTextContents()).includes("syscall"));
    assert.ok((await page.locator(".c-constant").allTextContents()).includes("SYS_write"));
    assert.deepEqual(await page.locator(".c-number").allTextContents(), ["0x10UL", ".5e+2", "1U"]);
    const comments = (await page.locator(".c-comment").allTextContents()).join("\n");
    assert.match(comments, /across lines/);
    assert.match(comments, /return 88/);
    assert.ok(!comments.includes("#define"));
    const strings = await page.locator(".c-string").allTextContents();
    assert.ok(strings.some((text) => text.includes('<b>literal</b> & // text')));
    assert.ok(strings.includes("'\\''"));
    assert.equal(await page.locator("#panel code b").count(), 0);
    assert.equal(await page.locator(".c-comment .c-keyword, .c-string .c-keyword").count(), 0);
    const dark = await page.locator(".c-keyword").first().evaluate((node) => getComputedStyle(node).color);
    const plain = await page.locator("#panel code").evaluate((node) => getComputedStyle(node).color);
    assert.notEqual(dark, plain);
    await page.getByRole("button", { name: "Switch to light theme" }).click();
    const light = await page.locator(".c-keyword").first().evaluate((node) => getComputedStyle(node).color);
    assert.notEqual(dark, light);
    assert.notEqual(light, await page.locator("#panel code").evaluate((node) => getComputedStyle(node).color));
    await page.evaluate(() => {
      Object.defineProperty(navigator, "clipboard", { configurable: true, value: {
        async writeText(text) { window.copiedSource = text; },
      } });
    });
    await page.getByRole("button", { name: "Copy source", exact: true }).click();
    assert.equal(await page.evaluate(() => window.copiedSource), source);
  } finally {
    await browser.close();
    await host.close();
  }
});

test("catalog navigation, source, recipes, progress, keyboard and mobile layout", { timeout: 30000 }, async () => {
  const host = await server();
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 1000 } });
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto(host.url);
    await page.locator("#commands a").last().waitFor();
    assert.equal(await page.locator("#commands a").count(), 50);
    const darkCode = await page.locator(".code-card").evaluate((node) => getComputedStyle(node).backgroundColor);
    await page.getByRole("button", { name: "Switch to light theme" }).click();
    assert.notEqual(await page.locator(".code-card").evaluate((node) => getComputedStyle(node).backgroundColor), darkCode);
    await page.reload();
    await page.locator("#commands a").last().waitFor();
    assert.equal(await page.locator("html").getAttribute("data-theme"), "light");
    await page.getByRole("button", { name: "Switch to dark theme" }).click();
    assert.equal(await page.locator("#lesson-command").textContent(), "echo");
    assert.equal(await page.locator(".part-step").count(), 3);
    const first = await page.locator("#panel code").textContent();
    assert.ok(!first.includes(".newline:"));
    await page.getByRole("button", { name: "Next part", exact: true }).click();
    assert.match(await page.locator("#panel code").textContent(), /call strlen/);
    assert.ok(!first.includes("call strlen"));
    assert.match(await page.locator(".part-explanation").textContent(), /byte length/);
    await page.getByRole("button", { name: "Previous part", exact: true }).click();
    await page.getByRole("button", { name: "Compare with C", exact: true }).click();
    assert.equal(await page.locator("#tab-c").getAttribute("aria-selected"), "true");
    assert.match(await page.locator("#panel code").textContent(), /text\(argv\[i\]\)/);
    assert.match(await page.locator("#panel").textContent(), /returns -1 and sets errno/);
    await page.getByRole("button", { name: "common.h / shared helpers", exact: true }).click();
    assert.match(await page.locator("#panel code").textContent(), /SYS_write/);
    await page.getByRole("button", { name: "echo.c", exact: true }).click();
    await page.getByRole("button", { name: "Explore syscall map", exact: true }).click();
    assert.equal(await page.locator(".syscall-card").count(), 2);
    assert.match(await page.locator('[data-syscall="write"]').textContent(), /rsi: byte buffer address/);
    await page.locator("#tab-lesson").click();
    await page.keyboard.press("/");
    await page.keyboard.type("getdents");
    assert.equal(await page.locator("#commands a").count(), 1);
    await page.locator("#commands a").click();
    await page.waitForFunction(() => document.querySelector("#lesson-command").textContent === "ls");
    assert.equal(await page.locator("#lesson-command").textContent(), "ls");
    await page.locator(".skip").focus();
    await page.keyboard.press("Enter");
    assert.equal(await page.evaluate(() => document.activeElement.id), "content");
    assert.equal(await page.locator("#lesson-command").textContent(), "ls");
    await page.locator("#search").fill("");
    await page.locator("#category").selectOption("System");
    assert.equal(await page.locator("#commands a").count(), 8);
    await page.locator("#category").selectOption("Binary");
    assert.equal(await page.locator("#commands a").count(), 4);
    await page.locator('#commands a[href="#cmp"]').click();
    await page.waitForFunction(() => document.querySelector("#lesson-command").textContent === "cmp");
    assert.equal(await page.locator("#level").textContent(), "Advanced");
    assert.match(await page.locator(".explanation").textContent(), /MAP_PRIVATE/);
    await page.locator("#category").selectOption("");
    await page.locator('#commands a[href="#ls"]').click();
    await page.waitForFunction(() => document.querySelector("#lesson-command").textContent === "ls");
    await page.locator("#tab-source").click();
    assert.match(await page.locator("#panel code").textContent(), /SYS_getdents64/);
    await page.getByRole("button", { name: "common.inc / shared runtime", exact: true }).click();
    assert.match(await page.locator("#panel code").textContent(), /_start:/);
    await page.locator("#tab-run").click();
    assert.equal(await page.locator("#panel .shell").first().textContent(), "make");
    await page.getByRole("button", { name: "Prepare in Resh", exact: true }).first().click();
    assert.match(await page.locator("#terminal-help").textContent(), /Execution is off/);
    assert.equal(await page.locator("canvas").count(), 0);
    await page.locator("#hide-terminal").click();
    await page.locator("#complete").click();
    assert.equal(await page.locator("#complete").getAttribute("aria-pressed"), "true");
    await page.reload();
    await page.locator("#commands a").last().waitFor();
    assert.equal(await page.locator("#complete").getAttribute("aria-pressed"), "true");
    await page.locator("#tab-lesson").focus();
    await page.keyboard.press("End");
    assert.equal(await page.locator("#tab-foundations").getAttribute("aria-selected"), "true");
    assert.match(await page.locator("#panel").textContent(), /syscall instruction destroys rcx and r11/);
    await page.locator("#search").fill("not-a-command");
    assert.match(await page.locator("#commands").textContent(), /No matching/);
    await page.locator("#search").fill("");
    await page.goto(`${host.url}/#not-a-real-lesson`);
    await page.locator("#commands a").last().waitFor();
    assert.equal(await page.locator("#lesson-command").textContent(), "echo");
    await page.setViewportSize({ width: 390, height: 844 });
    await page.locator("#tab-source").click();
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    for (const section of ["c", "syscalls"]) {
      await page.locator(`#tab-${section}`).click();
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    }
    await page.setViewportSize({ width: 1440, height: 1000 });
    await page.goto(`${host.url}/#echo`);
    await page.locator("#tab-lesson").click();
    await page.evaluate(() => {
      document.querySelector("#notice").classList.remove("visible");
      window.scrollTo(0, 0);
    });
    const output = globalThis.process.env.ASSEMBLY_SCREENSHOT;
    if (output) await page.screenshot({ path: output });
    const light = globalThis.process.env.ASSEMBLY_LIGHT_SCREENSHOT;
    if (light) {
      await page.getByRole("button", { name: "Switch to light theme" }).click();
      await page.screenshot({ path: light });
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
    await host.close();
  }
});

async function pagesServer() {
  const server = createServer(async (request, response) => {
    const pathname = new URL(request.url, "http://127.0.0.1").pathname;
    if (!pathname.startsWith("/assembly/")) { response.writeHead(404).end(); return; }
    const relative = pathname.slice("/assembly/".length) + (pathname.endsWith("/") ? "index.html" : "");
    const target = path.resolve(root, "docs", relative);
    if (!target.startsWith(path.join(root, "docs") + path.sep)) { response.writeHead(403).end(); return; }
    try {
      const body = await readFile(target);
      const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".png": "image/png", ".woff2": "font/woff2" };
      response.writeHead(200, { "Content-Type": types[path.extname(target)] || "application/octet-stream" }).end(body);
    } catch (error) {
      if (error.code === "ENOENT") response.writeHead(404).end();
      else { response.writeHead(500).end(); console.error(error); }
    }
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  return { url: `http://127.0.0.1:${server.address().port}/assembly/`, close: () => new Promise((resolve) => server.close(resolve)) };
}

test("Pages home links to a subpath-safe, read-only catalog with fifty guided lessons", { timeout: 60000 }, async () => {
  const host = await pagesServer();
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 1000 } });
    const errors = [];
    const requests = [];
    const failures = [];
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("request", (request) => requests.push(request.url()));
    page.on("response", (response) => { if (response.status() >= 400) failures.push(response.url()); });
    await page.route("**/catalog/app.js", (route) => route.fulfill({
      contentType: "text/javascript",
      body: 'throw new Error("Stale unversioned application was loaded");',
    }));
    await page.goto(host.url);
    assert.match(await page.title(), /without the magic/i);
    const darkPreview = await page.locator(".product-frame img").getAttribute("src");
    await page.getByRole("button", { name: "Switch to light theme" }).click();
    assert.notEqual(await page.locator(".product-frame img").getAttribute("src"), darkPreview);
    assert.equal(await page.locator("html").getAttribute("data-theme"), "light");
    await page.reload();
    assert.equal(await page.locator("html").getAttribute("data-theme"), "light");
    await page.getByRole("button", { name: "Switch to dark theme" }).click();
    assert.equal(await page.locator(".product-frame img").getAttribute("src"), darkPreview);
    const home = globalThis.process.env.ASSEMBLY_HOME_SCREENSHOT;
    if (home) await page.screenshot({ path: home, fullPage: true });
    const homeAccent = await page.locator("html").evaluate((node) => getComputedStyle(node).getPropertyValue("--accent"));
    await page.getByRole("link", { name: "Explore the catalog", exact: false }).click();
    await page.locator("#commands a").last().waitFor();
    assert.equal(await page.locator("html").getAttribute("data-theme"), "dark");
    assert.equal(await page.locator("html").evaluate((node) => getComputedStyle(node).getPropertyValue("--accent")), homeAccent);
    await page.getByRole("button", { name: "Switch to light theme" }).click();
    await page.goto(host.url);
    await page.getByRole("button", { name: "Switch to dark theme" }).waitFor();
    assert.equal(await page.locator("html").getAttribute("data-theme"), "light");
    await page.getByRole("button", { name: "Switch to dark theme" }).click();
    await page.getByRole("link", { name: "Explore the catalog", exact: false }).click();
    await page.locator("#commands a").last().waitFor();
    assert.equal(await page.locator("#commands a").count(), 50);
    assert.match(await page.locator('script[src*="app.js"]').getAttribute("src"), /^app\.js\?v=[0-9a-f]+$/);
    assert.match(await page.locator('link[href*="app.css"]').getAttribute("href"), /^app\.css\?v=[0-9a-f]+$/);
    assert.match(await page.locator("html").getAttribute("data-catalog"), /^catalog\.json\?v=[0-9a-f]+$/);
    assert.match(await page.locator("#platform").textContent(), /HOSTED CATALOG \/ READ-ONLY/);
    const data = await (await page.request.get(new URL("catalog/catalog.json", host.url).href)).json();
    assert.equal(data.static_site, true);
    assert.equal(data.terminal_enabled, false);
    assert.equal(data.native_linux_abi, false);
    for (const lesson of data.lessons) {
      await page.evaluate((id) => { location.hash = id; }, lesson.id);
      await page.waitForFunction((id) => document.querySelector("#lesson-command").textContent === id, lesson.id);
      assert.equal(await page.locator(".part-step").count(), lesson.parts.length, lesson.id);
      for (let i = 0; i < lesson.parts.length; i++) {
        await page.locator(".part-step").nth(i).click();
        const code = await page.locator(".part-detail code").textContent();
        assert.ok(code.includes(lesson.parts[i].code.split("\n")[0]), `${lesson.id} part ${i}`);
        assert.equal(await page.locator(".part-explanation").textContent(), lesson.parts[i].explanation);
      }
      await page.locator("#tab-c").click();
      assert.match(await page.locator("#panel code").textContent(), /#include "common.h"/);
      assert.equal(await page.locator(".c-directive").first().textContent(), "#include");
      assert.ok((await page.locator(".c-function").allTextContents()).includes("main"));
      assert.match(await page.locator(".code-header").textContent(), new RegExp(`examples/c/${lesson.id}\\.c`));
      assert.equal(await page.locator("#panel .shell").last().textContent(), lesson.run.replaceAll("./build/", "./build/c/"));
      await page.locator("#tab-syscalls").click();
      assert.equal(await page.locator(".syscall-card").count(), lesson.syscalls.length);
      for (const call of lesson.syscall_map) {
        assert.match(await page.locator(`[data-syscall="${call.name}"]`).textContent(), new RegExp(`rax = ${call.number}`));
      }
      await page.locator("#tab-lesson").click();
    }
    await page.locator("#open-terminal").click();
    assert.match(await page.locator("#terminal-help").textContent(), /GitHub Pages serves lessons only/);
    assert.equal(await page.locator("#terminal-auth").isVisible(), false);
    assert.equal(await page.locator("canvas").count(), 0);
    assert.equal(requests.some((url) => /\/api\/|\/assets\/resh/.test(url)), false);
    await page.locator("#hide-terminal").click();
    await page.setViewportSize({ width: 390, height: 844 });
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    await page.goto(host.url);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    assert.ok(requests.every((url) => url.startsWith(host.url)));
    assert.deepEqual(failures, []);
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
    await host.close();
  }
});

test("Resh renders under CSP, prepares without execution and owns a real local PTY", {
  skip: !existsSync(path.join(root, "web/resh/resh-ui.js")),
  timeout: 30000,
}, async () => {
  const host = await server(true);
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 1100 } });
    const errors = [];
    const requests = [];
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("request", (request) => requests.push(request.url()));
    await page.addInitScript(() => {
      window.policyErrors = [];
      window.terminalFrames = [];
      window.terminalOutput = "";
      window.addEventListener("securitypolicyviolation", (event) => window.policyErrors.push(event.violatedDirective));
      const Native = window.WebSocket;
      window.WebSocket = class extends Native {
        constructor(...args) {
          super(...args);
          const decoder = new TextDecoder();
          this.addEventListener("message", ({ data }) => {
            if (data instanceof ArrayBuffer) window.terminalOutput += decoder.decode(data, { stream: true });
          });
        }
        send(data) {
          window.terminalFrames.push(typeof data === "string" ? data : [...new Uint8Array(data)]);
          return super.send(data);
        }
      };
    });
    await page.goto(host.url);
    await page.locator("#commands a").last().waitFor();
    await page.locator("#open-terminal").click();
    await page.locator("#token").fill(host.token);
    await page.getByRole("button", { name: "Load Resh", exact: true }).click();
    await page.locator("canvas").waitFor();
    assert.equal(await page.locator("#token").inputValue(), "");
    assert.equal(requests.some((url) => url.endsWith("/tickets")), false);
    await page.locator("#hide-terminal").click();
    await page.locator("#tab-run").click();
    await page.getByRole("button", { name: "Prepare in Resh", exact: true }).first().click();
    assert.deepEqual(await page.evaluate(() => window.terminalFrames), []);
    assert.equal(requests.some((url) => url.endsWith("/tickets")), false);
    await page.getByRole("button", { name: "Start local terminal", exact: true }).click();
    await page.waitForFunction(() => window.terminalFrames.some((frame) => typeof frame === "string" && JSON.parse(frame).type === "start"));
    await page.getByRole("button", { name: "Send + Enter (executes)", exact: true }).waitFor({ state: "visible" });
    const input = page.locator(".resh-prepare input");
    await input.fill("printf 'assembly-pty-ok\\n'");
    const before = await page.evaluate(() => window.terminalFrames.filter((f) => Array.isArray(f)).length);
    assert.equal(before, 0);
    await page.getByRole("button", { name: "Send + Enter (executes)", exact: true }).click();
    await page.waitForFunction(() => window.terminalOutput.includes("\r\nassembly-pty-ok\r\n"));
    await page.getByRole("button", { name: "Close terminal", exact: true }).click();
    assert.deepEqual(await page.evaluate(() => window.policyErrors), []);
    assert.deepEqual(errors, []);
    assert.equal(requests.some((url) => url.includes(host.token)), false);
    assert.equal(await page.evaluate((token) => JSON.stringify(localStorage).includes(token), host.token), false);
  } finally {
    await browser.close();
    await host.close();
  }
});
