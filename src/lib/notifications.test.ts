import { describe, expect, test } from 'bun:test';
import {
  NOTIFICATION_KINDS,
  deliveryLabel,
  kindLabel,
  toggleKind,
  wants,
  type NotificationSettings,
} from './notifications';

const base: NotificationSettings = {
  version: 1,
  enabled: true,
  scope: 'all',
  off: [],
  chosen: [...NOTIFICATION_KINDS],
  sound: 'system',
  hideDetail: false,
  language: 'es',
};

describe('notification settings', () => {
  test('the catalog matches Rust and every kind has a label', () => {
    expect(NOTIFICATION_KINDS).toEqual([
      'import_done',
      'analysis_done',
      'stems_done',
      'action_failed',
    ]);
    for (const kind of NOTIFICATION_KINDS) expect(kindLabel(kind).length).toBeGreaterThan(0);
  });
  test('unticking under «todo» adds an exception, and changing scope keeps both lists', () => {
    const off = toggleKind(base, 'analysis_done', false);
    expect(off.off).toEqual(['analysis_done']);
    expect(wants(off, 'analysis_done')).toBe(false);
    expect(wants(off, 'stems_done')).toBe(true);
    const chosen = toggleKind({ ...off, scope: 'chosen' }, 'import_done', false);
    expect(chosen.off).toEqual(['analysis_done']);
    expect(chosen.chosen).toEqual(['analysis_done', 'stems_done', 'action_failed']);
    expect(wants(chosen, 'import_done')).toBe(false);
    expect(wants(chosen, 'analysis_done')).toBe(true);
    const back = { ...chosen, scope: 'all' as const };
    expect(wants(back, 'analysis_done')).toBe(false);
    expect(wants(back, 'import_done')).toBe(true);
  });
  test('toggling twice never duplicates', () => {
    const twice = toggleKind(toggleKind(base, 'stems_done', false), 'stems_done', false);
    expect(twice.off).toEqual(['stems_done']);
    expect(toggleKind(twice, 'stems_done', true).off).toEqual([]);
  });
  test('a withheld copy says why', () => {
    const withheld = { id: 'x', kind: null, attempts: 0, status: 'withheld' as const };
    expect(deliveryLabel({ ...withheld, reason: 'limit' })).toContain('límite');
    expect(deliveryLabel({ ...withheld, reason: 'notifications_disabled' })).toContain('sistema');
  });
});
