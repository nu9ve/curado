import { useState } from 'react';
import type { CSSProperties } from 'react';
import { useGrid } from '../lib/bridge';
import { GRID_COLORS, gridLabel, legend, padAction, padColor, padsFor } from '../lib/grid';
import { tr, useLanguage } from '../lib/language';
import type { GridPad } from '../lib/types';

const FRAME = Array.from({ length: 10 }, (_, i) => i);

/** The grid's shown page as the device draws it, with what each color means. */
export function MidiGuide({
  playlists = [],
  mapTracks = [],
}: {
  /** Names of the playlists, in the order the library page's pads take them. */
  playlists?: string[];
  /** What each pad of the library page's map holds, from its first. */
  mapTracks?: string[];
}) {
  useLanguage();
  const grid = useGrid();
  // A layer shows while it is held on the device, while the pointer rests on its key in the map,
  // or pinned by clicking that key.
  const [pinned, setPinned] = useState({ shift: false, del: false, click: false });
  const [hovered, setHovered] = useState<'shift' | 'del' | 'click' | null>(null);
  const device = {
    shift: !!grid?.shiftHeld,
    del: !!grid?.deleteHeld,
    click: !!grid?.clickHeld,
  };
  const mods = {
    shift: pinned.shift || device.shift || hovered === 'shift',
    del: pinned.del || device.del || hovered === 'del',
    click: pinned.click || device.click || hovered === 'click',
  };
  const { shift, del, click } = mods;
  const anyMod = shift || del || click;
  const held = new Set(grid?.heldPads ?? []);
  const [pointed, setPointed] = useState('');
  if (!grid?.enabled || !grid.name) {
    return (
      <div className="midi-guide">
        <p className="midi-guide-empty">
          {grid && !grid.enabled
            ? tr(
                'La rejilla está apagada en Ajustes → MIDI → Grid.',
                'The grid is off in Settings → MIDI → Grid.',
              )
            : tr('No hay una rejilla MIDI configurada.', 'No MIDI grid is set up.')}
        </p>
      </div>
    );
  }
  const pads = grid.pads ?? [];
  const at = new Map(pads.map((p) => [`${p.row}-${p.col}`, p]));
  const current = grid.pages.find((p) => p.id === grid.page);
  const pageOf = new Map((grid.pageControls ?? []).map((c, i) => [c, grid.pages[i]]));
  const describe = (pad: GridPad) => {
    const action = padAction(pad, mods);
    const label = gridLabel(action, anyMod ? null : pad.position);
    const name =
      action.kind === 'playlistPick'
        ? playlists[action.value]
        : action.kind === 'listPick'
          ? mapTracks[action.value]
          : undefined;
    return name ? `${label} · ${name}` : label;
  };
  const cell = (row: number, col: number) => {
    const corner = (row === 0 || row === 9) && (col === 0 || col === 9);
    if (corner) return <i key={col} className="midi-cell is-corner" />;
    const control =
      row === 0
        ? `top-${col}`
        : row === 9
          ? `bottom-${col}`
          : col === 0
            ? `left-${row}`
            : col === 9
              ? `right-${row}`
              : `pad-${row}-${col}`;
    const pad = at.get(`${row}-${col}`);
    const page = pageOf.get(control);
    const modifier =
      control === grid.shift
        ? 'shift'
        : control === grid.delete
          ? 'delete'
          : control === grid.click
            ? 'click'
            : null;
    let color: string | undefined;
    let label = '';
    let bright = held.has(control);
    if (pad) {
      color = GRID_COLORS[padColor(pad, mods)];
      label = describe(pad);
    } else if (page) {
      color = GRID_COLORS[page.color ?? 'white'];
      bright = page.id === grid.page;
      label = `${tr('Página', 'Page')} ${page.title}`;
    } else if (modifier) {
      color = GRID_COLORS[modifier === 'shift' ? 'white' : modifier === 'click' ? 'blue' : 'red'];
      bright = modifier === 'shift' ? shift : modifier === 'click' ? click : del;
      label = `${modifier === 'shift' ? 'Shift' : modifier === 'click' ? 'Click' : 'Delete'} · ${tr(
        'pasa el ratón para ver su capa, clic para fijarla',
        'hover to see its layer, click to pin it',
      )}`;
    }
    const round = row === 0 || row === 9 || col === 0 || col === 9;
    return (
      <button
        key={col}
        type="button"
        className={`midi-cell ${round ? 'is-edge' : ''} ${color ? '' : 'is-free'} ${bright ? 'is-bright' : ''}`}
        style={color ? ({ '--pad': color } as CSSProperties) : undefined}
        title={label || undefined}
        aria-label={label || control}
        onPointerEnter={() => {
          setPointed(label);
          if (modifier) setHovered(modifier === 'delete' ? 'del' : modifier);
        }}
        onPointerLeave={() => setHovered(null)}
        onFocus={() => setPointed(label)}
        onClick={() => {
          if (!modifier) return;
          const key = modifier === 'delete' ? 'del' : modifier;
          setPinned({ ...pinned, [key]: !pinned[key] });
        }}
      />
    );
  };
  return (
    <div className="midi-guide" onPointerLeave={() => setPointed('')}>
      <div className="midi-guide-head">
        <span className="midi-guide-device">
          {grid.name}
          <small>
            {grid.port
              ? grid.mixer
                ? tr('con mezcladora', 'with a mixer')
                : tr('sola', 'alone')
              : tr('desconectada', 'not connected')}
            {grid.owner === 'agent' && tr(' · por el agente nu9ve', ' · through the nu9ve agent')}
          </small>
          {anyMod && (
            <small className="midi-guide-layer">
              {[shift && 'Shift', click && 'Click', del && 'Delete'].filter(Boolean).join(' + ')}
              {device.shift || device.click || device.del
                ? tr(' · en el aparato', ' · on the device')
                : pinned.shift || pinned.click || pinned.del
                  ? tr(' · fijado', ' · pinned')
                  : ''}
            </small>
          )}
        </span>
        <span className="midi-pages">
          {grid.pages.map((p) => (
            <span
              key={p.id}
              className={`midi-page ${p.id === grid.page ? 'is-current' : ''}`}
              style={{ '--pad': GRID_COLORS[p.color ?? 'white'] } as CSSProperties}
            >
              {p.title}
            </span>
          ))}
        </span>
      </div>
      <div
        className="midi-launchpad"
        aria-label={`${grid.name} · ${current?.title ?? ''}`}
        style={{ '--page': GRID_COLORS[current?.color ?? 'white'] } as CSSProperties}
      >
        {FRAME.map((row) => (
          <div className="midi-row" key={row}>
            {FRAME.map((col) => cell(row, col))}
          </div>
        ))}
      </div>
      <div className="midi-guide-description" aria-live="polite">
        {pointed ||
          tr(
            'Señala un pad para ver su función. Shift, Click o Delete en el aparato muestran su capa aquí mientras los mantienes; en el mapa, pasa el ratón para verla o haz clic para fijarla.',
            'Point at a pad to see its action. Shift, Click or Delete on the device show their layer here while held; on the map, hover to see it or click to pin it.',
          )}
      </div>
      <ul className="midi-legend">
        {legend(pads, mods).map(({ color, names }) => (
          <li key={color} style={{ '--pad': GRID_COLORS[color] } as CSSProperties}>
            <i />
            <span>{names.join(' · ')}</span>
          </li>
        ))}
      </ul>
      <p className="midi-guide-note">
        {tr(
          'El color dice la función y es el mismo en todas las páginas; el brillo, si está activo; la mitad izquierda es el deck A y la derecha el B. Los puntos de color en la consola marcan qué controles mueve la página actual.',
          'Color says the function, the same on every page; brightness whether it is on; the left half is deck A and the right deck B. Colored dots on the console mark the controls the current page drives.',
        )}
      </p>
    </div>
  );
}

/** A dot on a screen control the grid's current page drives, in the pad's color. */
export function GridDot({ action }: { action?: string }) {
  const grid = useGrid();
  const pads = padsFor(grid, action);
  if (!pads.length) return null;
  const colors = [...new Set(pads.map((p) => p.color))];
  const page = grid?.pages.find((p) => p.id === grid.page)?.title ?? '';
  const where = pads
    .slice(0, 3)
    .map((p) => p.control)
    .join(', ');
  return (
    <i
      className="grid-dot"
      style={{ '--pad': GRID_COLORS[colors[0]] } as CSSProperties}
      title={`${grid?.name ?? 'MIDI'} · ${page} · ${where}${pads.length > 3 ? '…' : ''}`}
      aria-hidden="true"
    />
  );
}
