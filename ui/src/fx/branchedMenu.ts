export interface BranchedMenuChild {
  value: string;
  label: string;
  icon?: string;
}

export interface BranchedMenuItem {
  label: string;
  value?: string;
  children?: BranchedMenuChild[];
}

export interface BranchedMenuOptions {
  items: BranchedMenuItem[];
  defaultOpen?: number | number[];
  defaultActive?: string;
  onSelect?: (value: string, item: BranchedMenuChild | BranchedMenuItem) => void;
  onToggle?: (index: number, open: boolean) => void;
  color?: string;
  accentColor?: string;
  lineColor?: string;
  width?: number;
  rowHeight?: number;
  indent?: number;
  trunk?: number;
  radius?: number;
  lineWidth?: number;
  fontSize?: number;
  drawDuration?: number;
  foldDuration?: number;
  className?: string;
}

export interface BranchedMenu {
  el: HTMLElement;
  setActive: (value: string) => void;
  destroy: () => void;
}

const PAD = 6;
const MARK = 16;
const SVG = "http://www.w3.org/2000/svg";

const toSet = (open: number | number[]) => new Set(Array.isArray(open) ? open : open >= 0 ? [open] : []);

export function createBranchedMenu(options: BranchedMenuOptions): BranchedMenu {
  const {
    items,
    defaultOpen = 0,
    defaultActive = "",
    color = "#f5f5f5",
    accentColor = "#f5f5f5",
    lineColor = "#3f3f46",
    width = 240,
    rowHeight = 36,
    indent = 40,
    trunk = 14,
    radius = 10,
    lineWidth = 1.5,
    fontSize = 14,
    drawDuration = 400,
    foldDuration = 300,
    className = "",
  } = options;

  const open = toSet(defaultOpen);
  let active = defaultActive;
  if (!active) {
    const first = items.find((it, i) => it.children && open.has(i));
    active = first?.children?.[0]?.value ?? "";
  }

  const r = Math.min(radius, rowHeight / 2 - 2);
  const endX = indent - 8;
  const rowY = (k: number) => PAD + k * rowHeight + rowHeight / 2;
  const branch = (k: number) => `M ${trunk} ${rowY(k) - r} A ${r} ${r} 0 0 0 ${trunk + r} ${rowY(k)} H ${endX}`;
  const reach = (k: number) => `M ${trunk} 0 V ${rowY(k) - r} A ${r} ${r} 0 0 0 ${trunk + r} ${rowY(k)} H ${endX}`;
  const length = (k: number) => rowY(k) - r + (Math.PI * r) / 2 + (endX - trunk - r);

  const nav = document.createElement("nav");
  nav.className = `branched-menu${className ? ` ${className}` : ""}`;
  const vars: Record<string, string> = {
    "--bm-w": `${width}px`,
    "--bm-ink": color,
    "--bm-accent": accentColor,
    "--bm-line": lineColor,
    "--bm-font": `${fontSize}px`,
    "--bm-row": `${rowHeight}px`,
    "--bm-indent": `${indent}px`,
    "--bm-line-w": String(lineWidth),
    "--bm-draw": `${drawDuration}ms`,
    "--bm-fold": `${foldDuration}ms`,
  };
  for (const [k, v] of Object.entries(vars)) nav.style.setProperty(k, v);

  const marker = document.createElement("span");
  marker.className = "branched-menu__marker";
  marker.setAttribute("aria-hidden", "true");
  nav.append(marker);

  const heads: HTMLButtonElement[] = [];
  const sections: HTMLDivElement[] = [];
  const kidButtons: { value: string; button: HTMLButtonElement; path: SVGPathElement; section: number }[] = [];

  const flag = (el: Element, name: string, on: boolean) => {
    if (on) el.setAttribute(name, "");
    else el.removeAttribute(name);
  };

  const activeSection = () => items.findIndex((it) => it.children?.some((kid) => kid.value === active));

  const place = (glide: boolean) => {
    const index = activeSection();
    const el = heads[index];
    const on = index >= 0 && open.has(index) && el;
    if (!glide) marker.style.transition = "none";
    if (on) marker.style.top = `${el.offsetTop + (el.offsetHeight - MARK) / 2}px`;
    flag(marker, "data-on", Boolean(on));
    if (!glide) {
      void marker.offsetHeight;
      marker.style.transition = "";
    }
  };

  const update = () => {
    items.forEach((item, i) => {
      const kids = item.children;
      const isOpen = kids ? open.has(i) : false;
      const leafActive = !kids && (item.value ?? item.label) === active;
      flag(sections[i], "data-open", isOpen);
      flag(heads[i], "data-active", leafActive);
      if (kids) heads[i].setAttribute("aria-expanded", String(isOpen));
      if (leafActive) heads[i].setAttribute("aria-current", "true");
      else heads[i].removeAttribute("aria-current");
    });
    kidButtons.forEach(({ value, button, path, section }) => {
      const on = value === active;
      flag(button, "data-active", on);
      if (on) button.setAttribute("aria-current", "true");
      else button.removeAttribute("aria-current");
      button.tabIndex = open.has(section) ? 0 : -1;
      path.style.strokeDashoffset = on ? "0" : path.style.strokeDasharray;
    });
    place(true);
  };

  const select = (value: string, item: BranchedMenuChild | BranchedMenuItem) => {
    active = value;
    update();
    options.onSelect?.(value, item);
  };

  const toggle = (i: number) => {
    const isOpen = !open.has(i);
    if (isOpen) open.add(i);
    else open.delete(i);
    update();
    options.onToggle?.(i, isOpen);
  };

  items.forEach((item, i) => {
    const kids = item.children;
    const section = document.createElement("div");
    section.className = "branched-menu__section";
    const head = document.createElement("button");
    head.type = "button";
    head.className = "branched-menu__head";
    head.textContent = item.label;
    head.addEventListener("click", () => (kids ? toggle(i) : select(item.value ?? item.label, item)));
    section.append(head);
    heads[i] = head;
    sections[i] = section;
    if (kids) {
      const bodyH = PAD * 2 + kids.length * rowHeight;
      const body = document.createElement("div");
      body.className = "branched-menu__body";
      const fold = document.createElement("div");
      fold.className = "branched-menu__fold";
      const tree = document.createElement("div");
      tree.className = "branched-menu__tree";
      tree.style.height = `${bodyH}px`;
      const svg = document.createElementNS(SVG, "svg");
      svg.setAttribute("class", "branched-menu__lines");
      svg.setAttribute("width", String(indent));
      svg.setAttribute("height", String(bodyH));
      svg.setAttribute("aria-hidden", "true");
      const path = (cls: string, d: string) => {
        const p = document.createElementNS(SVG, "path");
        p.setAttribute("class", cls);
        p.setAttribute("d", d);
        svg.append(p);
        return p;
      };
      path("branched-menu__base", `M ${trunk} 0 V ${rowY(kids.length - 1) - r}`);
      kids.forEach((_, k) => path("branched-menu__base", branch(k)));
      const reaches = kids.map((_, k) => {
        const p = path("branched-menu__reach", reach(k));
        p.style.strokeDasharray = String(length(k));
        p.style.strokeDashoffset = String(length(k));
        return p;
      });
      tree.append(svg);
      kids.forEach((kid, k) => {
        const button = document.createElement("button");
        button.type = "button";
        button.className = "branched-menu__item";
        if (kid.icon) {
          const icon = document.createElement("span");
          icon.className = "branched-menu__icon";
          icon.setAttribute("aria-hidden", "true");
          icon.innerHTML = kid.icon;
          button.append(icon);
        }
        const label = document.createElement("span");
        label.className = "branched-menu__label";
        label.textContent = kid.label;
        button.append(label);
        button.addEventListener("click", () => select(kid.value, kid));
        tree.append(button);
        kidButtons.push({ value: kid.value, button, path: reaches[k], section: i });
      });
      fold.append(tree);
      body.append(fold);
      section.append(body);
    }
    nav.append(section);
  });

  update();
  let first = true;
  const observer = new ResizeObserver(() => {
    if (first) {
      first = false;
      return;
    }
    place(false);
  });
  observer.observe(nav);

  return {
    el: nav,
    setActive: (value: string) => {
      active = value;
      update();
    },
    destroy: () => {
      observer.disconnect();
      nav.remove();
    },
  };
}
