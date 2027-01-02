import { test, expect } from 'bun:test';
import { DEFAULT_KEYS } from './keyboard';
import { padIndex, pressPad } from './pad-keys';
import { EMPTY_SLOT, type Audio, type Action } from './types';
import { describe } from './feedback';
import { targetLabel } from './midi';

const binding = (code: string, shift = false) =>
  DEFAULT_KEYS.find((b) => b.code === code && b.shift === shift && !b.ctrl && !b.alt)!;
function fixture() {
  const audio = {
    slots: Array.from({ length: 10 }, (_, i) => ({
      ...EMPTY_SLOT,
      id: i + 1,
      cues: [1, 0, 0, 0, 0, 0, 0, 0],
      music: { ...EMPTY_SLOT.music, bpm: 120 },
    })),
  } as Audio;
  const actions: Action[] = [];
  const loads: number[][] = [];
  const samples = {
    selected: 62,
    loading: [] as number[],
    onLoad: (slot: number, id: number) => loads.push([slot, id]),
  };
  const hit = (
    code: string,
    mode: Parameters<typeof pressPad>[1]['mode'],
    shift = false,
    ddj = false,
  ) =>
    pressPad(
      binding(code, shift),
      { mode, empty: false, ddj, samples },
      (a) => actions.push(a),
      audio,
    );
  return { actions, loads, hit, samples };
}

test('only factory pad positions follow the panel, not a different mapping or dedicated CUE', () => {
  expect(DEFAULT_KEYS.filter((b) => padIndex(b) >= 0)).toHaveLength(32);
  expect(DEFAULT_KEYS.filter((b) => padIndex(b, true) >= 0)).toHaveLength(16);
  for (const key of ['KeyD', 'KeyK', 'KeyF']) expect(padIndex(binding(key))).toBe(-1);
  expect(padIndex({ ...binding('Digit1'), action: binding('Digit2').action })).toBe(-1);
  expect(padIndex({ ...binding('Digit1'), ctrl: true })).toBe(-1);
});

test('RX3 pads resolve both decks, stored cues, loops, jumps and pitch in engine order', () => {
  const { hit, actions } = fixture();
  hit('Digit1', 'cue');
  hit('Digit2', 'cue');
  hit('KeyP', 'loopcue');
  hit('Digit8', 'loop');
  hit('KeyR', 'jump');
  hit('Digit7', 'keys');
  hit('KeyW', 'keyboard');
  expect(actions.map((a) => [a.slot, a.kind, a.value])).toEqual([
    [0, 'cue', 0],
    [0, 'setCue', 1],
    [1, 'setLoopCue', 7],
    [1, 'toggleLoopBeats', 0.5],
    [0, 'beatJump', 16],
    [1, 'transpose', -3],
    [0, 'transpose', 2],
    [0, 'cue', 0],
  ]);
});

test('each held keyboard effect has a release, one-shot release effects do not', () => {
  const { hit, actions } = fixture();
  const roll = hit('KeyW', 'roll');
  const touch = hit('Digit7', 'trigger');
  const other = hit('Digit8', 'trigger');
  const duck = hit('KeyP', 'release');
  expect(hit('Digit2', 'release')).toBe(true);
  for (const lift of [touch, roll, duck, other]) {
    if (typeof lift !== 'function') throw new Error('missing lift');
    lift();
  }
  expect(actions.slice(-4).map((a) => [a.slot, a.kind, a.value])).toEqual([
    [1, 'fxTouchEnd', 2],
    [0, 'rollEnd', 0],
    [1, 'releaseEnd', 0],
    [1, 'fxTouchEnd', 4],
  ]);
});

test('DDJ keys use four pads, manual layers, spare keys and separate sample halves', () => {
  const { hit, actions, samples, loads } = fixture();
  hit('Digit0', 'auto', false, true);
  hit('Digit4', 'manual', true, true);
  hit('Digit3', 'manual', true, true);
  expect(hit('KeyQ', 'manual', false, true)).toBe(false);
  hit('Digit7', 'samples', false, true);
  hit('Digit7', 'samples', true, true);
  samples.loading.push(6);
  hit('Digit7', 'samples', false, true);
  hit('Digit7', 'samples');
  expect(actions.map((a) => [a.slot, a.kind, a.value])).toEqual([
    [1, 'toggleLoopBeats', 8],
    [0, 'loopScale', 2],
    [6, 'trigger', 0],
    [2, 'trigger', 0],
  ]);
  expect(loads).toEqual([[6, 62]]);
});

test('mixed targets in the HUD and MIDI settings distinguish master, channel and sample one', () => {
  for (const kind of ['fxTouch', 'fxTouchDepth', 'beatFxOn']) {
    const a = { slot: 2, kind, value: 1 };
    expect(describe(a)).toStartWith('Master ·');
    expect(targetLabel(a)).toStartWith('Master ·');
    expect(describe({ ...a, slot: 1 })).toStartWith('B ·');
  }
  expect(describe({ slot: 2, kind: 'trigger', value: 0 })).toStartWith('S1 ·');
});
