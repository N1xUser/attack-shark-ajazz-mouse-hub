// Minimal DOM helpers (no framework, so the UI is easy to port later).

import { icons } from "./icons";
import { wakeSlider } from "./fx/wakeSlider";

type Attrs = Record<string, unknown> & { class?: string; style?: string };
export type Child = Node | string | number | null | undefined | false | Child[];

export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attrs: Attrs = {},
  ...children: Child[]
): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith("on") && typeof v === "function") {
      el.addEventListener(k.slice(2).toLowerCase(), v as EventListener);
    } else if (k === "html") {
      el.innerHTML = String(v);
    } else if (k in el && k !== "list" && k !== "style") {
      (el as any)[k] = v;
    } else {
      el.setAttribute(k, v === true ? "" : String(v));
    }
  }
  append(el, children);
  return el;
}

function append(el: Node, children: Child[]) {
  for (const c of children) {
    if (c === null || c === undefined || c === false) continue;
    if (Array.isArray(c)) append(el, c);
    else el.appendChild(typeof c === "object" ? c : document.createTextNode(String(c)));
  }
}

/** Icon element from the inline SVG set. */
export const icon = (name: string, cls = "ico") => h("span", { class: cls, html: icons[name] ?? "" });

export const rgbToHex = (c: { r: number; g: number; b: number }) =>
  "#" + [c.r, c.g, c.b].map((v) => v.toString(16).padStart(2, "0")).join("");

export const hexToRgb = (hex: string) => {
  const n = parseInt(hex.slice(1), 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
};

export function toast(msg: string, kind: "ok" | "err" = "ok") {
  const el = h("div", { class: `toast glass ${kind}` }, icon(kind === "ok" ? "check" : "close"), h("span", {}, msg));
  document.body.appendChild(el);
  requestAnimationFrame(() => el.classList.add("show"));
  setTimeout(() => {
    el.classList.remove("show");
    setTimeout(() => el.remove(), 400);
  }, 3400);
}

/** Specular highlight that follows the pointer on every `.glass` surface. */
export function installLiquidLight() {
  let raf = 0;
  window.addEventListener("pointermove", (e) => {
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(() => {
      const target = (e.target as HTMLElement | null)?.closest?.(".glass") as HTMLElement | null;
      if (!target) return;
      const r = target.getBoundingClientRect();
      target.style.setProperty("--mx", `${((e.clientX - r.left) / r.width) * 100}%`);
      target.style.setProperty("--my", `${((e.clientY - r.top) / r.height) * 100}%`);
    });
  }, { passive: true });
}

export function range(attrs: {
  min: number; max: number; value: number; step?: number; disabled?: boolean; label: string;
  format?: (value: number) => string; bars?: number;
}, onInput: (value: number) => void) {
  const { label, format = String, bars = 32, ...limits } = attrs;
  const input = h("input", {
    type: "range", ...limits, "aria-label": label,
    oninput: (event: Event) => onInput((event.target as HTMLInputElement).valueAsNumber),
  });
  return wakeSlider(input, bars, format);
}

/** Labelled slider with live value. */
export function slider(opts: {
  label: string; min: number; max: number; step?: number; value: number; note?: string;
  format?: (v: number) => string; disabled?: boolean; onInput: (v: number) => void;
}) {
  const fmt = opts.format ?? String;
  const out = h("span", { class: "value" }, fmt(opts.value));
  const input = range({ min: opts.min, max: opts.max, step: opts.step ?? 1, value: opts.value, disabled: opts.disabled, label: opts.label, format: fmt },
    (v) => { out.textContent = fmt(v); opts.onInput(v); });
  return h("label", { class: `field ${opts.disabled ? "disabled" : ""}` },
    h("span", { class: "label" }, h("span", {}, opts.label), out), input.element,
    opts.note ? h("span", { class: "note" }, opts.note) : null);
}

/** Segmented control with a sliding glass thumb. */
export function segmented<T>(opts: {
  label?: string; note?: string; options: { value: T; label: string; sub?: string }[]; value: T; onChange: (v: T) => void;
}) {
  const thumb = h("span", { class: "seg-thumb" });
  const wrap = h("div", { class: "segmented", style: `--n:${opts.options.length}` }, thumb);
  const btns = opts.options.map((o, i) => h("button", {
    type: "button",
    onclick: () => { select(i); opts.onChange(o.value); },
  }, h("span", {}, o.label), o.sub ? h("small", {}, o.sub) : null));
  wrap.append(...btns);
  const select = (i: number) => {
    btns.forEach((b, j) => b.classList.toggle("on", i === j));
    wrap.style.setProperty("--i", String(i));
  };
  select(Math.max(0, opts.options.findIndex((o) => o.value === opts.value)));
  return h("div", { class: "field" },
    opts.label ? h("span", { class: "label" }, h("span", {}, opts.label)) : null, wrap,
    opts.note ? h("span", { class: "note" }, opts.note) : null);
}

/** iOS-like glass switch. */
export function toggle(label: string, value: boolean, onChange: (v: boolean) => void) {
  return h("label", { class: "toggle-row" },
    h("span", {}, label),
    h("span", { class: "switch" },
      h("input", { type: "checkbox", checked: value, onchange: (e: Event) => onChange((e.target as HTMLInputElement).checked) }),
      h("span", { class: "knob" })));
}
