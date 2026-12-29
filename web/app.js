import { initTheme } from "./theme.js";

const $ = (selector) => document.querySelector(selector);
const element = (tag, className, text) => {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
};
let catalog;
let current;
let tab = "lesson";
let sourceView = "command";
let cView = "command";
let partIndex = 0;
let completed = new Set();
let widget;
let noticeTimer;
let credential = "";

initTheme(notify);

function notify(message) {
  $("#notice").textContent = message;
  $("#notice").classList.add("visible");
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => $("#notice").classList.remove("visible"), 7000);
}

function loadProgress() {
  try {
    const stored = JSON.parse(localStorage.getItem("assembly.explored") || "[]");
    if (!Array.isArray(stored)) throw new Error("invalid progress");
    completed = new Set(stored.filter((id) => catalog.lessons.some((l) => l.id === id)));
  } catch {
    notify("Saved progress is unavailable or invalid. Exploration marks will still work in this tab.");
  }
}

function saveProgress() {
  try { localStorage.setItem("assembly.explored", JSON.stringify([...completed])); }
  catch { notify("Could not save progress. Your marks are kept only in this tab."); }
}

function renderList() {
  const query = $("#search").value.toLowerCase().trim();
  const category = $("#category").value;
  const lessons = catalog.lessons.filter((l) =>
    (!category || category === l.category)
    && [l.id, l.title, l.summary, l.category, ...l.syscalls, ...l.concepts].join(" ").toLowerCase().includes(query));
  const nodes = lessons.map((lesson) => {
    const link = element("a");
    link.href = `#${lesson.id}`;
    if (lesson === current) link.setAttribute("aria-current", "page");
    link.append(element("span", "", lesson.id),
      element("small", completed.has(lesson.id) ? "done-dot" : "", completed.has(lesson.id) ? "explored" : lesson.category));
    return link;
  });
  $("#commands").replaceChildren(...(nodes.length ? nodes : [element("p", "", "No matching commands.")]));
  $("#count").textContent = String(lessons.length);
  $("#progress").textContent = `${completed.size} / ${catalog.lessons.length} explored`;
  // Width is derived from a bounded internal count, never from user-provided CSS.
  $("#progress-bar").style.width = `${100 * completed.size / catalog.lessons.length}%`;
}

function selectLesson() {
  const id = location.hash.slice(1);
  current = catalog.lessons.find((l) => l.id === id) || catalog.lessons[0];
  partIndex = 0;
  if (id && id !== current.id) notify("Unknown lesson. Showing echo.");
  $("#breadcrumb").textContent = current.id;
  $("#lesson-command").textContent = current.id;
  $("#lesson-title").textContent = current.title;
  $("#summary").textContent = current.summary;
  $("#level").textContent = current.level;
  $("#lesson-category").textContent = current.category;
  $("#lesson-index").textContent = String(catalog.lessons.indexOf(current) + 1).padStart(2, "0");
  document.title = `${current.id} / Assembly`;
  renderList();
  renderPanel();
}

function heading(text) { return element("h3", "section-title", text); }
function callout(title, text, extra = "") {
  const box = element("section", `callout ${extra}`);
  box.append(element("h3", "", title), element("p", "", text));
  return box;
}
function action(label, callback) {
  const button = element("button", "", label);
  button.type = "button";
  button.addEventListener("click", callback);
  return button;
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); notify("Copied to clipboard."); }
  catch { notify("Clipboard unavailable. Select and copy the displayed text manually."); }
}

function highlight(text) {
  const fragment = document.createDocumentFragment();
  const pattern = /(;.*$)|("(?:[^"\\]|\\.)*"|'[^']*')|\b(r(?:ax|bx|cx|dx|si|di|sp|bp|[89]|1[0-5])|e(?:ax|bx|cx|dx|si|di|sp|bp)|[abcd][lh])\b|\b(mov|movzx|lea|xor|call|ret|syscall|cmp|test|add|sub|inc|dec|jmp|j[a-z]+|div|imul|push|pop)\b|\b(0x[0-9a-f]+|\d+)\b/gi;
  let end = 0;
  for (const match of text.matchAll(pattern)) {
    fragment.append(document.createTextNode(text.slice(end, match.index)));
    const kind = match[1] ? "comment" : match[2] ? "string" : match[3] ? "register" : match[4] ? "instruction" : "number";
    fragment.append(element("span", `asm-${kind}`, match[0]));
    end = match.index + match[0].length;
  }
  fragment.append(document.createTextNode(text.slice(end)));
  return fragment;
}

function highlightC(source) {
  const keywords = new Set("auto break case const continue default do else enum extern for goto if inline register restrict return sizeof static struct switch typedef union volatile while _Alignas _Alignof _Atomic _Generic _Noreturn _Static_assert _Thread_local defined".split(" "));
  const types = /^(?:char|double|float|int|long|short|signed|unsigned|void|_Bool|_Complex|_Imaginary|u?int(?:8|16|32|64|ptr|max)_t|size_t|ssize_t|pid_t|off_t|mode_t|time_t)$/;
  const pattern = /(?<comment>\/\/(?:[^\n\\]|\\[\s\S])*\\?|\/\*[\s\S]*?(?:\*\/|(?![\s\S])))|(?<string>(?:u8|u|U|L)?(?:"(?:\\[\s\S]|[^"\\\n])*"|'(?:\\[\s\S]|[^'\\\n])*'))|(?<directive>^[\t ]*#[\t ]*[A-Za-z_]\w*)|(?<number>(?:0[xX](?:[\da-fA-F]+(?:\.[\da-fA-F]*)?|\.[\da-fA-F]+)(?:[pP][+-]?\d+)?|(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?)[uUlLfF]*(?![\w.]))|(?<identifier>[A-Za-z_]\w*)/gm;
  const lines = [document.createDocumentFragment()];
  const append = (text, kind) => {
    text.split("\n").forEach((piece, index) => {
      if (index) lines.push(document.createDocumentFragment());
      if (piece) lines.at(-1).append(kind
        ? element("span", `c-${kind}`, piece) : document.createTextNode(piece));
    });
  };
  let end = 0;
  // Tokenize before splitting lines so multiline comments and escaped literals stay intact.
  for (const match of source.matchAll(pattern)) {
    append(source.slice(end, match.index));
    let kind = Object.keys(match.groups).find((key) => match.groups[key] !== undefined);
    if (kind === "identifier") {
      kind = types.test(match[0]) ? "type"
        : keywords.has(match[0]) ? "keyword"
        : /^(?:SYS_\w+|[A-Z_][A-Z_0-9]*)$/.test(match[0]) ? "constant"
        : /^\s*\(/.test(source.slice(match.index + match[0].length)) ? "function" : undefined;
    }
    append(match[0], kind);
    end = match.index + match[0].length;
  }
  append(source.slice(end));
  return lines;
}

function codeCard(source, name, full = false, firstLine = 1, language = "asm") {
  const card = element("section", `code-card${full ? " full-source" : ""}`);
  const header = element("div", "code-header");
  header.append(element("span", "", name), action("Copy source", () => copy(source)));
  const pre = element("pre", "code-scroll");
  const code = element("code");
  const cLines = language === "c" ? highlightC(source.trimEnd()) : null;
  source.trimEnd().split("\n").forEach((text, i) => {
    const line = element("span", "code-line");
    const number = element("span", "line-number", String(i + firstLine));
    number.setAttribute("aria-hidden", "true");
    line.append(number, cLines ? cLines[i] : highlight(text));
    code.append(line);
  });
  pre.append(code);
  card.append(header, pre, element("div", "code-footer", language === "c"
    ? "C11 / LINUX x86-64 / LIBC SYSCALL WRAPPER" : "NASM / LINUX x86-64 / NO LIBC"));
  return card;
}

function renderPanel() {
  const panel = $("#panel");
  panel.replaceChildren();
  panel.setAttribute("aria-labelledby", `tab-${tab}`);
  for (const button of $("#tabs").children) {
    const active = button.dataset.tab === tab;
    button.setAttribute("aria-selected", String(active));
    button.tabIndex = active ? 0 : -1;
  }
  $("#complete").setAttribute("aria-pressed", String(completed.has(current.id)));
  $("#complete").textContent = completed.has(current.id) ? "Explored" : "Mark explored";
  if (tab === "foundations") {
    panel.append(element("pre", "foundations", catalog.foundations));
    return;
  }
  if (tab === "source") {
    const tools = element("div", "source-tools");
    for (const [view, label] of [["command", `${current.id}.asm`], ["runtime", "common.inc / shared runtime"]]) {
      const button = action(label, () => { sourceView = view; renderPanel(); });
      button.setAttribute("aria-pressed", String(sourceView === view));
      tools.append(button);
    }
    panel.append(tools, codeCard(sourceView === "runtime" ? catalog.runtime : current.source,
      sourceView === "runtime" ? "examples/common.inc" : `examples/${current.id}.asm`, true));
    return;
  }
  if (tab === "run") { renderRun(panel); return; }
  if (tab === "c") { renderC(panel); return; }
  if (tab === "syscalls") { renderSyscalls(panel); return; }
  const grid = element("div", "lesson-grid");
  const prose = element("div");
  prose.append(heading("What happens under the hood"), element("p", "explanation", current.explanation), heading("One small part at a time"));
  const steps = element("div", "part-steps");
  current.parts.forEach((part, index) => {
    const button = action("", () => changePart(index));
    button.className = "part-step";
    button.dataset.index = String(index);
    button.setAttribute("aria-pressed", String(index === partIndex));
    button.append(element("span", "part-number", String(index + 1).padStart(2, "0")),
      element("span", "", part.title), element("small", "", `L${part.start_line}-${part.end_line}`));
    steps.append(button);
  });
  const concepts = element("div", "concepts");
  [...current.syscalls, ...current.concepts].forEach((text) => concepts.append(element("span", "tag", text)));
  prose.append(steps, concepts, callout("THE DELIBERATE LIMITS", current.limits), callout("TRY IT YOURSELF", current.exercise, "exercise"));
  const part = current.parts[partIndex];
  const detail = element("section", "part-detail");
  detail.setAttribute("aria-label", `Part ${partIndex + 1}: ${part.title}`);
  detail.append(heading(`Part ${partIndex + 1} of ${current.parts.length} / ${part.title}`),
    element("p", "part-explanation", part.explanation),
    codeCard(part.code, `${part.file} / lines ${part.start_line}-${part.end_line}`, false, part.start_line));
  const navigation = element("div", "part-navigation");
  const previous = action("Previous part", () => changePart(partIndex - 1));
  previous.disabled = partIndex === 0;
  const next = action("Next part", () => changePart(partIndex + 1));
  next.disabled = partIndex === current.parts.length - 1;
  navigation.append(previous, element("span", "", `${partIndex + 1} / ${current.parts.length}`), next);
  detail.append(element("p", "fragment-note", "Explained fragment, not a standalone program. Line numbers refer to the real source file."), navigation,
    action("View full implementation", () => { tab = "source"; sourceView = part.file.endsWith("common.inc") ? "runtime" : "command"; renderPanel(); }),
    action("Compare with C", () => { tab = "c"; cView = "command"; renderPanel(); }));
  grid.append(prose, detail);
  panel.append(grid);
}

function logic() {
  const section = element("section");
  section.append(heading("Logic and assembly correspondence"), element("p", "explanation", current.explanation));
  const steps = element("ol", "walkthrough");
  current.steps.forEach((step) => steps.append(element("li", "", step)));
  section.append(steps);
  return section;
}

function renderC(panel) {
  const grid = element("div", "lesson-grid");
  const left = logic();
  left.append(callout("C IS A COMPARISON, NOT THE RAW ABI", catalog.c_notes),
    callout("THE SAME LIMITS AND SIDE EFFECTS", current.limits),
    heading("Compile the C examples in the Linux lab"),
    element("pre", "shell", "make c"));
  const recipe = current.run.replaceAll("./build/", "./build/c/");
  left.append(element("p", "explanation", "Requires a C11 compiler and Linux development headers. Every .c file includes common.h; use the repository Makefile. These commands really run and have the same side effects as the assembly recipe."),
    element("pre", "shell", recipe),
    action("Copy C run command", () => copy(recipe)),
    action("Explore syscall map", () => { tab = "syscalls"; renderPanel(); }));
  const right = element("section", "comparison-source");
  const tools = element("div", "source-tools");
  for (const [view, label] of [["command", `${current.id}.c`], ["runtime", "common.h / shared helpers"]]) {
    const button = action(label, () => { cView = view; renderPanel(); });
    button.setAttribute("aria-pressed", String(cView === view));
    tools.append(button);
  }
  right.append(tools, codeCard(cView === "runtime" ? catalog.c_runtime : current.c_source,
    cView === "runtime" ? "examples/c/common.h" : `examples/c/${current.id}.c`, true, 1, "c"));
  grid.append(left, right);
  panel.append(grid);
}

function renderSyscalls(panel) {
  const grid = element("div", "lesson-grid");
  const left = logic();
  left.append(callout("THE KERNEL BOUNDARY", catalog.abi_notes),
    callout("C WRAPPERS ARE NOT THE RAW ABI", catalog.c_notes),
    callout("THE DELIBERATE LIMITS", current.limits));
  const calls = element("div", "syscall-list");
  current.syscall_map.forEach((call) => {
    const card = element("section", "syscall-card");
    card.dataset.syscall = call.name;
    card.append(element("h3", "", `${call.name} / rax = ${call.number}`),
      element("p", "", call.purpose), heading("Arguments at the syscall instruction"));
    if (call.arguments.length) {
      const args = element("ul", "syscall-arguments");
      call.arguments.forEach((argument) => {
        const item = element("li");
        item.append(element("code", "", argument));
        args.append(item);
      });
      card.append(args);
    } else card.append(element("p", "", "No arguments."));
    card.append(heading("Result"), element("p", "", call.result),
      heading("Errors and control flow"), element("p", "", call.errors));
    calls.append(card);
  });
  grid.append(left, calls);
  panel.append(grid);
}

function changePart(index) {
  partIndex = index;
  renderPanel();
  $(`.part-step[data-index="${index}"]`).focus({ preventScroll: true });
}

function renderRun(panel) {
  const grid = element("div", "run-grid");
  const left = element("div");
  const build = current.build;
  left.append(heading("01 / Assemble and link"), element("p", "explanation", "Build all lesson binaries from the project root on Linux x86-64. Requires NASM, GNU binutils and make. The shared runtime is included automatically."), element("pre", "shell", build));
  const buildActions = element("div", "run-actions");
  buildActions.append(action("Copy build command", () => copy(build)), action(catalog.static_site ? "Local execution guide" : "Prepare in Resh", () => prepare(build)));
  left.append(buildActions, heading("02 / Run deliberately"), element("pre", "shell", current.run));
  const runActions = element("div", "run-actions");
  runActions.append(action("Copy run command", () => copy(current.run)), action(catalog.static_site ? "Local execution guide" : "Prepare in Resh", () => prepare(current.run)));
  left.append(runActions, callout("BEFORE YOU RUN", current.limits));
  const right = element("div");
  right.append(heading("Expected behavior / not live output"), element("pre", "expected", current.expected),
    callout("BUILD IT ALL", `make builds all ${catalog.lessons.length} binaries in build/. Some run recipes call another lesson's binary, so run make once before exploring.`),
    callout("TRACE THE BOUNDARY", `strace ${current.run.startsWith("./build/") ? `./build/${current.id}` : `./build/${current.id} < samples/message.txt`}\nUse the arguments from the run recipe when required. See Foundations for gdb and objdump.`),
    callout("MACOS / APPLE SILICON", "These ELF binaries cannot run directly on macOS. Use the x86-64 Linux lab from README. Resh opens the host's shell, not a Linux environment."));
  grid.append(left, right);
  panel.append(grid);
}

function showTerminal() {
  if (!catalog) { notify("The catalog must finish loading before the terminal panel is available."); return; }
  $("#terminal-panel").hidden = false;
  if (catalog.static_site) {
    $("#terminal-help").replaceChildren(
      document.createTextNode("GitHub Pages serves lessons only: it has no Rust backend and cannot start Resh or execute assembly. "),
      Object.assign(element("a", "", "Follow the local setup and Linux lab guide."), { href: "https://github.com/asancheza/assembly#optional-resh-integration" }));
    $("#terminal-auth").hidden = true;
    return;
  }
  $("#terminal-help").textContent = catalog.terminal_enabled
    ? "Paste the private token from the server's environment. Loading Resh does not start a shell: click Start local terminal inside the widget, then review any prepared command before Send + Enter."
    : "Execution is off. Build Resh assets, set a private RESH_BEARER_TOKEN and restart with `cargo run -- web --terminal`. Read README first. Browsing lessons never requires a token.";
  $("#terminal-auth").hidden = !catalog.terminal_enabled || Boolean(widget);
}

function prepare(command) {
  showTerminal();
  if (!widget) {
    notify(catalog.terminal_enabled ? "Load Resh with your private token first. Nothing has executed." : "Terminal execution is disabled. Copy the command for your Linux lab.");
    return;
  }
  try { widget.prepareCommand(command); notify("Prepared for review only. Nothing has been sent to the shell."); }
  catch (error) { notify(`Cannot prepare command: ${error.message}`); }
}

$("#terminal-auth").addEventListener("submit", async (event) => {
  event.preventDefault();
  const input = $("#token");
  if (!/^[a-f0-9]{64}$/i.test(input.value)) { notify("The terminal credential must contain exactly 64 hexadecimal characters."); return; }
  credential = input.value;
  input.value = "";
  const button = event.submitter;
  button.disabled = true;
  try {
    const css = element("link");
    css.rel = "stylesheet";
    css.href = "/assets/resh/resh-ui.css";
    document.head.append(css);
    const { mountTerminal } = await import("/assets/resh/resh-ui.js");
    widget = await mountTerminal($("#terminal-mount"), {
      endpoint: "/api/terminal",
      headers: async () => ({ Authorization: `Bearer ${credential}` }),
      onStatus: (status) => {
        $("#terminal-help").textContent = `Resh: ${status}. Local shell, current user permissions. Prepared commands require a separate Send + Enter.`;
      },
    });
    $("#terminal-auth").hidden = true;
    notify("Resh loaded. No shell is running until you click Start local terminal.");
  } catch (error) {
    credential = "";
    $("#terminal-mount").replaceChildren();
    notify(`Resh could not load: ${error.message}. Check the locally built assets.`);
  } finally { button.disabled = false; }
});

$("#open-terminal").addEventListener("click", showTerminal);
$(".skip").addEventListener("click", (event) => {
  event.preventDefault();
  $("#content").focus();
});
$("#hide-terminal").addEventListener("click", () => { $("#terminal-panel").hidden = true; });
$("#search").addEventListener("input", () => { if (catalog) renderList(); });
$("#category").addEventListener("change", () => { if (catalog) renderList(); });
$("#complete").addEventListener("click", () => {
  if (!current) return;
  if (completed.has(current.id)) completed.delete(current.id); else completed.add(current.id);
  saveProgress(); renderList(); renderPanel();
});
$("#tabs").addEventListener("click", (event) => {
  if (event.target.dataset.tab && catalog) { tab = event.target.dataset.tab; renderPanel(); }
});
$("#tabs").addEventListener("keydown", (event) => {
  if (!catalog || !["ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)) return;
  event.preventDefault();
  const buttons = [...$("#tabs").children];
  const index = buttons.findIndex((b) => b.dataset.tab === tab);
  const next = event.key === "Home" ? 0 : event.key === "End" ? buttons.length - 1
    : (index + (event.key === "ArrowRight" ? 1 : -1) + buttons.length) % buttons.length;
  tab = buttons[next].dataset.tab; renderPanel(); buttons[next].focus();
});
document.addEventListener("keydown", (event) => {
  if (event.key === "/" && !["INPUT", "TEXTAREA", "SELECT"].includes(document.activeElement.tagName)
      && !$("#terminal-panel").contains(document.activeElement)) {
    event.preventDefault(); $("#search").focus();
  }
});
window.addEventListener("hashchange", () => { if (catalog) selectLesson(); });
window.addEventListener("pagehide", () => { widget?.dispose(); credential = ""; });

try {
  const response = await fetch(document.documentElement.dataset.catalog);
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  catalog = await response.json();
  $("#lesson-count").textContent = `${catalog.lessons.length} HANDS-ON LESSONS`;
  for (const category of [...new Set(catalog.lessons.map((l) => l.category))]) {
    const option = element("option", "", category); option.value = category; $("#category").append(option);
  }
  loadProgress();
  $("#platform").textContent = catalog.static_site
    ? "HOSTED CATALOG / READ-ONLY    Linux x86-64 examples. Build and execute with the local app or Docker lab; no code runs on GitHub Pages."
    : `TARGET Linux / x86-64    HOST ${catalog.host_os} / ${catalog.host_arch}    ${
    catalog.native_linux_abi ? "Native ABI available; install NASM + binutils + make." : "Linux lab required to run examples. Resh uses your local host shell."}`;
  if (catalog.static_site) {
    $("#open-terminal").textContent = "Run locally";
    $(".terminal-warning").textContent = "This hosted catalog is read-only. Real command execution requires the local Rust application and a Linux environment. Never paste terminal credentials into a public website.";
    $(".terminal-heading span").textContent = "LOCAL APP ONLY / NO HOSTED EXECUTION";
  }
  selectLesson();
} catch (error) {
  $("#panel").replaceChildren(element("div", "error", `Catalog failed to load: ${error.message}. Check the Rust server and reload.`));
  $("#commands").textContent = "Catalog unavailable.";
}
