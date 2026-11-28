export function mountMagicBento(root: HTMLElement) {
  const motion = matchMedia("(prefers-reduced-motion: no-preference)");
  let magnet: HTMLElement | null = null;
  let frame = 0;

  const resetMagnet = () => {
    magnet?.style.removeProperty("--mb-shift");
    magnet = null;
  };

  const clear = () => {
    cancelAnimationFrame(frame);
    resetMagnet();
    delete root.dataset.bentoLit;
  };

  root.addEventListener("pointermove", (event) => {
    if (event.pointerType === "touch") return;
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      const target = event.target as Element;
      const card = target.closest<HTMLElement>(".magic-bento");
      const canMove = !event.buttons && !target.closest("button, input, select, textarea, label, .mouse-art");
      const cards = Array.from(root.querySelectorAll<HTMLElement>(".magic-bento"), (element) => ({
        element, rect: element.getBoundingClientRect(),
      }));

      root.dataset.bentoLit = "";
      if (magnet !== card || !canMove) resetMagnet();
      for (const { element, rect } of cards) {
        const x = event.clientX - rect.left;
        const y = event.clientY - rect.top;
        element.style.setProperty("--mb-x", `${x}px`);
        element.style.setProperty("--mb-y", `${y}px`);
        element.style.setProperty("--mb-hot", String(element === card ? 1 : 0));
        if (element === card && motion.matches && canMove) {
          magnet = card;
          card.style.setProperty("--mb-shift", `${(x / rect.width - 0.5) * 7}px, ${(y / rect.height - 0.5) * 7}px`);
        }
      }
    });
  }, { passive: true });
  root.addEventListener("pointerleave", clear);
  root.addEventListener("scroll", clear, { capture: true, passive: true });
  window.addEventListener("blur", clear);
  motion.addEventListener("change", clear);

  root.addEventListener("click", (event) => {
    if (!motion.matches) return;
    const card = (event.target as Element).closest<HTMLElement>(".magic-bento");
    if (!card) return;
    const origin = (event.target as Element).getBoundingClientRect();
    const x = event.detail ? event.clientX : origin.left + origin.width / 2;
    const y = event.detail ? event.clientY : origin.top + origin.height / 2;

    for (const element of root.querySelectorAll<HTMLElement>(".magic-bento")) {
      const border = element.querySelector<HTMLElement>(".magic-bento__border")!;
      const rect = element.getBoundingClientRect();
      border.getAnimations().forEach((animation) => animation.cancel());
      border.style.setProperty("--mb-wave-x", `${x - rect.left}px`);
      border.style.setProperty("--mb-wave-y", `${y - rect.top}px`);
      border.animate([
        { "--mb-wave": "0px", opacity: 0.75 },
        { "--mb-wave": "850px", opacity: 0 },
      ], { duration: 760, easing: "cubic-bezier(.15,.55,.45,1)" });
    }
  }, { capture: true });
}
