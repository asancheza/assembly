export function initTheme(notify) {
  const button = document.querySelector("#theme");
  function apply(value) {
    document.documentElement.dataset.theme = value;
    const label = `Switch to ${value === "dark" ? "light" : "dark"} theme`;
    button.setAttribute("aria-label", label);
    button.title = label;
    for (const image of document.querySelectorAll("img[data-dark-src][data-light-src]")) {
      image.src = value === "light" ? image.dataset.lightSrc : image.dataset.darkSrc;
    }
  }
  apply("dark");
  try {
    const saved = localStorage.getItem("assembly.theme");
    if (saved === "light" || saved === "dark") apply(saved);
  } catch {
    notify("Theme storage is unavailable. The theme can still be changed for this visit.");
  }
  button.hidden = false;
  button.addEventListener("click", () => {
    const next = document.documentElement.dataset.theme === "dark" ? "light" : "dark";
    apply(next);
    try { localStorage.setItem("assembly.theme", next); }
    catch { notify("Could not save your theme preference; it applies to this visit only."); }
  });
}
