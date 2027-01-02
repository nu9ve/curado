import { describe, expect, test } from 'bun:test';
import { DEFAULT_KEYS } from './keyboard';
import {
  defaultVisual,
  fitViewport,
  interpolate,
  latestOnly,
  palettes,
  placement,
  readVisual,
  scenes,
  visualShortcut,
  viewerLocation,
  visualPosition,
} from './visualizer';

describe('integrated viewer', () => {
  test('starts on the organic mesh and accepts saved settings only in native ranges', () => {
    expect(readVisual(null)).toEqual(defaultVisual);
    expect(defaultVisual.scene).toBe(7);
    expect(scenes).toHaveLength(10);
    expect(palettes).toHaveLength(4);
    expect(
      readVisual({ scene: 10, palette: 4, speed: -1, glow: Infinity, sensitivity: NaN, cycle: 1 }),
    ).toEqual(defaultVisual);
    const saved = { scene: 9, palette: 3, speed: 0, glow: 2, sensitivity: 3, cycle: true };
    expect(readVisual(saved)).toEqual(saved);
  });
  test('leaves mixer, system and repeat keys alone', () => {
    const key = {
      ctrlKey: true,
      shiftKey: true,
      altKey: false,
      metaKey: false,
      repeat: false,
      code: 'KeyV',
    };
    for (const [code, action] of Object.entries({
      KeyV: 'expand',
      KeyC: 'palette',
      ArrowLeft: 'previous',
      ArrowRight: 'next',
    })) {
      expect(visualShortcut({ ...key, code })).toBe(action);
      for (const extra of [
        { metaKey: true },
        { altKey: true },
        { repeat: true },
        { ctrlKey: false },
        { shiftKey: false },
      ]) {
        expect(visualShortcut({ ...key, code, ...extra })).toBeUndefined();
      }
    }
    for (const k of DEFAULT_KEYS) {
      expect(
        visualShortcut({
          ...key,
          code: k.code,
          ctrlKey: !!k.ctrl,
          altKey: !!k.alt,
          shiftKey: k.shift,
        }),
      ).toBeUndefined();
    }
    const esc = { ...key, code: 'Escape', ctrlKey: false, shiftKey: false };
    expect(visualShortcut(esc)).toBeUndefined();
  });
  test('clips partial scroll without stretching and suspends outside the viewport', () => {
    const box = { x: 200, y: -80, width: 600, height: 420 };
    expect(placement(box, 1000, 500, 60, 310)).toEqual({
      rect: [0.2, -0.16, 0.6, 0.84],
      clip: [0.28, 0.06],
    });
    expect(placement(box, 1000, 500, 340, 420)).toBeNull();
    expect(placement(box, 380, 132)).toBeNull();
    expect(placement({ ...box, width: 0 }, 1000, 500)).toBeNull();
  });
  test('an interrupted transition to Mini stays in the resized window', () => {
    const player = { x: 694, y: 80, width: 690, height: 420 };
    const full = { x: 240, y: 60, width: 1160, height: 700 };
    const mini = { x: 16, y: 39, width: 78, height: 70 };
    expect(interpolate(player, full, 0)).toEqual(player);
    expect(interpolate(player, full, 1)).toEqual(full);
    const resized = fitViewport(interpolate(player, full, 0.35), 380, 132);
    for (let i = 0; i <= 60; i++) {
      const box = interpolate(resized, mini, i / 60);
      expect(placement(box, 380, 132)).not.toBeNull();
      expect(box.x + box.width).toBeLessThanOrEqual(380.001);
      expect(box.y + box.height).toBeLessThanOrEqual(132.001);
    }
  });
  test('Metal receives a single destination while Canvas follows the same duration', () => {
    const from = { x: 340, y: 120, width: 420, height: 350 };
    const to = { x: 660, y: 12, width: 70, height: 32 };
    const targets = new Set<string>();
    for (let ms = 0; ms < 330; ms += 8) {
      targets.add(JSON.stringify(visualPosition(from, to, ms, true, false)));
      expect(visualPosition(from, to, ms, false, true)).toBe(to);
    }
    expect(targets.size).toBe(1);
    expect(visualPosition(from, to, 160, false, false)).toEqual({
      x: 500,
      y: 66,
      width: 245,
      height: 191,
    });
    expect(visualPosition(from, to, 320, false, false)).toBe(to);
    expect(
      ['player', 'mini', 'expanded', undefined].map((slot) => viewerLocation(slot, false)),
    ).toEqual([1, 2, 3, 4]);
    expect(viewerLocation('mini', true)).toBe(0);
  });
  test('a busy native host receives only the latest pending position or hide', async () => {
    const values: number[] = [];
    let resume!: () => void;
    const waiting = new Promise<void>((resolve) => {
      resume = resolve;
    });
    const submit = latestOnly<number>(async (value) => {
      values.push(value);
      await waiting;
    });
    const first = submit(1);
    for (let i = 2; i < 100; i++) void submit(i);
    void submit(0);
    expect(values).toEqual([1]);
    resume();
    await first;
    expect(values).toEqual([1, 0]);
    await submit(5);
    expect(values).toEqual([1, 0, 5]);
  });
});
