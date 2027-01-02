export const scenes = [
  ['Terreno', 'Terrain'],
  ['Órbita', 'Orbit'],
  ['Túnel', 'Tunnel'],
  ['Cintas', 'Ribbons'],
  ['Umbral', 'Gateway'],
  ['Osciloscopio', 'Scope'],
  ['Ciudad', 'City'],
  ['Anémona', 'Anemone'],
  ['Trébol', 'Trefoil'],
  ['Aurora', 'Aurora'],
] as const;
export const palettes = [
  ['Piel', 'Skin'],
  ['Glaciar', 'Glacier'],
  ['Ámbar', 'Amber'],
  ['Iris', 'Iris'],
] as const;
export const defaultVisual = {
  scene: 7,
  palette: 0,
  speed: 1,
  glow: 1,
  sensitivity: 1,
  cycle: false,
};
export type VisualSettings = typeof defaultVisual;
export function readVisual(input: unknown): VisualSettings {
  const v = (input ?? {}) as Partial<VisualSettings>;
  const number = (value: unknown, max: number, fallback = 1) =>
    typeof value === 'number' && value >= 0 && value <= max ? value : fallback;
  return {
    scene: Math.floor(number(v.scene, scenes.length - 1, 7)),
    palette: Math.floor(number(v.palette, palettes.length - 1, 0)),
    speed: number(v.speed, 2),
    glow: number(v.glow, 2),
    sensitivity: number(v.sensitivity, 3),
    cycle: v.cycle === true,
  };
}

export function visualShortcut(
  e: Pick<KeyboardEvent, 'code' | 'ctrlKey' | 'metaKey' | 'shiftKey' | 'altKey' | 'repeat'>,
) {
  if (e.repeat || e.metaKey || e.altKey) return;
  if (!e.ctrlKey || !e.shiftKey) return;
  switch (e.code) {
    case 'KeyV':
      return 'expand';
    case 'KeyC':
      return 'palette';
    case 'ArrowLeft':
      return 'previous';
    case 'ArrowRight':
      return 'next';
  }
}

export type Box = { x: number; y: number; width: number; height: number };
// Entering Mini changes the window dimensions before the next anchor mounts.
export function fitViewport(box: Box, width: number, height: number): Box {
  const ratio = Math.min(1, width / Math.max(box.width, 1), height / Math.max(box.height, 1));
  const w = box.width * ratio,
    h = box.height * ratio;
  return {
    x: Math.max(0, Math.min(box.x, width - w)),
    y: Math.max(0, Math.min(box.y, height - h)),
    width: w,
    height: h,
  };
}

export function interpolate(from: Box, to: Box, t: number): Box {
  const progress = Math.max(0, Math.min(1, t));
  const eased = progress * progress * (3 - 2 * progress);
  const blend = (a: number, b: number) => a + (b - a) * eased;
  return {
    x: blend(from.x, to.x),
    y: blend(from.y, to.y),
    width: blend(from.width, to.width),
    height: blend(from.height, to.height),
  };
}

// Native interpolation runs against the display clock. Only the portable
// canvas needs intermediate boxes from requestAnimationFrame.
export function viewerLocation(slot: string | undefined, reduced: boolean) {
  if (reduced) return 0;
  switch (slot) {
    case 'player':
      return 1;
    case 'mini':
      return 2;
    case 'expanded':
      return 3;
    default:
      return 4; // header
  }
}
export function visualPosition(
  from: Box | undefined,
  to: Box,
  elapsed: number,
  nativeReady: boolean,
  reduced: boolean,
) {
  if (!from || nativeReady || reduced || elapsed >= 320) return to;
  return interpolate(from, to, elapsed / 320);
}

// Both renderers keep the original aspect ratio while the library scrolls.
export function placement(box: Box, width: number, height: number, top = 0, bottom = height) {
  const { x, y, width: w, height: h } = box;
  const above = Math.max(0, top - y);
  const below = Math.max(0, y + h - bottom);
  if (w < 1 || h < 1 || h > height * 2 || x < -0.1 || x + w > width + 0.1 || above + below >= h - 1)
    return null;
  return {
    rect: [Math.max(x, 0) / width, y / height, Math.min(w, width) / width, h / height],
    clip: [above / height, below / height],
  };
}

// Latest geometry wins while the main thread applies a previous placement.
export function latestOnly<T>(apply: (value: T) => Promise<void>) {
  let pending: T | undefined,
    busy = false;
  return async (value: T) => {
    pending = value;
    if (busy) return;
    busy = true;
    try {
      while (pending !== undefined) {
        const next = pending;
        pending = undefined;
        await apply(next);
      }
    } finally {
      busy = false;
    }
  };
}
