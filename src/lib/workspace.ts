import { useCallback, useState } from 'react';
import { parseSort } from './sorting';
import type { TrackSort } from './sorting';

export type SidePanel = 'library' | 'tools' | 'keyboard' | 'midi';
export interface Workspace {
  /** The sidebar is a rail of icons. Each mode remembers its own, since mixing needs the room. */
  railMix: boolean;
  railPlayer: boolean;
  panelOpen: boolean;
  panel: SidePanel;
  info: boolean;
  autoGain: boolean;
  badges: boolean;
  haptics: boolean;
  deckKeyNotation: 'camelot' | 'american';
  /** The sample bank last used. */
  bank: number;
  /** How track lists are ordered; none means the list's own order. */
  sort: TrackSort | null;
  /** Part of the width that goes to the console when the side panel is open. */
  split: number;
}
export const DEFAULT_WORKSPACE: Workspace = {
  railMix: true,
  railPlayer: false,
  panelOpen: true,
  panel: 'library',
  info: true,
  autoGain: false,
  badges: true,
  haptics: true,
  deckKeyNotation: 'camelot',
  bank: 0,
  sort: null,
  split: 0.72,
};
export const MIN_SPLIT = 0.35;
export const MAX_SPLIT = 0.82;
const key = 'curado.workspace.v2';

export function clampSplit(split: number): number {
  if (!Number.isFinite(split)) return DEFAULT_WORKSPACE.split;
  return Math.min(MAX_SPLIT, Math.max(MIN_SPLIT, split));
}

/** Anything stored can be old or edited by hand: each field falls back on its own. */
export function parseWorkspace(text: string | null | undefined): Workspace {
  let saved: Partial<Record<keyof Workspace, unknown>> = {};
  try {
    const parsed: unknown = JSON.parse(text ?? '{}');
    if (parsed && typeof parsed === 'object') saved = parsed;
  } catch {
    return DEFAULT_WORKSPACE;
  }
  const flag = (
    name: 'railMix' | 'railPlayer' | 'panelOpen' | 'info' | 'autoGain' | 'badges' | 'haptics',
  ) => {
    const value = saved[name];
    return typeof value === 'boolean' ? value : DEFAULT_WORKSPACE[name];
  };
  return {
    railMix: flag('railMix'),
    railPlayer: flag('railPlayer'),
    panelOpen: flag('panelOpen'),
    panel:
      saved.panel === 'tools' || saved.panel === 'keyboard' || saved.panel === 'midi'
        ? saved.panel
        : 'library',
    info: flag('info'),
    autoGain: flag('autoGain'),
    badges: flag('badges'),
    haptics: flag('haptics'),
    deckKeyNotation: saved.deckKeyNotation === 'american' ? 'american' : 'camelot',
    bank: saved.bank === 1 || saved.bank === 2 || saved.bank === 3 ? saved.bank : 0,
    sort: parseSort(saved.sort),
    split: typeof saved.split === 'number' ? clampSplit(saved.split) : DEFAULT_WORKSPACE.split,
  };
}

/** On a window too small for both, the panel would open over the console until closed. */
const NARROW_WINDOW = 1120;
function read(): Workspace {
  try {
    const stored = globalThis.localStorage?.getItem(key);
    if (!stored && globalThis.innerWidth < NARROW_WINDOW)
      return { ...DEFAULT_WORKSPACE, panelOpen: false };
    return parseWorkspace(stored);
  } catch {
    return DEFAULT_WORKSPACE;
  }
}

export function useWorkspace(): [Workspace, (change: Partial<Workspace>) => void] {
  const [workspace, setWorkspace] = useState(read);
  const update = useCallback((change: Partial<Workspace>) => {
    setWorkspace((current) => {
      const next = { ...current, ...change };
      try {
        globalThis.localStorage?.setItem(key, JSON.stringify(next));
      } catch {
        // A blocked or full store must not prevent using the view in this session.
      }
      return next;
    });
  }, []);
  return [workspace, update];
}

/** The list last open and its selection, so curado opens where it was left. */
export interface SavedView {
  view: string;
  selected: number | null;
}
const viewKey = 'curado.view.v1';
export function parseSavedView(text: string | null | undefined): SavedView | null {
  try {
    const saved: unknown = JSON.parse(text ?? 'null');
    if (!saved || typeof saved !== 'object') return null;
    const { view, selected } = saved as Partial<SavedView>;
    if (typeof view !== 'string' || !view || view.length > 400) return null;
    return {
      view,
      selected: typeof selected === 'number' && Number.isInteger(selected) ? selected : null,
    };
  } catch {
    return null;
  }
}
export function readSavedView(): SavedView | null {
  try {
    return parseSavedView(globalThis.localStorage?.getItem(viewKey));
  } catch {
    return null;
  }
}
export function saveView(view: SavedView) {
  try {
    globalThis.localStorage?.setItem(viewKey, JSON.stringify(view));
  } catch {
    // Storage can be blocked by the WebView; the next launch opens on the whole library.
  }
}
