export function mountStarBorder(button: HTMLButtonElement) {
  const light = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  light.setAttribute("class", "star-border__light");
  light.setAttribute("aria-hidden", "true");
  const trail = Array.from({ length: 12 }, (_, index) => {
    const segment = document.createElementNS(light.namespaceURI, "rect");
    segment.setAttribute("pathLength", "100");
    segment.setAttribute("style", `--star-offset: ${index * 2.5}; opacity: ${(1 - index / 12) ** 2}`);
    return segment;
  });
  light.append(...trail);
  button.prepend(light);

  const motion = matchMedia("(prefers-reduced-motion: no-preference)");
  let lapTimer = 0;
  const lap = () => {
    if (!motion.matches || button.disabled) return;
    const animations = light.getAnimations({ subtree: true });
    animations.forEach((animation) => animation.updatePlaybackRate(5));
    clearTimeout(lapTimer);
    lapTimer = window.setTimeout(() => {
      animations.forEach((animation) => animation.updatePlaybackRate(1));
    }, 800);
  };
  button.addEventListener("pointerenter", lap);
  button.addEventListener("focus", () => {
    if (button.matches(":focus-visible")) lap();
  });
  button.addEventListener("click", () => {
    if (motion.matches) {
      light.animate([{ opacity: 1, filter: "brightness(2)" }, { opacity: 0.8 }], 420);
    }
  });
}
