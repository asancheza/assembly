import { initTheme } from "./catalog/theme.js";

const status = document.querySelector("#status");
let timer;
function notify(message) {
  status.textContent = message;
  status.classList.add("visible");
  clearTimeout(timer);
  timer = setTimeout(() => status.classList.remove("visible"), 6000);
}
initTheme(notify);
for (const button of document.querySelectorAll("[data-copy]")) {
  button.hidden = false;
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(document.getElementById(button.dataset.copy).textContent);
      notify("Source-build commands copied. Review them before running.");
    } catch { notify("Clipboard unavailable. Select and copy the displayed commands manually."); }
  });
}
