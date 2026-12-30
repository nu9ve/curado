import { afterEach, expect, test } from 'bun:test';
import { currentLanguage, firstLanguage, setLanguage, tr, validLanguage } from './language';
import { actionLabel } from './keyboard';
import { deckStatus, describeHint } from './hints';
import { DEFAULT_KEYS } from './keyboard';
import type { AppSnapshot } from './types';

afterEach(() => setLanguage('es'));

test('language falls back to Spanish and switches without changing the strings', () => {
  expect(validLanguage(null)).toBe('es');
  expect(validLanguage('fr')).toBe('es');
  setLanguage('en');
  expect(currentLanguage()).toBe('en');
  expect(tr('pista', 'track')).toBe('track');
  setLanguage('es');
  expect(tr('pista', 'track')).toBe('pista');
});

test('until the person chooses, curado speaks the language of the system', () => {
  expect(firstLanguage(null, 'en-MX')).toBe('en');
  expect(firstLanguage(null, 'es-MX')).toBe('es');
  expect(firstLanguage(null, 'fr-FR')).toBe('es');
  expect(firstLanguage(null, undefined)).toBe('es');
  expect(firstLanguage('es', 'en-US')).toBe('es');
});

test('English action help and transport status follow the selected language', () => {
  setLanguage('en');
  expect(actionLabel('setCue')).toBe('Save cue');
  expect(deckStatus(null, 0)).toBe('No track');
  const hint = describeHint({ label: '', actions: '0:cue:0' }, DEFAULT_KEYS, {
    mode: 'mix',
    audio: null,
  } as AppSnapshot);
  expect(hint.label).toContain('Hot cue 1');
  expect(hint.summary).toBe('Jump to the hot cue and play.');
  setLanguage('es');
  expect(actionLabel('setCue')).toBe('Guardar cue');
  expect(deckStatus(null, 0)).toBe('Sin pista');
});
