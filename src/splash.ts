// De opstartanimatie staat in index.html, zodat ze meteen loopt bij het opstarten.
// Zodra de app klaar is én de animatie rond is, verdwijnt ze. Een klik of toets slaat haar over.
const ANIMATION_MS = 2650;

let ready = false;
let skipped = false;

function el() {
  return document.getElementById("splash");
}

function unlisten() {
  ["pointerdown", "keydown", "wheel"].forEach((t) => document.removeEventListener(t, skip));
}

function leave(fast: boolean) {
  unlisten();
  const s = el();
  if (!s || s.dataset.hiding) return;
  s.dataset.hiding = "1";
  s.classList.add("hide");
  if (fast) s.classList.add("fast");
  window.setTimeout(() => s.remove(), fast ? 320 : 620);
}

function skip() {
  if (skipped) return;
  skipped = true;
  if (ready) leave(true);
  else el()?.classList.add("skip");
}

if (el()) {
  ["pointerdown", "keydown", "wheel"].forEach((t) => document.addEventListener(t, skip, { passive: true }));
}

export function hideSplash(minMs = ANIMATION_MS) {
  if (ready) return;
  ready = true;
  if (skipped) return leave(true);
  const reduce = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
  const wait = reduce ? 0 : Math.max(0, minMs - performance.now());
  window.setTimeout(() => leave(false), wait);
}
