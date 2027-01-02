import type { QueueStatus } from './types';

export function canNavigate(queue: QueueStatus, direction: number) {
  if (!queue.active || queue.busy || !queue.count) return false;
  return (
    queue.repeat === 'all' || (direction > 0 ? queue.index + 1 < queue.count : queue.index > 0)
  );
}

export function upcomingPage(queue: QueueStatus, requested: number) {
  const size = 8;
  const first = queue.index + 1;
  const pages = Math.max(1, Math.ceil((queue.count - first) / size));
  const page = Math.min(requested, pages - 1);
  const start = first + page * size;
  return { page, pages, start, end: Math.min(queue.count, start + size) };
}
