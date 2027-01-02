import { expect, test } from 'bun:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { PlaylistOrder } from '../components/PlaylistOrder';
import { currentLanguage, setLanguage } from './language';
import { playlistOrder, sameOrder } from './playlist';

test('manual moves work in both directions without changing the source or running order', () => {
  const saved = [10, 20, 30, 40];
  expect(playlistOrder(saved, saved, 0, 3)).toEqual([20, 30, 40, 10]);
  expect(playlistOrder(saved, saved, 3, 1)).toEqual([10, 40, 20, 30]);
  expect(saved).toEqual([10, 20, 30, 40]);
  expect(playlistOrder(saved, saved, 0, -1)).toBeNull();
  expect(playlistOrder(saved, saved, 3, 4)).toBeNull();
});

test('filtered moves and saved column sorts keep hidden positions and reject invalid selections', () => {
  const saved = [1, 2, 3, 4, 5, 6];
  expect(playlistOrder(saved, [2, 4, 5], 0, 2)).toEqual([1, 4, 3, 5, 2, 6]);
  expect(playlistOrder(saved, [5, 4, 2])).toEqual([1, 5, 3, 4, 2, 6]);
  expect(playlistOrder(saved, [4, 4])).toBeNull();
  expect(playlistOrder(saved, [7, 2])).toBeNull();
  expect(playlistOrder(saved, [2, 4])).toBeNull();
  expect(sameOrder(saved, [...saved].reverse())).toBeFalse();
  expect(sameOrder(saved, [...saved, 7])).toBeFalse();
});

test('playlist order spans the table page boundary', () => {
  const ids = Array.from({ length: 1200 }, (_, i) => i + 1);
  const moved = playlistOrder(ids, ids, 499, 500)!;
  expect(moved.slice(498, 502)).toEqual([499, 501, 500, 502]);
  expect(sameOrder(playlistOrder(moved, moved, 500, 499)!, ids)).toBeTrue();
});

test('playlist controls label filtered moves and distinguish sorting from saving', () => {
  const language = currentLanguage();
  const render = (sorted: boolean, selected: number) =>
    renderToStaticMarkup(
      createElement(PlaylistOrder, {
        playlist: { id: 3, name: 'Set', tracks: [1, 2, 3, 4] },
        matches: sorted ? [4, 1] : [1, 4],
        selected,
        sorted,
        onReset: () => {},
        onEdit: async () => true,
        page: 0,
        size: 500,
        onPage: () => {},
      }),
    );
  try {
    setLanguage('es');
    const manual = render(false, 1);
    expect(manual).toContain('aria-label="Subir pista"');
    expect(manual).toContain('aria-label="Mover al final"');
    expect(manual).toContain('Solo se reordenan las coincidencias');
    expect(render(false, 2)).not.toContain('Subir pista');
    setLanguage('en');
    const sorted = render(true, 4);
    expect(sorted).toContain('Save order');
    expect(sorted).toContain('Show saved order');
    expect(sorted).not.toContain('Move track down');
  } finally {
    setLanguage(language);
  }
});
