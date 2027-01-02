import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useSyncExternalStore } from 'react';
import type { Action, AppSnapshot, DeviceInfo, GridStatus } from './types';
import { masterSound } from './grid-library';
import { EMPTY_MIDI } from './types';
import { tr } from './language';
import { receivePositions } from './position';
export const native = isTauri();
let snapshot: AppSnapshot = {
  devices: [],
  mode: 'player',
  persistenceError: null,
  queue: {
    revision: 0,
    busy: false,
    count: 0,
    index: 0,
    active: false,
    repeat: 'off',
    error: null,
  },
  audio: null,
  output: null,
  error: native ? null : 'Vista previa web. Abre la app de escritorio para reproducir audio.',
  midi: EMPTY_MIDI,
};
const listeners = new Set<() => void>();
const subscribe = (cb: () => void) => {
  listeners.add(cb);
  return () => {
    listeners.delete(cb);
  };
};
export function useSnapshot() {
  return useSyncExternalStore(subscribe, () => snapshot);
}
let devices: DeviceInfo[] = [];
/** Stable between changes, so subscribers do not render with every 20 Hz snapshot. */
export function useDevices() {
  return useSyncExternalStore(subscribe, () => devices);
}
let grid: GridStatus | undefined;
/** The grid's state, a new object only when it changes, so its dots do not redraw each frame. */
export function useGrid() {
  return useSyncExternalStore(subscribe, () => grid);
}
/** Whether a deck plays, a boolean so whoever waits for silence does not redraw with every snapshot. */
export function useDeckPlaying(): boolean {
  return useSyncExternalStore(
    subscribe,
    () => snapshot.audio?.slots.slice(0, 2).some((deck) => deck.playing) ?? false,
  );
}
/** The kinds a unit's touch voices play, one bit per kind: a number, so a pad redraws only when it changes. */
export function useTouchKinds(unit: number) {
  return useSyncExternalStore(subscribe, () => touchKinds(snapshot.audio, unit));
}
export function touchKinds(audio: AppSnapshot['audio'], unit: number): number {
  const kinds = audio?.touchKinds?.[unit];
  if (kinds !== undefined) return kinds;
  const touch = audio?.touchFx?.[unit];
  return touch?.on ? 1 << touch.kind : 0;
}
/**
 * What sounds on a channel besides the track, as `where:kind` joined by spaces: its touch effect,
 * its effect slots and its Beat FX. A string, so whoever shows it redraws only when it changes.
 */
export function useActiveFx(deck: number) {
  return useSyncExternalStore(subscribe, () => activeFx(snapshot.audio, deck));
}
export function activeFx(audio: AppSnapshot['audio'], deck: number): string {
  if (!audio) return '';
  const parts: string[] = [];
  const kinds = touchKinds(audio, deck);
  for (let kind = 0; kind < 16; kind++) if (kinds & (1 << kind)) parts.push(`touch:${kind}`);
  audio.fxSlots?.[deck]?.slots.forEach((slot, i) => {
    if (slot.on) parts.push(`fx${i + 1}:${slot.kind}`);
  });
  const beat = audio.beatFx?.[deck];
  if (beat?.on) parts.push(`beat:${beat.kind}`);
  return parts.join(' ');
}
/** The master deck's tempo and key, as a string that changes only when they do. */
export function useMasterSound(): string {
  return useSyncExternalStore(subscribe, () => {
    const audio = snapshot.audio;
    const sound = masterSound(audio?.slots[audio.masterDeck]);
    // Tenths of a BPM: finer movement would redraw the grid's map for nothing.
    return JSON.stringify({ ...sound, bpm: sound.bpm && Math.round(sound.bpm * 10) / 10 });
  });
}
export function useMode() {
  return useSyncExternalStore(subscribe, () => snapshot.mode);
}
export async function setSessionMode(mode: 'player' | 'mix') {
  if (native) await call('set_mode', { mode });
  update({ ...snapshot, mode });
}
export const getSnapshot = () => snapshot;
function update(s: AppSnapshot) {
  snapshot = s;
  if (JSON.stringify(s.devices) !== JSON.stringify(devices)) devices = s.devices;
  if (JSON.stringify(s.midi?.grid) !== JSON.stringify(grid)) grid = s.midi?.grid;
  listeners.forEach((f) => f());
}
export async function connect() {
  if (!native) return () => {};
  const unlisten = await listen<AppSnapshot>('engine:state', (e) => update(e.payload));
  const unlistenPosition = await listen<number[]>('engine:position', (e) =>
    receivePositions(e.payload),
  );
  const stop = () => {
    unlisten();
    unlistenPosition();
  };
  try {
    update(await invoke<AppSnapshot>('status'));
  } catch (e) {
    stop();
    throw e;
  }
  return stop;
}
export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!native)
    throw new Error(
      tr(
        'Esta función requiere curado de escritorio. Ejecuta bun run desktop.',
        'This feature requires the curado desktop app. Run bun run desktop.',
      ),
    );
  return invoke<T>(command, args);
}
export const control = (slot: number, kind: string, value = 0) =>
  call<void>('audio_action', { action: { slot, kind, value } satisfies Action });
// Sliders coalesce on the UI side. Transport events bypass this path.
const pending = new Map<string, Action>();
let scheduled = false;
export function parameter(
  slot: number,
  kind: string,
  value: number,
  onError: (e: unknown) => void,
) {
  // Sent in the order last set, so a release after a press is not undone by a later press.
  const key = `${slot}:${kind}`;
  pending.delete(key);
  pending.set(key, { slot, kind, value });
  if (scheduled) return;
  scheduled = true;
  window.setTimeout(() => {
    scheduled = false;
    for (const a of pending.values()) call<void>('audio_action', { action: a }).catch(onError);
    pending.clear();
  }, 16);
}
