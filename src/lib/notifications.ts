// System notifications when a long action ends unseen (nu9ve-notifications-v1, ADR-043). Rust decides what
// is sent, when and how often; this side edits the settings and follows a click to the action it names.
import { listen } from '@tauri-apps/api/event';
import { call, native } from './bridge';
import { openAction } from './action-runs';
import { tr, type Language } from './language';

export type NotificationKind = 'import_done' | 'analysis_done' | 'stems_done' | 'action_failed';
export const NOTIFICATION_KINDS: readonly NotificationKind[] = [
  'import_done',
  'analysis_done',
  'stems_done',
  'action_failed',
];
export interface NotificationSettings {
  version: 1;
  enabled: boolean;
  scope: 'all' | 'chosen';
  off: NotificationKind[];
  chosen: NotificationKind[];
  sound: 'system' | 'none';
  hideDetail: boolean;
  language: Language;
}
export type NotificationPermission = 'granted' | 'denied' | 'not_determined' | 'unavailable';
export interface NotificationDelivery {
  id: string;
  kind: NotificationKind | null;
  status: 'queued' | 'sending' | 'sent' | 'failed' | 'withheld' | 'expired';
  reason: string | null;
  attempts: number;
}
export interface NotificationsOverview {
  settings: NotificationSettings;
  permission: NotificationPermission;
  withheldByLimit: number;
  limitPerHour: number;
  recent: NotificationDelivery[];
}

export function kindLabel(kind: NotificationKind): string {
  switch (kind) {
    case 'import_done':
      return tr('Importación terminada', 'Import finished');
    case 'analysis_done':
      return tr('Análisis terminado', 'Analysis finished');
    case 'stems_done':
      return tr('Stems listos', 'Stems ready');
    case 'action_failed':
      return tr('Una acción no pudo terminar', 'An action could not finish');
  }
}
/** Whether a kind is told under these settings, the channel aside (the same rule as Rust's `wants`). */
export function wants(settings: NotificationSettings, kind: NotificationKind): boolean {
  return settings.scope === 'all' ? !settings.off.includes(kind) : settings.chosen.includes(kind);
}
/** Turns one kind on or off in the list of the current scope; the other list keeps its choices. */
export function toggleKind(
  settings: NotificationSettings,
  kind: NotificationKind,
  on: boolean,
): NotificationSettings {
  const without = (list: NotificationKind[]) => list.filter((k) => k !== kind);
  if (settings.scope === 'all')
    return { ...settings, off: on ? without(settings.off) : [...without(settings.off), kind] };
  return {
    ...settings,
    chosen: on ? [...without(settings.chosen), kind] : without(settings.chosen),
  };
}
export function permissionLabel(permission: NotificationPermission): string {
  switch (permission) {
    case 'granted':
      return tr('Permitidos por el sistema', 'Allowed by the system');
    case 'denied':
      return tr('Bloqueados en Ajustes del Sistema', 'Blocked in System Settings');
    case 'not_determined':
      return tr('Se pedirá permiso al activarlos', 'Permission is asked when you turn them on');
    case 'unavailable':
      return tr(
        'No disponibles aquí: hacen falta la app instalada y macOS',
        'Not available here: they need the installed app on macOS',
      );
  }
}
export function deliveryLabel(delivery: NotificationDelivery): string {
  switch (delivery.status) {
    case 'sent':
      return tr('enviado', 'sent');
    case 'queued':
    case 'sending':
      return tr('en cola', 'queued');
    case 'expired':
      return tr('caducado', 'expired');
    case 'failed':
      return tr('falló', 'failed');
    case 'withheld':
      switch (delivery.reason) {
        case 'limit':
          return tr('retenido por el límite', 'held back by the limit');
        case 'notifications_disabled':
          return tr('retenido: bloqueados en el sistema', 'held back: blocked by the system');
        case 'channel_off':
          return tr('retenido: avisos apagados', 'held back: notifications off');
        default:
          return tr('retenido', 'held back');
      }
  }
}

/** A click on a notification shows the action it names (Rust brings the window forward first). */
export function connectNotificationClicks() {
  if (!native) return () => {};
  const stop = listen<string | null>('notification:open', (event) => {
    if (event.payload) openAction(event.payload);
  });
  return () => {
    void stop.then((unlisten) => unlisten());
  };
}
/** Titles follow the interface language. */
export function tellNotificationLanguage(language: Language) {
  if (native) void call('notifications_language', { language }).catch(() => {});
}
