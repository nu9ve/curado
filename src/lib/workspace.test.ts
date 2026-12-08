import { expect, test } from 'bun:test';
import {
  clampSplit,
  DEFAULT_WORKSPACE,
  MAX_SPLIT,
  MIN_SPLIT,
  parseSavedView,
  parseWorkspace,
} from './workspace';

test('a stored workspace survives bad or partial data field by field', () => {
  for (const text of [null, undefined, '', 'not json', '3', 'null'])
    expect(parseWorkspace(text)).toEqual(DEFAULT_WORKSPACE);
  const mixed = parseWorkspace('{"railMix":false,"panel":"nope","split":"x","info":false}');
  expect(mixed).toEqual({ ...DEFAULT_WORKSPACE, railMix: false, info: false });
  expect(parseWorkspace('{"panel":"tools"}').panel).toBe('tools');
});

test('the divider cannot hide either side', () => {
  expect(clampSplit(0)).toBe(MIN_SPLIT);
  expect(clampSplit(1)).toBe(MAX_SPLIT);
  expect(clampSplit(0.5)).toBe(0.5);
  expect(clampSplit(Number.NaN)).toBe(DEFAULT_WORKSPACE.split);
  expect(parseWorkspace('{"split":9}').split).toBe(MAX_SPLIT);
});

test('deck displays default to Camelot and remember the alternate notation', () => {
  expect(parseWorkspace('{}').deckKeyNotation).toBe('camelot');
  expect(parseWorkspace('{"deckKeyNotation":"unknown"}').deckKeyNotation).toBe('camelot');
  expect(parseWorkspace('{"deckKeyNotation":"american"}').deckKeyNotation).toBe('american');
});

test('mixing starts with the rail and listening with the full sidebar', () => {
  expect(DEFAULT_WORKSPACE.railMix).toBe(true);
  expect(DEFAULT_WORKSPACE.railPlayer).toBe(false);
});

test('the saved list reads back, and anything else is no list', () => {
  expect(parseSavedView('{"view":"playlist:3","selected":12}')).toEqual({
    view: 'playlist:3',
    selected: 12,
  });
  expect(parseSavedView('{"view":"device:USB:playlist:4","selected":"x"}')).toEqual({
    view: 'device:USB:playlist:4',
    selected: null,
  });
  for (const text of [null, '', 'nope', '{"view":""}', '{"view":3}', '[]'])
    expect(parseSavedView(text)).toBeNull();
});
