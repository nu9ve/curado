import { useCallback, useEffect, useState } from 'react';
import { call, native } from '../lib/bridge';
import { tr, useLanguage } from '../lib/language';
import {
  NOTIFICATION_KINDS,
  deliveryLabel,
  kindLabel,
  permissionLabel,
  toggleKind,
  wants,
  type NotificationSettings,
  type NotificationsOverview,
} from '../lib/notifications';

/** Settings → Avisos, in the order of nu9ve-notifications-v1 §3: channel, scope, sound, test, permission. */
export function NotificationsSettings({ onError }: { onError: (e: unknown) => void }) {
  const language = useLanguage();
  const [overview, setOverview] = useState<NotificationsOverview | null>(null);
  const [saving, setSaving] = useState(false);
  const refresh = useCallback(() => {
    if (!native) return;
    call<NotificationsOverview>('notifications_get').then(setOverview).catch(onError);
  }, [onError]);
  useEffect(refresh, [refresh]);
  if (!native)
    return (
      <div className="settings-body">
        <p>
          {tr(
            'Los avisos viven en la app de escritorio.',
            'Notifications live in the desktop app.',
          )}
        </p>
      </div>
    );
  if (!overview) return null;
  const { settings, permission } = overview;
  const unavailable = permission === 'unavailable';
  const save = (next: NotificationSettings) => {
    setSaving(true);
    setOverview({ ...overview, settings: next });
    call<NotificationsOverview>('notifications_set', { settings: { ...next, language } })
      .then(setOverview)
      .catch((e) => {
        onError(e);
        refresh();
      })
      .finally(() => setSaving(false));
  };
  return (
    <div className="settings-body notifications-settings">
      <h3>{tr('te aviso cuando acabe.', 'i will tell you when it ends.')}</h3>
      <p className="small-print">
        {tr(
          'Sólo cuando curado no está al frente, una vez por acción. Lo que pasó queda siempre en el panel de acciones.',
          'Only when curado is not in front, once per action. What happened always stays in the actions panel.',
        )}
      </p>
      <label className="settings-check">
        <input
          type="checkbox"
          checked={settings.enabled}
          disabled={saving || unavailable}
          onChange={(e) => save({ ...settings, enabled: e.target.checked })}
        />
        {tr('Avisos del sistema', 'System notifications')}
      </label>
      <label>
        {tr('Qué avisar', 'What to tell')}
        <select
          value={settings.scope}
          disabled={!settings.enabled}
          onChange={(e) =>
            save({ ...settings, scope: e.target.value === 'chosen' ? 'chosen' : 'all' })
          }
        >
          <option value="all">
            {tr('Todo, salvo lo que desmarque', 'Everything but what I untick')}
          </option>
          <option value="chosen">{tr('Sólo lo que elija', 'Only what I choose')}</option>
        </select>
      </label>
      <fieldset className="notification-kinds" disabled={!settings.enabled}>
        {NOTIFICATION_KINDS.map((kind) => (
          <label key={kind} className="settings-check">
            <input
              type="checkbox"
              checked={wants(settings, kind)}
              onChange={(e) => save(toggleKind(settings, kind, e.target.checked))}
            />
            {kindLabel(kind)}
          </label>
        ))}
      </fieldset>
      <label>
        {tr('Sonido del aviso', 'Notification sound')}
        <select
          value={settings.sound}
          disabled={!settings.enabled}
          onChange={(e) =>
            save({ ...settings, sound: e.target.value === 'none' ? 'none' : 'system' })
          }
        >
          <option value="system">{tr('Del sistema', 'System')}</option>
          <option value="none">{tr('Ninguno', 'None')}</option>
        </select>
      </label>
      <label className="settings-check">
        <input
          type="checkbox"
          checked={settings.hideDetail}
          disabled={!settings.enabled}
          onChange={(e) => save({ ...settings, hideDetail: e.target.checked })}
        />
        {tr(
          'Ocultar el detalle (se ve con la pantalla bloqueada)',
          'Hide the detail (it shows on the lock screen)',
        )}
      </label>
      <div className="settings-row">
        <button
          disabled={!settings.enabled || saving}
          onClick={() =>
            call('notifications_test')
              .then(() => window.setTimeout(refresh, 800))
              .catch(onError)
          }
        >
          {tr('Enviar aviso de prueba', 'Send a test notification')}
        </button>
        {permission === 'denied' && (
          <button onClick={() => call('notifications_system_settings').catch(onError)}>
            {tr('Abrir Ajustes del Sistema', 'Open System Settings')}
          </button>
        )}
      </div>
      <p className="small-print" role="status">
        {permissionLabel(permission)}
        {overview.withheldByLimit > 0 &&
          ` · ${tr(
            `${overview.withheldByLimit} retenidos en la última hora (máximo ${overview.limitPerHour})`,
            `${overview.withheldByLimit} held back in the last hour (at most ${overview.limitPerHour})`,
          )}`}
      </p>
      {overview.recent.length > 0 && (
        <ul className="small-print notification-recent">
          {overview.recent.map((delivery, i) => (
            <li key={`${delivery.id}-${i}`}>
              {delivery.kind ? kindLabel(delivery.kind) : tr('Prueba', 'Test')}:{' '}
              {deliveryLabel(delivery)}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
