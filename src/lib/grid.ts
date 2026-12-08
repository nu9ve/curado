import { actionLabel } from './keyboard';
import { tr } from './language';
import type { GridColor, GridLayer, GridPad, GridStatus } from './types';

/** The nine colors of `nu9ve-controller-map-v1` §2, as the Launchpad shows them. */
export const GRID_COLORS: Record<GridColor, string> = {
  red: '#ff3b30',
  orange: '#ff8a1f',
  yellow: '#ffd60a',
  green: '#34c759',
  cyan: '#32d2f5',
  blue: '#3a6cff',
  purple: '#a259ff',
  pink: '#ff4fa3',
  white: '#f2f2f2',
};

const deckName = (slot: number) => (slot === 0 ? 'A' : slot === 1 ? 'B' : '');
const BEAT_UNITS = new Set(['beatFx', 'beatFxOn', 'beatFxBeats', 'beatFxDepth']);
const WITH_VALUE = new Set([
  'loopBeats',
  'toggleLoopBeats',
  'roll',
  'beatJump',
  'loopScale',
  'beatFxBeats',
  'transpose',
  'transposeStep',
]);

/** What a grid control does, in the interface's words: "Hot cue 3 · A". */
export function gridLabel(
  action: Pick<GridLayer, 'kind' | 'slot' | 'value' | 'step'>,
  position?: number | null,
) {
  const { kind, slot, value } = action;
  const signed = (n: number) => (n > 0 ? `+${n}` : `${n}`);
  switch (kind) {
    case 'mode':
      return value === 1 ? tr('Modo Mezcla', 'Mix mode') : tr('Modo Player', 'Player mode');
    case 'pageNext':
      return tr('Página siguiente', 'Next page');
    case 'pagePrevious':
      return tr('Página anterior', 'Previous page');
    case 'listMove':
      return `${actionLabel(kind)} ${value < 0 ? '↑' : '↓'}`;
    case 'listLoad':
      return `${tr('Cargar en', 'Load to')} ${deckName(slot)}`;
    case 'bankMove':
      return `${actionLabel(kind)} ${signed(value)}`;
    case 'trigger':
      return `${tr('Sample', 'Sample')} ${slot - 1}`;
  }
  const name = kind === 'toggleLoopBeats' ? 'Loop' : actionLabel(kind);
  let detail = '';
  if (kind === 'cue') detail = ` ${value + 1}`;
  else if (WITH_VALUE.has(kind))
    detail = ` ${kind.startsWith('transpose') || kind === 'beatJump' ? signed(value) : value}`;
  else if (kind === 'colorFx') detail = value === 0 ? ' off' : ` ${value}`;
  if (action.step)
    detail += action.step > 0 ? tr(' ▲ un paso', ' ▲ one step') : tr(' ▼ un paso', ' ▼ one step');
  else if (position != null) detail += ` ${Math.round(position * 100)}%`;
  const where = BEAT_UNITS.has(kind) && slot === 2 ? 'Master' : deckName(slot);
  return `${name}${detail}${where ? ` · ${where}` : ''}`;
}

/** The pad's color with these modifiers held, as the device draws it. */
export function padColor(pad: GridPad, shift: boolean, del: boolean): GridColor {
  if (del && pad.delete) return pad.delete.color ?? pad.color;
  if (shift && pad.shift) return pad.shift.color ?? pad.color;
  return pad.color;
}

/** What a press does with these modifiers held. */
export function padAction(pad: GridPad, shift: boolean, del: boolean): GridLayer {
  if (del && pad.delete) return pad.delete;
  if (shift && pad.shift) return pad.shift;
  return { kind: pad.kind, slot: pad.slot, value: pad.value, color: pad.color };
}

/** The grid pads that drive a screen control, from its `slot:kind:value` key. */
export function padsFor(grid: GridStatus | undefined, key: string | undefined): GridPad[] {
  if (!grid?.pads?.length || !key) return [];
  const out: GridPad[] = [];
  for (const token of key.split(' ')) {
    const [slot, kind, value] = token.split(':');
    for (const pad of grid.pads) {
      if (pad.slot !== +slot || pad.kind !== kind) continue;
      // A positioned pad is part of a fader: it drives the control whatever value the key names.
      if (pad.position != null || pad.value === +value || value === undefined) out.push(pad);
    }
  }
  return out;
}

/** Colors and what each means on the shown page, in reading order. */
export function legend(pads: GridPad[], shift: boolean, del: boolean) {
  const groups = new Map<GridColor, Set<string>>();
  for (const pad of pads) {
    const color = padColor(pad, shift, del);
    const action = padAction(pad, shift, del);
    const name = gridLabel({ ...action, slot: -1 })
      .replace(/ [+-]?[\d.]+%?/g, '')
      .replace(/ · .*/, '')
      .trim();
    if (!groups.has(color)) groups.set(color, new Set());
    groups.get(color)!.add(name);
  }
  return [...groups].map(([color, names]) => ({ color, names: [...names] }));
}
