import { expect, test } from 'bun:test';
import { canNavigate, upcomingPage } from './queue';

const queue = {
  revision: 1,
  busy: false,
  count: 3,
  index: 0,
  active: true,
  repeat: 'off',
  error: null,
};

test('manual navigation follows the queue and only repeat-all wraps', () => {
  expect(canNavigate(queue, -1)).toBeFalse();
  expect(canNavigate(queue, 1)).toBeTrue();
  expect(canNavigate({ ...queue, index: 2 }, 1)).toBeFalse();
  expect(canNavigate({ ...queue, repeat: 'one' }, 1)).toBeTrue();
  expect(canNavigate({ ...queue, repeat: 'all' }, -1)).toBeTrue();
  expect(canNavigate({ ...queue, repeat: 'all', index: 2 }, 1)).toBeTrue();
  expect(canNavigate({ ...queue, active: false }, 1)).toBeFalse();
  expect(canNavigate({ ...queue, busy: true }, 1)).toBeFalse();
});

test('queue pages exclude history and current, including after deleting the last row', () => {
  expect(upcomingPage({ ...queue, count: 11, index: 1 }, 1)).toEqual({
    page: 1,
    pages: 2,
    start: 10,
    end: 11,
  });
  expect(upcomingPage({ ...queue, count: 10, index: 1 }, 1)).toEqual({
    page: 0,
    pages: 1,
    start: 2,
    end: 10,
  });
  expect(upcomingPage({ ...queue, index: 2 }, 0)).toEqual({ page: 0, pages: 1, start: 3, end: 3 });
  expect(upcomingPage({ ...queue, count: 2000 }, 249).end).toBe(2000);
});
