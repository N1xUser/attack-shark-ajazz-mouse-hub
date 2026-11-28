const motion = matchMedia("(prefers-reduced-motion: no-preference)");
const clamp = (value: number, min: number, max: number) => Math.min(max, Math.max(min, value));

export function wakeSlider(input: HTMLInputElement, count: number, format: (value: number) => string) {
  // The native range handles pointer and keyboard input. The bars only draw its state.
  const bars = Array.from({ length: count }, () => document.createElement("span"));
  const track = document.createElement("span");
  track.className = "wake-slider__track";
  track.setAttribute("aria-hidden", "true");
  track.style.setProperty("--wake-bars", String(count));
  track.append(...bars);
  const element = document.createElement("span");
  element.className = "wake-slider";
  element.append(track, input);

  let head = 0;
  let target = 0;
  let lift = 0;
  let direction = 1;
  let frame = 0;
  let lastFrame = 0;
  let lastInput = 0;
  let dragging = false;

  function paint() {
    const cursor = head * (count - 1);
    bars.forEach((bar, index) => {
      bar.classList.toggle("lit", index <= Math.round(cursor));
      const distance = index - cursor;
      const reach = (2 + lift * 4) * (distance * direction < 0 ? 1.6 : 0.7);
      const profile = Math.cos(Math.PI / 2 * Math.min(1, Math.abs(distance) / reach)) ** 2;
      bar.style.setProperty("--wake-lift", String(lift * profile));
    });
  }

  function animate(now: number) {
    frame = 0;
    if (!input.isConnected) return;
    const elapsed = Math.min(32, now - lastFrame);
    lastFrame = now;
    head += (target - head) * (1 - Math.exp(-elapsed / 55));
    lift *= Math.exp(-elapsed / 125);
    if (motion.matches && (Math.abs(target - head) > 0.001 || lift > 0.006)) {
      paint();
      frame = requestAnimationFrame(animate);
    } else {
      head = target;
      lift = 0;
      paint();
    }
  }

  function sync(withWake = false) {
    const value = input.valueAsNumber;
    input.setAttribute("aria-valuetext", format(value));
    const min = Number(input.min);
    const next = clamp((value - min) / (Number(input.max) - min || 1), 0, 1);
    if (withWake && motion.matches && next !== target) {
      const now = performance.now();
      direction = Math.sign(next - target);
      const speed = Math.abs(next - target) * 1000 / Math.max(12, now - lastInput);
      lift = Math.max(lift, clamp(speed / 3.2, 0, 1));
      lastInput = now;
      target = next;
      if (!frame) {
        lastFrame = now;
        frame = requestAnimationFrame(animate);
      }
      return;
    }
    cancelAnimationFrame(frame);
    frame = 0;
    head = target = next;
    lift = 0;
    paint();
  }

  input.addEventListener("pointerdown", (event) => {
    if (event.button !== 0) return;
    dragging = true;
    lastInput = performance.now() - 16;
  });
  input.addEventListener("pointerup", () => { dragging = false; });
  input.addEventListener("pointercancel", () => { dragging = false; });
  input.addEventListener("keydown", () => { dragging = false; });
  input.addEventListener("input", () => sync(dragging));
  input.addEventListener("change", () => { dragging = false; });
  sync();

  return { element, setValue(value: number) { input.value = String(value); sync(); } };
}
