import { useEffect, useMemo, useState } from 'react';
import { ArrowDown, ArrowUp, ListMusic, Shuffle, X } from 'lucide-react';
import { call } from '../lib/bridge';
import { tr } from '../lib/language';
import { upcomingPage } from '../lib/queue';
import type { QueueStatus, Track } from '../lib/types';

type Edit =
  | { kind: 'move'; from: number; to: number }
  | { kind: 'remove'; index: number }
  | { kind: 'repeat'; value: string }
  | { kind: 'shuffle' | 'stop' };

export function QueueEditor({
  tracks,
  queue,
  onError,
}: {
  tracks: Track[];
  queue: QueueStatus;
  onError: (e: unknown) => void;
}) {
  const [open, setOpen] = useState(false);
  const [list, setList] = useState<{ revision: number; ids: number[] }>();
  const [requested, setPage] = useState(0);
  const [saving, setSaving] = useState(false);
  const { revision, index, count, busy } = queue;
  const left = count - index - 1;
  const { page, pages, start, end } = upcomingPage(queue, requested);
  // Keep the order out of the 20 Hz snapshot, and never bind old rows to a newer revision.
  useEffect(() => {
    if (!open || busy) return;
    let live = true;
    void call<number[]>('queue_entries', { revision })
      .then((ids) => {
        if (live) setList({ revision, ids });
      })
      .catch((error) => {
        if (live) onError(error);
      });
    return () => {
      live = false;
    };
  }, [open, busy, revision, onError]);
  const names = useMemo(
    () => (open ? new Map(tracks.map((track) => [track.id, track.title])) : null),
    [tracks, open],
  );
  const disabled = busy || saving;
  const edit = (edit: Edit) => {
    setSaving(true);
    void call('edit_queue', { revision, edit })
      .catch(onError)
      .finally(() => setSaving(false));
  };
  return (
    <div className="queue-editor">
      <button
        className="queue-toggle"
        aria-expanded={open}
        onClick={() => {
          setPage(0);
          setOpen(!open);
        }}
      >
        <ListMusic size={16} /> {tr('Editar cola', 'Edit queue')} · {left}{' '}
        {tr('por escuchar', 'up next')}
      </button>
      {open && (
        <>
          <div className="queue-tools">
            <select
              aria-label={tr('Repetir cola activa', 'Repeat active queue')}
              value={queue.repeat}
              disabled={disabled}
              onChange={(e) => edit({ kind: 'repeat', value: e.target.value })}
            >
              <option value="off">{tr('Sin repetir', 'Repeat off')}</option>
              <option value="one">{tr('Repetir pista', 'Repeat track')}</option>
              <option value="all">{tr('Repetir todo', 'Repeat all')}</option>
            </select>
            <button
              disabled={disabled || left < 2}
              onClick={() => {
                setPage(0);
                edit({ kind: 'shuffle' });
              }}
            >
              <Shuffle size={14} /> {tr('Aleatorio', 'Shuffle')}
            </button>
            <button disabled={disabled} onClick={() => edit({ kind: 'stop' })}>
              {tr('Vaciar cola', 'Clear queue')}
            </button>
          </div>
          {left > 0 && list?.revision === revision && (
            <ol start={start + 1}>
              {list.ids.slice(start, end).map((id, i) => {
                const at = start + i;
                const title = names?.get(id) ?? tr('Pista no disponible', 'Unavailable track');
                return (
                  <li key={at}>
                    <span className="mono">{at + 1}</span>
                    <strong title={title}>{title}</strong>
                    <button
                      aria-label={tr('Subir', 'Move up') + ' ' + title}
                      disabled={disabled || at === index + 1}
                      onClick={() => edit({ kind: 'move', from: at, to: at - 1 })}
                    >
                      <ArrowUp size={14} />
                    </button>
                    <button
                      aria-label={tr('Bajar', 'Move down') + ' ' + title}
                      disabled={disabled || at === count - 1}
                      onClick={() => edit({ kind: 'move', from: at, to: at + 1 })}
                    >
                      <ArrowDown size={14} />
                    </button>
                    <button
                      aria-label={tr('Quitar de la cola', 'Remove from queue') + ' ' + title}
                      disabled={disabled}
                      onClick={() => edit({ kind: 'remove', index: at })}
                    >
                      <X size={14} />
                    </button>
                  </li>
                );
              })}
            </ol>
          )}
          {pages > 1 && (
            <div className="queue-tools">
              <button disabled={!page} onClick={() => setPage(page - 1)}>
                {tr('Anterior', 'Previous')}
              </button>
              <span className="mono">
                {page + 1} / {pages}
              </span>
              <button disabled={page + 1 === pages} onClick={() => setPage(page + 1)}>
                {tr('Siguiente', 'Next')}
              </button>
            </div>
          )}
        </>
      )}
    </div>
  );
}
