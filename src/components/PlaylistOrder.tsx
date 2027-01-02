import { ArrowDown, ArrowUp, ArrowUpToLine, ArrowDownToLine, Undo2 } from 'lucide-react';
import { useState } from 'react';
import { tr } from '../lib/language';
import { playlistOrder, sameOrder } from '../lib/playlist';
import type { LibraryEdit, Playlist } from '../lib/types';

export function PlaylistOrder({
  playlist,
  matches,
  selected,
  sorted,
  onReset,
  onEdit,
  onPage,
  page,
  size,
}: {
  playlist: Playlist;
  matches: number[];
  selected: number | null;
  sorted: boolean;
  onReset: () => void;
  onEdit: (edit: LibraryEdit) => Promise<boolean>;
  page: number;
  size: number;
  onPage: (page: number) => void;
}) {
  const [undo, setUndo] = useState<{ before: number[]; after: number[] }>();
  const [pending, setPending] = useState(false);
  const at = selected === null ? -1 : matches.indexOf(selected);
  const saved = playlist.tracks;
  const filtered = matches.length !== saved.length;
  const save = async (tracks: number[] | null, restoring = false, destination?: number) => {
    if (!tracks || pending) return;
    setPending(true);
    try {
      if (
        await onEdit({ kind: 'reorderPlaylist', playlist: playlist.id, expected: saved, tracks })
      ) {
        setUndo(restoring ? undefined : { before: saved, after: tracks });
        if (sorted) onReset();
        if (destination !== undefined) onPage(Math.floor(destination / size));
      }
    } finally {
      setPending(false);
    }
  };
  const move = (to: number, label: string, icon: React.ReactNode) => (
    <button
      title={label}
      aria-label={label}
      disabled={pending || at === to || to < 0 || to >= matches.length}
      onClick={() => void save(playlistOrder(saved, matches, at, to), false, to)}
    >
      {icon}
    </button>
  );
  const byColumn = sorted ? playlistOrder(saved, matches) : null;
  const last = Math.ceil(matches.length / size) - 1;
  return (
    <div
      className="playlist-order"
      role="group"
      aria-label={tr('Orden de playlist', 'Playlist order')}
    >
      {last > 0 && (
        <>
          <button disabled={page === 0} onClick={() => onPage(page - 1)}>
            {tr('Anterior', 'Previous')}
          </button>
          <span>
            {page + 1} / {last + 1}
          </span>
          <button disabled={page === last} onClick={() => onPage(page + 1)}>
            {tr('Siguiente', 'Next')}
          </button>
        </>
      )}
      {sorted ? (
        <>
          <button disabled={pending || !byColumn} onClick={() => void save(byColumn)}>
            {tr('Guardar orden', 'Save order')}
          </button>
          <button disabled={pending} onClick={onReset}>
            {tr('Volver al orden guardado', 'Show saved order')}
          </button>
        </>
      ) : at >= 0 && Math.floor(at / size) === page && matches.length > 1 ? (
        <>
          <span aria-live="polite">
            {tr('Posición', 'Position')} {at + 1} / {matches.length}
          </span>
          {move(0, tr('Mover al inicio', 'Move to start'), <ArrowUpToLine size={14} />)}
          {move(at - 1, tr('Subir pista', 'Move track up'), <ArrowUp size={14} />)}
          {move(at + 1, tr('Bajar pista', 'Move track down'), <ArrowDown size={14} />)}
          {move(
            matches.length - 1,
            tr('Mover al final', 'Move to end'),
            <ArrowDownToLine size={14} />,
          )}
        </>
      ) : (
        matches.length > 1 && (
          <span>{tr('Selecciona una pista para moverla', 'Select a track to move it')}</span>
        )
      )}
      {undo && sameOrder(saved, undo.after) && (
        <button disabled={pending} onClick={() => void save(undo.before, true)}>
          <Undo2 size={14} />
          {tr('Deshacer orden', 'Undo order')}
        </button>
      )}
      {filtered && matches.length > 1 && (
        <span>{tr('Solo se reordenan las coincidencias', 'Only matching tracks move')}</span>
      )}
    </div>
  );
}
