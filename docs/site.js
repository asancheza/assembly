const status = document.querySelector("#status");
let timer;
function notify(message) {
  status.textContent = message;
  status.classList.add("visible");
  clearTimeout(timer);
  timer = setTimeout(() => status.classList.remove("visible"), 6000);
}
const theme = document.querySelector("#theme");
function setTheme(value) {
  document.documentElement.dataset.theme = value;
  const next = value === "dark" ? "light" : "dark";
  theme.textContent = next === "light" ? "Light" : "Dark";
  theme.setAttribute("aria-label", `Switch to ${next} theme`);
}
try {
  const saved = localStorage.getItem("assembly.theme");
  setTheme(saved === "light" ? "light" : "dark");
} catch { notify("Theme storage is unavailable. The theme can still be changed for this visit."); }
theme.hidden = false;
theme.addEventListener("click", () => {
  const next = document.documentElement.dataset.theme === "dark" ? "light" : "dark";
  setTheme(next);
  try { localStorage.setItem("assembly.theme", next); }
  catch { notify("Could not save your theme preference; it applies to this visit only."); }
});
for (const button of document.querySelectorAll("[data-copy]")) {
  button.hidden = false;
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(document.getElementById(button.dataset.copy).textContent);
      notify("Source-build commands copied. Review them before running.");
    } catch { notify("Clipboard unavailable. Select and copy the displayed commands manually."); }
  });
}
