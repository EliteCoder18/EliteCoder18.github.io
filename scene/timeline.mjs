export const CHAPTERS = [
  "Sealed block",
  "Opening the block",
  "Connecting circuits",
  "Charging the Bitcoin",
  "Reaching full charge",
  "Ready to release",
  "Drop and landing",
];

const poses = [
  { open: 0, wires: 0, coin: 0, charge: 0, height: 1, release: 0, orbit: 0 },
  { open: 0.15, wires: 0, coin: 0, charge: 0, height: 1, release: 0, orbit: 0.2 },
  { open: 1, wires: 0, coin: 0.12, charge: 0, height: 1, release: 0, orbit: 0.36 },
  { open: 1, wires: 1, coin: 1, charge: 0.16, height: 1, release: 0, orbit: 0.7 },
  { open: 1, wires: 1, coin: 1, charge: 0.72, height: 1, release: 0, orbit: 0.88 },
  { open: 1, wires: 1, coin: 1, charge: 1, height: 1, release: 0, orbit: 1 },
  { open: 1, wires: 1, coin: 1, charge: 1, height: 1, release: 0, orbit: 1.17 },
];

const clamp = value => Math.min(1, Math.max(0, value));
const ease = value => value * value * (3 - 2 * value);
const mix = (a, b, t) => t === 1 ? b : a + (b - a) * t;

export function readChapter(position, anchors, span) {
  let chapter = anchors.length - 1;
  while (chapter > 0 && position < anchors[chapter]) chapter -= 1;

  const charging = chapter === 3 || chapter === 4;
  const length = Math.min(charging ? Infinity : span, (anchors[chapter + 1] ?? Infinity) - anchors[chapter]);
  return { chapter, progress: clamp((position - anchors[chapter]) / Math.max(1, length)) };
}

export function sampleStory(chapter, progress) {
  const start = poses[chapter];

  if (chapter < CHAPTERS.length - 1) {
    const target = poses[chapter + 1];
    const t = ease(progress);
    return {
      open: mix(start.open, target.open, t),
      wires: mix(start.wires, target.wires, t),
      coin: mix(start.coin, target.coin, t),
      charge: mix(start.charge, target.charge, progress),
      height: start.height,
      release: start.release,
      orbit: mix(start.orbit, target.orbit, t),
      impact: 0,
    };
  }

  const release = ease(clamp(progress / 0.8));
  const flight = clamp((progress - 0.13) / 0.52);
  const bounce = clamp((progress - 0.65) / 0.25);
  const rebounds = Math.abs(Math.sin(bounce * Math.PI * 2)) * (1 - bounce) ** 2;
  const impact = progress >= 0.65 ? (1 - clamp((progress - 0.65) / 0.35)) ** 2 : 0;

  return {
    ...start,
    wires: 1 - ease(clamp(progress * 3.5)),
    charge: 1 - 0.24 * release,
    height: flight < 1 ? 1 - flight ** 2 : 0.12 * rebounds,
    release,
    orbit: mix(start.orbit, 1.62, ease(progress)),
    impact,
  };
}
