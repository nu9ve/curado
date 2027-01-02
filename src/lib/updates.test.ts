import { afterEach, expect, test } from 'bun:test';
import { setLanguage } from './language';
import { updatesNotice, type UpdatesView } from './updates';

afterEach(() => setLanguage('es'));

const quiet: UpdatesView = {
  installed: '0.3.0',
  available: null,
  announced: false,
  automatic: true,
  checking: false,
  said: null,
};
const found = { ...quiet, available: { version: '0.4.0', buildDate: '2027-02-01' } };

test('nothing is said unless there is something new or the person asked', () => {
  expect(updatesNotice(quiet)).toBeNull();
  // Skipped or put off: still known, not announced.
  expect(updatesNotice(found)).toBeNull();
});

test('a newer version says which one, its day and the one installed', () => {
  const notice = updatesNotice({ ...found, announced: true });
  expect(notice).toEqual({
    text: 'Hay una versión nueva de curado: 0.4.0, del 1 de febrero de 2027. Tienes la 0.3.0.',
    offers: true,
    asked: false,
  });
  setLanguage('en');
  expect(updatesNotice({ ...found, announced: true })?.text).toBe(
    'There is a newer version of curado: 0.4.0, from February 1, 2027. You have 0.3.0.',
  );
});

test('a check the person asked for always ends in words', () => {
  expect(updatesNotice({ ...quiet, checking: true })?.text).toStartWith('Buscando');
  expect(updatesNotice({ ...quiet, said: 'latest' })?.text).toContain('0.3.0');
  expect(updatesNotice({ ...quiet, said: 'failed' })?.text).toStartWith('No se pudo');
  // Asked for, a skipped version is told again.
  expect(updatesNotice({ ...found, said: 'available' })).toMatchObject({
    offers: true,
    asked: true,
  });
  // A failure never reads as being up to date, nor offers what was known before.
  expect(updatesNotice({ ...found, said: 'failed' })?.offers).toBe(false);
});
