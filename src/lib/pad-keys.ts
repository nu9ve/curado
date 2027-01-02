import { useLayoutEffect } from 'react';
import type { Action, KeyBinding } from './types';
import {
  JUMP_PADS,
  KEY_PADS,
  LOOP_PADS,
  ROLL_PADS,
  TRIGGER_FX,
  samplePadIntent,
  type PadMode,
} from './console-pads';
import { DDJ_AUTO_LOOP_BEATS, DDJ_MANUAL_PADS, type DdjPadMode } from './ddj-sb-pads';
import { HANDS } from './keyboard';
import { DECK_TRIGGERS } from './trigger-fx';
import { control, getSnapshot, touchKinds } from './bridge';
import { feedback } from './feedback';

interface Panel {
  mode: PadMode | DdjPadMode;
  ddj?: boolean;
  classic?: boolean;
  shift?: boolean;
  empty: boolean;
  samples?: {
    selected: number | null;
    loading: number[];
    onLoad: (slot: number, id: number) => void;
  };
}

type Send = (action: Action) => void;
type Lift = () => void;
type Press = (binding: KeyBinding, send: Send) => Lift | boolean;

// Preserve custom bindings, dedicated transport CUE, Ctrl-delete and Alt-samples.
// The DDJ has only four visible pads per deck. Other keys keep their bindings.
export function padIndex(binding: KeyBinding, ddj = false) {
  const { slot, kind, value } = binding.action;
  if (
    binding.alt ||
    binding.ctrl ||
    kind !== (binding.shift ? 'setCue' : 'cue') ||
    HANDS[slot]?.pads[value] !== binding.code ||
    (ddj && value >= 4)
  )
    return -1;
  return value;
}

export function pressPad(
  binding: KeyBinding,
  panel: Panel,
  send: Send,
  audio = getSnapshot().audio,
): Lift | boolean {
  const pad = padIndex(binding, panel.ddj);
  if (pad < 0) return false;
  const { mode, ddj, samples } = panel;
  const index = binding.action.slot;
  const deck = audio?.slots[index];
  const shift = !!(binding.shift || panel.shift);
  const act = (kind: string, value = 0, slot = index) => send({ slot, kind, value });
  if (mode === 'samples' && samples) {
    const sample = pad + (ddj ? 4 * index : 0);
    const intent = samplePadIntent(
      sample,
      !!audio?.slots[sample + 2]?.id,
      samples.selected,
      shift,
      samples.loading.includes(sample + 2),
    );
    if (intent?.kind === 'load') samples.onLoad(intent.slot, intent.id);
    if (intent?.kind === 'trigger') act('trigger', 0, intent.slot);
    return true;
  }
  if (mode === 'cue' && panel.classic) return false;
  if (panel.empty || !deck) return true;
  switch (mode) {
    case 'cue':
    case 'loopcue':
      if (panel.shift) {
        if (deck.cues[pad] > 0) act('clearCue', pad);
      } else if (binding.shift || !(deck.cues[pad] > 0))
        act(mode === 'loopcue' ? 'setLoopCue' : 'setCue', pad);
      else act('cue', pad);
      break;
    case 'auto':
      if (deck.music.bpm || deck.looping) {
        if (shift) act('autoLoop');
        else act('toggleLoopBeats', DDJ_AUTO_LOOP_BEATS[pad]);
      }
      break;
    case 'manual': {
      const target = DDJ_MANUAL_PADS[shift ? 'shifted' : 'primary'][pad];
      if (target) act(target.kind, target.value);
      break;
    }
    case 'loop':
      act('toggleLoopBeats', LOOP_PADS[pad]);
      break;
    case 'jump':
      act('beatJump', JUMP_PADS[pad]);
      break;
    case 'keys':
    case 'keyboard':
      act('transpose', KEY_PADS[pad]);
      if (mode === 'keyboard') act('cue', 0);
      break;
    case 'roll':
      act('roll', ROLL_PADS[pad]);
      return () => act('rollEnd');
    case 'release':
      act('releaseFx', pad);
      if (pad === 5 || pad === 7) return () => act('releaseEnd');
      break;
    case 'trigger': {
      const trigger = DECK_TRIGGERS[index];
      const kind = TRIGGER_FX[pad];
      trigger.press(kind, shift, !!(touchKinds(audio, index) & (1 << kind)), act);
      return () => trigger.lift(kind, act);
    }
  }
  return true;
}

// Only a mounted console owns the pad row. Capture the original release even
// if the page, modifier or selection changes before keyup.
const panels = new Map<number, Press>();
const held = new Map<string, { deck: number; mode: Panel['mode']; lift: Lift }>();
export function releasePadKeys(code?: string, deck?: number) {
  for (const [key, press] of held) {
    if ((code === undefined || key === code) && (deck === undefined || press.deck === deck)) {
      held.delete(key);
      press.lift();
    }
  }
}

export function usePadKeys(index: number, panel: Panel) {
  useLayoutEffect(() => {
    panels.set(index, (binding, send) => {
      const result = pressPad(binding, panel, send);
      if (typeof result === 'function') {
        // A roll changes length in place. The earlier key no longer owns it.
        if (panel.mode === 'roll') {
          for (const [key, press] of held)
            if (press.deck === index && press.mode === 'roll') held.delete(key);
        }
        held.set(binding.code, { deck: index, mode: panel.mode, lift: result });
      }
      return result;
    });
    return () => {
      panels.delete(index);
    };
  });
  useLayoutEffect(() => () => releasePadKeys(undefined, index), [index, panel.mode]);
}

export function playPadKey(binding: KeyBinding, onError: (e: unknown) => void) {
  const press = panels.get(binding.action.slot);
  if (!press) return false;
  let first = true;
  return !!press(binding, (action) => {
    control(action.slot, action.kind, action.value).catch(onError);
    if (first) feedback({ ...binding, action });
    first = false;
  });
}
