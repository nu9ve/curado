import { describe, expect, test } from 'bun:test';
import { gridLabel, legend, padColor, padsFor } from './grid';
import type { GridPad, GridStatus } from './types';

const pad = (p: Partial<GridPad>): GridPad => ({
  control: 'pad-1-1',
  row: 1,
  col: 1,
  color: 'pink',
  idle: null,
  kind: 'cue',
  slot: 0,
  value: 0,
  position: null,
  shift: null,
  delete: null,
  ...p,
});

describe('grid legend', () => {
  test('labels name the action, its value and the deck', () => {
    expect(gridLabel({ kind: 'cue', slot: 1, value: 2 })).toContain('3 · B');
    expect(gridLabel({ kind: 'beatJump', slot: 0, value: -4 })).toContain('-4 · A');
    expect(gridLabel({ kind: 'beatFxOn', slot: 2, value: 1 })).toContain('Master');
    expect(gridLabel({ kind: 'trigger', slot: 4, value: 0 })).toContain('3');
    expect(gridLabel({ kind: 'loopMove', slot: 1, value: -1 })).toContain('◀ · B');
  });

  test('Shift and Delete show their layer color', () => {
    const cue = pad({
      shift: { kind: 'setCue', slot: 0, value: 0, color: 'white' },
      delete: { kind: 'clearCue', slot: 0, value: 0, color: 'red' },
    });
    const none = { shift: false, del: false, click: false };
    expect(padColor(cue, none)).toBe('pink');
    expect(padColor(cue, { ...none, shift: true })).toBe('white');
    expect(padColor(cue, { ...none, del: true })).toBe('red');
    const touch = pad({ click: { kind: 'beatTouch', slot: 0, value: 1, color: 'blue' } });
    expect(padColor(touch, { ...none, click: true })).toBe('blue');
    // Without a Delete layer, Click still decides.
    expect(padColor(touch, { ...none, click: true, del: true })).toBe('blue');
  });

  test('colors group what they mean on the page', () => {
    const pads = [
      pad({}),
      pad({ control: 'pad-1-2', col: 2, value: 1 }),
      pad({ control: 'pad-3-1', row: 3, color: 'orange', kind: 'toggleLoopBeats', value: 1 }),
    ];
    const groups = legend(pads, { shift: false, del: false, click: false });
    expect(groups.map((g) => g.color)).toEqual(['pink', 'orange']);
    expect(groups[0].names).toHaveLength(1);
  });

  test('a screen control finds the pads that drive it, a fader by its kind', () => {
    const grid = {
      pads: [
        pad({ kind: 'gain', slot: 0, position: 0.5, color: 'white' }),
        pad({ kind: 'cue', slot: 0, value: 3 }),
      ],
    } as GridStatus;
    expect(padsFor(grid, '0:gain:0')).toHaveLength(1);
    expect(padsFor(grid, '0:cue:3')).toHaveLength(1);
    expect(padsFor(grid, '0:cue:2')).toHaveLength(0);
    expect(padsFor(grid, '1:gain:0')).toHaveLength(0);
  });
});
