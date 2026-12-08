import { expect, test } from 'bun:test';
import { activeFx } from './bridge';
import type { AppSnapshot } from './types';

test('what sounds on a channel reads touch, then its slots, then its Beat FX', () => {
  const off = { kind: 1, on: false, beats: 1, depth: 0.5, bpm: 0 };
  const audio = {
    beatFx: [{ ...off, kind: 3, on: true }, off],
    touchFx: [{ ...off, kind: 14, on: true }, off],
    fxSlots: [
      {
        slots: [
          { kind: 1, on: false },
          { kind: 7, on: true },
          { kind: 4, on: false },
        ],
        depth: 1,
        beats: 1,
      },
    ],
  } as unknown as AppSnapshot['audio'];
  expect(activeFx(audio, 0)).toBe('touch:14 fx2:7 beat:3');
  expect(activeFx(audio, 1)).toBe('');
  expect(activeFx(null, 0)).toBe('');
});
