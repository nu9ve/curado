import { harmony, outputBpm, transposeKey } from './music';
import type { MusicalKey, Slot, Track } from './types';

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
export function trackFit(track: Track, master: MasterSound): 1 | 2 | 3 | 4 {
  const bpm = track.music?.bpm ?? null;
  const tempo =
    bpm && master.bpm
      ? [1, 2, 0.5].some((k) => Math.abs((bpm * k) / master.bpm! - 1) <= TEMPO_FIT)
      : null;
  const match = harmony(track.music?.key ?? null, master.key);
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
  list: Track[],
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
  playlists: { id: number }[],
  view: string,
  codes: number[],
  fitOnly: boolean,
  sort: string | null,
): GridLibrary {
  return {
    playlists: Array.from({ length: PLAYLIST_PADS }, (_, i) => {
      const playlist = playlists[i];
      if (!playlist) return 0;
      return view === `playlist:${playlist.id}` ? 2 : 1;
    }),
    tracks: codes,
    compatible: fitOnly,
    sort: sort === 'bpm' ? 1 : sort === 'key' ? 2 : 0,
  };
}

/** The playlist one step away from the one shown, round the ends; from elsewhere, the first or last. */
export function nextPlaylist(playlists: { id: number }[], view: string, delta: number) {
  if (!playlists.length) return null;
  const at = playlists.findIndex((p) => view === `playlist:${p.id}`);
  if (at < 0) return playlists[delta > 0 ? 0 : playlists.length - 1].id;
  return playlists[(at + delta + playlists.length) % playlists.length].id;
}
