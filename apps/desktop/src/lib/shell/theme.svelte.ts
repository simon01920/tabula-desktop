// Light, dark or as the system; glass, solid or as the system. Written to the root element for tokens.css.
export type Theme = "system" | "light" | "dark";
export type Material = "system" | "glass" | "solid";

const dark = matchMedia("(prefers-color-scheme: dark)");
const systemSolid = [matchMedia("(prefers-reduced-transparency: reduce)"), matchMedia("(prefers-contrast: more)")];
const stored = <T extends string>(key: string, values: T[]) => values.find((value) => value === localStorage.getItem(key));
let theme = $state<Theme>(stored("theme", ["light", "dark"]) ?? "system");
let material = $state<Material>(stored("material", ["glass", "solid"]) ?? "system");

function apply() {
  const root = document.documentElement;
  root.dataset.theme = theme === "system" ? (dark.matches ? "dark" : "light") : theme;
  const solid = material === "system" ? systemSolid.some((query) => query.matches) : material === "solid";
  root.classList.toggle("solid", solid || !CSS.supports("backdrop-filter", "blur(1px)"));
}
for (const query of [dark, ...systemSolid]) query.addEventListener("change", apply);
apply();

export const getTheme = () => theme;
export const getMaterial = () => material;
export function setTheme(next: Theme) {
  theme = next;
  localStorage.setItem("theme", next);
  apply();
}
export function setMaterial(next: Material) {
  material = next;
  localStorage.setItem("material", next);
  apply();
}
