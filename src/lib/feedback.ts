import { useSyncExternalStore } from 'react';
import type { Action, KeyBinding } from './types';
import { isMasterFx, actionLabel, bindingLabel } from './keyboard';
import { tr } from './language';

/**
 * Visual confirmation for keyboard actions. It animates the DOM directly through the
 * Web Animations API: no React render, no layout read, nothing on the audio path.
 * Controls opt in with `data-action="slot:kind:value"` (space separated) and keycaps
 * with `data-key="KeyQ"`.
 */
export const actionKey = (a: Pick<Action, 'slot' | 'kind' | 'value'>) =>
  `${a.slot}:${a.kind}:${a.value}`;

const reduced = () =>
  typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;

function flash(selector: string) {
  if (typeof document === 'undefined') return;
  const motion = !reduced();
  document.querySelectorAll<HTMLElement>(selector).forEach((el) => {
    el.animate(
      motion
        ? [
            { transform: 'scale(0.9)', filter: 'brightness(1.7) saturate(1.3)' },
            { transform: 'scale(1)', filter: 'none' },
          ]
        : [{ filter: 'brightness(1.7)' }, { filter: 'none' }],
      { duration: 280, easing: 'cubic-bezier(.2,.8,.2,1)' },
    );
  });
}

export interface HudEntry {
  id: number;
  key: string;
  label: string;
  slot: number;
}
let entries: HudEntry[] = [];
let counter = 0;
const listeners = new Set<() => void>();
const subscribe = (fn: () => void) => {
  listeners.add(fn);
  return () => {
    listeners.delete(fn);
  };
};
const emit = () => listeners.forEach((fn) => fn());
export const useHud = () => useSyncExternalStore(subscribe, () => entries);

export function describe(a: Action) {
  if (isMasterFx(a)) return `Master · ${actionLabel(a.kind)}`;
  if (['cueMix', 'cueLevel', 'masterCue', 'sampler', 'autoGain'].includes(a.kind))
    return `Mixer · ${actionLabel(a.kind)}`;
  const target = a.slot < 2 ? (a.slot ? 'B' : 'A') : `S${a.slot - 1}`;
  if (a.kind === 'crossfader' && ![0, 0.5, 1].includes(a.value))
    return `Crossfader ${Math.round(a.value * 100)}%`;
  if (a.kind === 'crossfader')
    return `Crossfader ${['A', tr('centro', 'center'), 'B'][Math.round(a.value * 2)]}`;
  if (['panic', 'master', 'playBoth', 'pauseBoth', 'cueBoth'].includes(a.kind))
    return `${actionLabel(a.kind)}${a.kind === 'cueBoth' ? ` ${a.value + 1}` : ''}`;
  const cue = ['cue', 'setCue'].includes(a.kind) ? ` ${a.value + 1}` : '';
  const nudge = a.kind === 'nudge' ? (a.value < 0 ? ' −' : ' +') : '';
  return `${target} · ${actionLabel(a.kind)}${cue}${nudge}`;
}

/** Called by the keyboard handler after the action has been sent to Rust. */
export function feedback(binding: KeyBinding, ok = true) {
  flash(`[data-action~="${CSS.escape(actionKey(binding.action))}"]`);
  flash(`[data-key="${CSS.escape(binding.code)}"]`);
  show(binding.action, bindingLabel(binding), ok);
}

/** A batch reflects actions already dispatched by the MIDI worker. Never echo them. */
export function midiFeedback(actions: Action[]) {
  const recent = actions.slice(-8);
  for (const action of recent) {
    if (typeof document !== 'undefined') flash(`[data-action~="${CSS.escape(actionKey(action))}"]`);
  }
  const last = recent.at(-1);
  if (last) show(last, 'MIDI', true);
}
function show(action: Action, key: string, ok: boolean) {
  const entry = {
    id: ++counter,
    key,
    label: ok ? describe(action) : `${describe(action)} · ${tr('no disponible', 'unavailable')}`,
    slot: action.slot,
  };
  // Continuous controllers refresh a single line, leaving keyboard history readable.
  const prior = key === 'MIDI' ? entries.filter((e) => e.key !== key) : entries;
  entries = [...prior.slice(-3), entry];
  emit();
  setTimeout(() => {
    if (!entries.includes(entry)) return;
    entries = entries.filter((e) => e.id !== entry.id);
    emit();
  }, 1100);
}
