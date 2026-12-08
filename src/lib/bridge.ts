import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useSyncExternalStore } from 'react';
import type { Action, AppSnapshot, DeviceInfo, GridStatus } from './types';
import { EMPTY_MIDI } from './types';
import { tr } from './language';
import { receivePositions } from './position';
export const native = isTauri();
let snapshot: AppSnapshot = {
  devices: [],
  mode: 'player',
  persistenceError: null,
  queue: { count: 0, index: 0, active: false, repeat: 'off', error: null },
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
