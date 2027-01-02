// The notice of a newer curado (nu9ve-updates-v1, ADR-079). Rust asks GitHub and keeps the state
// (src-tauri/src/updates.rs); this side has the words and the store the notice and Settings read.
import { listen } from '@tauri-apps/api/event';
import { useSyncExternalStore } from 'react';
import { call, native } from './bridge';
import { currentLanguage, tr } from './language';

export interface UpdatesView {
  installed: string;
  available: { version: string; buildDate: string } | null;
  announced: boolean;
  automatic: boolean;
  checking: boolean;
  said: 'available' | 'latest' | 'failed' | null;
}
export type UpdatesStep =
  'read' | 'check' | 'download' | 'later' | 'skip' | 'close' | 'ask_alone' | 'never_ask_alone';

/** What the notice says, and whether it offers the download. */
export interface UpdatesNotice {
  text: string;
  offers: boolean;
  /** The person asked and waits for it: it shows even while music plays. */
  asked: boolean;
}

function day(date: string): string {
  const at = new Date(`${date}T00:00:00Z`);
  if (Number.isNaN(at.getTime())) return date;
  return new Intl.DateTimeFormat(currentLanguage(), { dateStyle: 'long', timeZone: 'UTC' }).format(
    at,
  );
}

export function updatesNotice(view: UpdatesView): UpdatesNotice | null {
  const { available, installed, said } = view;
  if (view.checking)
    return {
      text: tr('Buscando una versión nueva…', 'Checking for a newer version…'),
      offers: false,
      asked: true,
    };
  if (said === 'failed')
    return {
      text: tr(
        'No se pudo saber si hay una versión nueva. Revisa tu conexión e inténtalo más tarde.',
        'Could not find out if there is a newer version. Check your connection and try again later.',
      ),
      offers: false,
      asked: true,
    };
  if (said === 'latest')
    return {
      text: tr(
        `Ya tienes la última versión de curado, la ${installed}.`,
        `You have the latest version of curado, ${installed}.`,
      ),
      offers: false,
      asked: true,
    };
  if (!available || !(said === 'available' || view.announced)) return null;
  return {
    text: tr(
      `Hay una versión nueva de curado: ${available.version}, del ${day(available.buildDate)}. Tienes la ${installed}.`,
      `There is a newer version of curado: ${available.version}, from ${day(available.buildDate)}. You have ${installed}.`,
    ),
    offers: true,
    asked: said === 'available',
  };
}

let view: UpdatesView = {
  installed: '',
  available: null,
  announced: false,
  automatic: true,
  checking: false,
  said: null,
};
const listeners = new Set<() => void>();
function show(next: UpdatesView) {
  view = next;
  listeners.forEach((listener) => listener());
}
export function useUpdates(): UpdatesView {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => view,
  );
}
/** Follows the state Rust keeps, from before this window loaded. */
export function connectUpdates() {
  if (!native) return () => {};
  const stop = listen<UpdatesView>('app:updates', (event) => show(event.payload));
  void stop.then(() => updatesStep('read')).catch((error) => console.error('updates', error));
  return () => {
    void stop.then((unlisten) => unlisten());
  };
}
export async function updatesStep(step: UpdatesStep): Promise<void> {
  if (native) show(await call<UpdatesView>('app_updates', { step }));
}
