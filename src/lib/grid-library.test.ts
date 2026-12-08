import { expect, test } from 'bun:test';
import {
  gridLibrary,
  libraryMap,
  MAP_SIZE,
  nextPlaylist,
  parseKeyName,
  trackFit,
} from './grid-library';

const track = (id: number, bpm: number | null, tonic: number | null, minor = true) => ({
  id,
  title: `t${id}`,
  bpm,
  key: tonic === null ? null : { tonic, minor },
});
const master = { bpm: 124, key: { tonic: 9, minor: true } };

test('a track fits the master by key and tempo, one of them, or neither', () => {
  expect(trackFit(track(1, 125, 9), master)).toBe(2);
  // Double tempo fits too; a relative major is compatible.
  expect(trackFit(track(2, 62, 0, false), master)).toBe(2);
  expect(trackFit(track(3, 140, 9), master)).toBe(3);
  expect(trackFit(track(4, 140, 3), master)).toBe(4);
  expect(trackFit(track(5, null, null), master)).toBe(1);
  expect(trackFit(track(6, 125, 9), { bpm: null, key: null })).toBe(1);
});

test('the map pages the list by its size and marks the selected track', () => {
  const list = Array.from({ length: 40 }, (_, i) => track(i + 1, 125, 9));
  const first = libraryMap(list, 3, false, master);
  expect(first.ids[0]).toBe(1);
  expect(first.codes[2]).toBe(2 | 8);
  const second = libraryMap(list, 35, false, master);
  expect(second.ids[0]).toBe(MAP_SIZE + 1);
  expect(second.codes.filter((c) => c === 0)).toHaveLength(MAP_SIZE - 8);
  // Only what fits: the clashing ones leave the map.
  const mixed = [track(1, 140, 3), track(2, 125, 9)];
  expect(libraryMap(mixed, null, true, master).ids).toEqual([2]);
});

test('playlists light by being there and shown, and step round the ends', () => {
  const playlists = [7, 8];
  const view = gridLibrary(playlists, 8, [], true, 'key');
  expect(view.playlists.slice(0, 3)).toEqual([1, 2, 0]);
  expect(view.sort).toBe(2);
  expect(nextPlaylist(playlists, 8, 1)).toBe(7);
  expect(nextPlaylist(playlists, null, -1)).toBe(8);
  expect(nextPlaylist([], null, 1)).toBeNull();
});

test('keys from a device read in Camelot or by name', () => {
  expect(parseKeyName('8A')).toEqual({ tonic: 9, minor: true });
  expect(parseKeyName('Am')).toEqual({ tonic: 9, minor: true });
  expect(parseKeyName('F#m')).toEqual({ tonic: 6, minor: true });
  expect(parseKeyName('D♭')).toEqual({ tonic: 1, minor: false });
  expect(parseKeyName('12B')).toEqual({ tonic: 4, minor: false });
  expect(parseKeyName('')).toBeNull();
  expect(parseKeyName('X')).toBeNull();
});
