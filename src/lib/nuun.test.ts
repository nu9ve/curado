import { afterEach, expect, test } from 'bun:test';
import { setLanguage } from './language';
import { selection, problem } from './nuun';
afterEach(() => setLanguage('es'));
test('selecting a catalog file sends identity and revision without a file path', () => {
  const source = {
    id: 'a',
    revision: 'r1',
    name: 'song.wav',
    online: true,
    path: '/private/music',
    sha256: 'example',
  };
  expect(selection({ id: 'p', name: 'Demo' }, source)).toEqual({
    project: { id: 'p', name: 'Demo' },
    asset: 'a',
    revision: 'r1',
  });
});
test('a missing catalog keeps local import available, and private errors stay local', () => {
  expect(problem('nuun_unavailable')).toContain('Importar música');
  setLanguage('en');
  expect(problem('nuun_unavailable')).toContain('Import music');
  expect(problem('nuun_changed')).toContain('revision');
  expect(problem('nuun_ambiguous')).toContain('copies');
  expect(problem('nuun_offline')).toContain('drive');
  expect(problem('/private/path')).not.toContain('private');
});
