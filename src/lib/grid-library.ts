import { harmony, outputBpm, transposeKey } from './music';
import type { MusicalKey, Slot } from './types';

/** What the map needs of a track, from the library or from a device. */
export interface MapTrack {
  id: number;
  title: string;
  bpm: number | null;
  key: MusicalKey | null;
}

const MAJOR = [8, 3, 10, 5, 12, 7, 2, 9, 4, 11, 6, 1];
const MINOR = [5, 12, 7, 2, 9, 4, 11, 6, 1, 8, 3, 10];
const NOTE_NAMES: Record<string, number> = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };
/** A key as a device's export writes it: Camelot (`8A`) or a note name (`Am`, `F#m`, `D♭`). */
export function parseKeyName(text: string | null | undefined): MusicalKey | null {
  const name = text?.trim().replace('♯', '#').replace('♭', 'b') ?? '';
  const camelot = /^(\d{1,2})([AB])$/i.exec(name);
  if (camelot) {
    const number = Number(camelot[1]);
    const minor = camelot[2].toUpperCase() === 'A';
    const tonic = (minor ? MINOR : MAJOR).indexOf(number);
    return tonic < 0 ? null : { tonic, minor };
  }
  const note = /^([A-G])([#b]?)(m|min|minor)?$/i.exec(name);
  if (!note) return null;
  const base = NOTE_NAMES[note[1].toUpperCase()];
  const shift = note[2] === '#' ? 1 : note[2] === 'b' ? -1 : 0;
  return { tonic: (base + shift + 12) % 12, minor: !!note[3] };
}

/** How many tracks the library page's map shows, and playlists it reaches with Shift. */
export const MAP_SIZE = 32;
export const PLAYLIST_PADS = 32;
/** How far a track's tempo may be from the master's and still fit. */
const TEMPO_FIT = 0.06;

/** What the master deck sounds like, for comparing tracks with it. */
export interface MasterSound {
  bpm: number | null;
  key: MusicalKey | null;
}
export function masterSound(slot: Slot | undefined): MasterSound {
  if (!slot || slot.duration <= 0) return { bpm: null, key: null };
  return {
    bpm: outputBpm(slot),
    key: transposeKey(slot.music.key, slot.tuning.semitones),
  };
}

/**
 * How a track fits the master deck, as the grid codes it: 1 not known, 2 key and tempo fit,
 * 3 one of them does, 4 neither. A tempo at double or half also fits.
 */
export function trackFit(track: Pick<MapTrack, 'bpm' | 'key'>, master: MasterSound): 1 | 2 | 3 | 4 {
  const bpm = track.bpm || null;
  const tempo =
    bpm && master.bpm
      ? [1, 2, 0.5].some((k) => Math.abs((bpm * k) / master.bpm! - 1) <= TEMPO_FIT)
      : null;
  const match = harmony(track.key, master.key);
  const key = match === null ? null : match !== 'clash';
  const known = [tempo, key].filter((v) => v !== null);
  if (!known.length) return 1;
  if (known.every(Boolean) && known.length === 2) return 2;
  if (known.some(Boolean)) return 3;
  return 4;
}

/**
 * The tracks the map shows: the list in its order, only the ones that fit if asked, in pages of
 * `MAP_SIZE` so a press does not move the page under the hand.
 */
export function libraryMap(
  list: MapTrack[],
  selected: number | null,
  fitOnly: boolean,
  master: MasterSound,
) {
  const shown = fitOnly ? list.filter((t) => trackFit(t, master) === 2) : list;
  const at = shown.findIndex((t) => t.id === selected);
  const anchor = at < 0 ? 0 : at - (at % MAP_SIZE);
  const page = shown.slice(anchor, anchor + MAP_SIZE);
  return {
    ids: page.map((t) => t.id),
    codes: Array.from({ length: MAP_SIZE }, (_, i) => {
      const track = page[i];
      if (!track) return 0;
      return trackFit(track, master) | (track.id === selected ? 8 : 0);
    }),
  };
}

/** What `midi_grid_library` takes. */
export interface GridLibrary {
  playlists: number[];
  tracks: number[];
  compatible: boolean;
  sort: number;
}
export function gridLibrary(
  playlists: number[],
  current: number | null,
  codes: number[],
  fitOnly: boolean,
  sort: string | null,
): GridLibrary {
  return {
    playlists: Array.from({ length: PLAYLIST_PADS }, (_, i) => {
      const playlist = playlists[i];
      if (playlist === undefined) return 0;
      return playlist === current ? 2 : 1;
    }),
    tracks: codes,
    compatible: fitOnly,
    sort: sort === 'bpm' ? 1 : sort === 'key' ? 2 : 0,
  };
}

/**
 * The playlist one step away from the one shown, round the ends; from elsewhere, the first or
 * last. The list is the open source's own: the library's, or the device's.
 */
export function nextPlaylist(playlists: number[], current: number | null, delta: number) {
  if (!playlists.length) return null;
  const at = current === null ? -1 : playlists.indexOf(current);
  if (at < 0) return playlists[delta > 0 ? 0 : playlists.length - 1];
  return playlists[(at + delta + playlists.length) % playlists.length];
}
