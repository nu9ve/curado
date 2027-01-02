import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import {
  ArrowLeft,
  ArrowRight,
  Maximize2,
  Minimize2,
  Palette,
  Pause,
  Play,
  RefreshCw,
  RotateCcw,
  Eye,
  EyeOff,
} from 'lucide-react';
import { call, control, native, useSnapshot } from '../lib/bridge';
import { tr } from '../lib/language';
import { useTheme } from '../lib/theme-store';
import { drawVisual } from '../lib/visual-canvas';
import {
  fitViewport,
  viewerLocation,
  visualPosition,
  latestOnly,
  palettes,
  placement,
  readVisual,
  scenes,
  visualShortcut,
} from '../lib/visualizer';
import type { Box, VisualSettings } from '../lib/visualizer';
import type { KeyBinding } from '../lib/types';

const storage = 'curado.visual.v1';
const modal = '.modal-backdrop, [role="dialog"]';
const label = (name: readonly [string, string]) => tr(name[0], name[1]);
function initial() {
  try {
    return readVisual(JSON.parse(localStorage.getItem(storage) ?? 'null'));
  } catch {
    return readVisual(null);
  }
}

export function useViewer(
  keys: KeyBinding[],
  available: boolean,
  mini: boolean,
  restore: () => void,
) {
  const [settings, set] = useState(initial);
  const [expanded, expand] = useState(false);
  const [enabled, enable] = useState(true);
  // Pointer motion must not rerender the library or the mixer.
  const camera = useRef([0, 0]);
  const changingSize = useRef(false);
  useLayoutEffect(() => {
    changingSize.current = false;
  }, [mini]);
  function move(next: number[]) {
    camera.current = next;
  }
  function step(direction: number) {
    set((v) => ({ ...v, scene: (v.scene + direction + scenes.length) % scenes.length }));
  }
  function palette() {
    set((v) => ({ ...v, palette: (v.palette + 1) % palettes.length }));
  }
  function toggle() {
    if (mini) restore();
    expand(mini || !expanded);
    if (mini || !expanded) enable(true);
  }
  useEffect(() => {
    try {
      localStorage.setItem(storage, JSON.stringify(settings));
    } catch {
      /* Session only. */
    }
  }, [settings]);
  useEffect(() => {
    if (!available || !enabled || !settings.cycle) return;
    const id = setInterval(() => {
      if (!document.hidden && !document.querySelector(modal)) step(1);
    }, 30000);
    return () => clearInterval(id);
  }, [available, enabled, settings.cycle, settings.scene]);
  useEffect(() => {
    if (!available) return;
    const key = (e: KeyboardEvent) => {
      if (
        e.defaultPrevented ||
        e.isComposing ||
        document.querySelector(modal) ||
        (e.target as HTMLElement)?.closest?.('input,select,textarea,[contenteditable="true"]')
      )
        return;
      const action = visualShortcut(e);
      if (
        !action ||
        keys.some(
          (k) =>
            k.code === e.code &&
            k.shift === e.shiftKey &&
            !!k.ctrl === e.ctrlKey &&
            !!k.alt === e.altKey,
        )
      )
        return;
      e.preventDefault();
      e.stopPropagation();
      if (action === 'expand') toggle();
      else if (action === 'palette') palette();
      else step(action === 'next' ? 1 : -1);
    };
    window.addEventListener('keydown', key, true);
    return () => window.removeEventListener('keydown', key, true);
  });
  return {
    settings,
    set,
    step,
    palette,
    expanded: available && !mini && expanded,
    toggle,
    expand,
    available,
    enabled,
    enable,
    camera,
    changingSize,
    move,
  };
}
type Viewer = ReturnType<typeof useViewer>;

type NativeView = Omit<VisualSettings, 'cycle'> & {
  rect: number[];
  clip: number[];
  visible: number;
  anchor: number;
  camera: number[];
};
const hidden = {
  ...readVisual(null),
  rect: [0, 0, 0, 0],
  clip: [0, 0],
  camera: [0, 0],
  visible: 0,
  anchor: 0,
};

// Always first in the shell. Only the anchors move between layouts. On macOS
// the single click-through MTKView tracks the same rectangle as this canvas.
export function VisualSurface({ viewer }: { viewer: Viewer }) {
  const ref = useRef<HTMLCanvasElement>(null);
  const theme = useTheme();
  const model = useRef({ viewer, theme });
  const dirty = useRef(true);
  useLayoutEffect(() => {
    model.current = { viewer, theme };
    dirty.current = true;
  });
  useLayoutEffect(() => {
    const canvas = ref.current!;
    let mac = native && document.documentElement.dataset.platform === 'macos';
    const reduced = matchMedia('(prefers-reduced-motion: reduce)');
    let id = 0,
      last = 0,
      time = 0,
      lastDraw = 0,
      retry = 0,
      ready = false,
      checked = 0,
      sleeping = false,
      previous = '',
      disposed = false;
    let anchor: HTMLElement | null = null,
      from: Box | undefined,
      current: Box | undefined,
      start = 0;
    let camera: number[] | undefined;
    const invalidate = () => {
      dirty.current = true;
    };
    const resize = new ResizeObserver(invalidate);
    const send = latestOnly<NativeView>(async (view) => {
      if (!mac) return;
      const status = await call<number>('set_visual_view', { view }).catch(() => -1);
      if (disposed) return;
      if (status < 0) mac = false;
      ready = status === 1 && !!view.visible;
      invalidate();
      if (status === 0 && view.visible) retry = performance.now() + 200;
    });
    function present(view: NativeView, now: number) {
      if (!mac) return;
      const key = JSON.stringify([view, innerWidth, innerHeight, devicePixelRatio]);
      if (previous !== key || (retry && now >= retry)) {
        previous = key;
        retry = 0;
        void send(view);
      }
    }
    function hide() {
      sleeping = true;
      canvas.hidden = true;
      present(hidden, performance.now());
    }
    function frame(now: number) {
      id = requestAnimationFrame(frame);
      const { viewer: v, theme } = model.current;
      // A native resize can precede the React commit. Keep drawing the
      // previous surface until the new slot exists, ignoring stale bounds.
      if (v.changingSize.current) return;
      // Metal schedules its own frames. Avoid repeated layout reads while
      // stationary, with a low-rate check for unrelated content shifts.
      if (
        (ready || sleeping) &&
        !dirty.current &&
        camera === v.camera.current &&
        now - checked < 250
      )
        return;
      sleeping = false;
      camera = v.camera.current;
      checked = now;
      dirty.current = false;
      const dt = Math.min(0.08, (now - last) / 1000);
      last = now;
      if (!v.available || document.hidden || document.querySelector(modal)) {
        hide();
        return;
      }
      let slot = document.querySelector<HTMLElement>('[data-visual]');
      const dock = document.querySelector<HTMLElement>('.visual-dock');
      const sheet = document.querySelector('.sheet');
      const bounds = sheet?.getBoundingClientRect();
      const player = slot?.dataset.visual === 'player';
      if (dock) {
        const offscreen =
          player && bounds && slot && slot.getBoundingClientRect().bottom <= bounds.top + 1;
        const conceal = !!slot && !offscreen;
        if (dock.hidden !== conceal) dock.hidden = conceal;
        if (!dock.hidden) slot = dock;
      }
      if (!slot || !v.enabled) {
        hide();
        return;
      }
      const dest = slot.getBoundingClientRect();
      if (anchor !== slot) {
        resize.disconnect();
        resize.observe(slot);
        if (sheet) resize.observe(sheet);
        from = current ? fitViewport(current, innerWidth, innerHeight) : undefined;
        start = now;
        anchor = slot;
      }
      current = visualPosition(from, dest, now - start, ready, reduced.matches);
      const tween = current !== dest;

      const clip = !tween && slot.dataset.visual === 'player' && bounds;
      const { x, y, width, height } = current;
      // Native content stacks above the webview. Clip its lower edge at
      // transient feedback, preserving both the message and the live scene.
      let bottom = clip ? bounds.bottom : innerHeight;
      for (const el of document.querySelectorAll(
        '.toast,.busy-indicator,.hud-entry,.mixer-keys-guide',
      )) {
        const b = el.getBoundingClientRect();
        if (b.left < x + width && b.right > x && b.top < y + height && b.bottom > y)
          bottom = Math.min(bottom, b.top);
      }
      const place = placement(current, innerWidth, innerHeight, clip ? bounds.top : 0, bottom);
      if (!place) {
        hide();
        return;
      }
      const { scene, palette, sensitivity, glow, speed } = v.settings;
      present(
        {
          ...place,
          scene,
          palette,
          sensitivity,
          glow,
          speed: reduced.matches ? 0 : speed,
          camera: v.camera.current,
          visible: 1,
          anchor: viewerLocation(slot.dataset.visual, reduced.matches),
        },
        now,
      );

      if (!reduced.matches) time += dt * speed;
      canvas.hidden = ready;
      if (canvas.hidden || (now - lastDraw < 32 && !tween)) return;
      Object.assign(canvas.style, {
        left: x + 'px',
        top: y + 'px',
        width: width + 'px',
        height: height + 'px',
        clipPath:
          'inset(' +
          place.clip[0] * innerHeight +
          'px 0 ' +
          place.clip[1] * innerHeight +
          'px 0 round 10px)',
      });
      if (now - lastDraw >= 32 || !lastDraw) {
        drawVisual(canvas, time, v.settings, v.camera.current, theme.style, tween);
        lastDraw = now;
      }
    }
    const visibility = () => {
      invalidate();
      if (document.hidden) hide();
    };
    // Dialogs and feedback can mount independently of App.
    const overlays = new MutationObserver((records) => {
      for (const record of records) {
        for (const node of [...record.addedNodes, ...record.removedNodes]) {
          if (
            node instanceof Element &&
            node.matches(modal + ',.toast,.busy-indicator,.hud-entry,.key-hud,.mixer-keys-guide')
          ) {
            invalidate();
            return;
          }
        }
      }
    });
    overlays.observe(document.body, { childList: true, subtree: true });
    reduced.addEventListener('change', invalidate);
    document.addEventListener('scroll', invalidate, true);
    window.addEventListener('resize', invalidate);
    document.addEventListener('visibilitychange', visibility);
    id = requestAnimationFrame(frame);
    return () => {
      disposed = true;
      resize.disconnect();
      reduced.removeEventListener('change', invalidate);
      overlays.disconnect();
      document.removeEventListener('scroll', invalidate, true);
      window.removeEventListener('resize', invalidate);
      cancelAnimationFrame(id);
      document.removeEventListener('visibilitychange', visibility);
      hide();
    };
  }, []);
  return <canvas ref={ref} className="visual-surface" aria-hidden="true" hidden />;
}

export function VisualThumb({ viewer: v, mini = false }: { viewer: Viewer; mini?: boolean }) {
  const title = tr('Ampliar visual', 'Expand visual') + ' · Ctrl ⇧ V';
  return (
    <button
      className={mini ? 'visual-mini' : 'visual-dock'}
      data-visual={mini ? 'mini' : undefined}
      aria-label={title}
      title={title}
      onClick={v.toggle}
    >
      <Maximize2 size={15} />
    </button>
  );
}

function VisualTransport({ mix, onError }: { mix: boolean; onError: (e: unknown) => void }) {
  const { audio } = useSnapshot();
  return (
    <>
      {(mix ? [0, 1] : [0]).map((slot) => {
        const item = audio?.slots[slot];
        const deck = mix ? (slot === 0 ? 'A' : 'B') : '';
        const title =
          (item?.playing ? tr('Pausa', 'Pause') : tr('Reproducir', 'Play')) + ' ' + deck;
        return (
          <button
            key={slot}
            title={title}
            aria-label={title}
            disabled={!item?.id}
            onClick={() => control(slot, 'toggle').catch(onError)}
          >
            {deck}
            {item?.playing ? (
              <Pause size={15} fill="currentColor" />
            ) : (
              <Play size={15} fill="currentColor" />
            )}
          </button>
        );
      })}
    </>
  );
}

export function VisualPanel({
  viewer: v,
  mix,
  onError,
}: {
  viewer: Viewer;
  mix: boolean;
  onError: (e: unknown) => void;
}) {
  const drag = useRef<number[] | null>(null);
  const { settings: s, expanded } = v;
  const title = (expanded ? tr('Volver', 'Return') : tr('Ampliar', 'Expand')) + ' · Ctrl ⇧ V';
  const screen = tr(
    'Arrastra la cámara · Doble clic para cambiar de tamaño',
    'Drag camera · Double-click to resize',
  );
  const sliders = [
    ['speed', tr('Velocidad', 'Speed'), 2],
    ['sensitivity', tr('Reacción', 'Response'), 3],
    ['glow', tr('Brillo', 'Glow'), 2],
  ] as const;
  return (
    <section
      className={'visual-panel' + (expanded ? ' visual-expanded' : '')}
      aria-label={tr('Visuales', 'Visuals')}
    >
      <div
        className="visual-stage"
        data-visual={expanded ? 'expanded' : 'player'}
        title={screen}
        onDoubleClick={v.toggle}
        onPointerDown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId);
          drag.current = [e.clientX, e.clientY, ...v.camera.current];
        }}
        onPointerMove={(e) => {
          if (!drag.current) return;
          const [x, y, a, b] = drag.current;
          const clamp = (n: number) => Math.max(-2, Math.min(2, n));
          v.move([clamp(a + (e.clientX - x) / 170), clamp(b + (e.clientY - y) / 170)]);
        }}
        onLostPointerCapture={() => {
          drag.current = null;
        }}
      >
        {!v.enabled && <EyeOff size={22} />}
      </div>
      <div className="visual-tools">
        <VisualTransport mix={mix} onError={onError} />
        <button title={tr('Anterior', 'Previous') + ' · Ctrl ⇧ ←'} onClick={() => v.step(-1)}>
          <ArrowLeft size={14} />
        </button>
        <select
          aria-label={tr('Escena', 'Scene')}
          value={s.scene}
          onChange={(e) => v.set({ ...s, scene: Number(e.target.value) })}
        >
          {scenes.map((scene, i) => (
            <option key={i} value={i}>
              {label(scene)}
            </option>
          ))}
        </select>
        <button title={tr('Siguiente', 'Next') + ' · Ctrl ⇧ →'} onClick={() => v.step(1)}>
          <ArrowRight size={14} />
        </button>
        <button title={label(palettes[s.palette]) + ' · Ctrl ⇧ C'} onClick={v.palette}>
          <Palette size={15} />
          {expanded && label(palettes[s.palette])}
        </button>
        <button
          title={tr('Cambiar cada 30 s', 'Change every 30 s')}
          aria-pressed={s.cycle}
          onClick={() => v.set({ ...s, cycle: !s.cycle })}
        >
          <RefreshCw size={14} />
        </button>
        <button
          title={
            v.enabled
              ? tr('Apagar visual', 'Turn visual off')
              : tr('Encender visual', 'Turn visual on')
          }
          onClick={() => v.enable(!v.enabled)}
        >
          {v.enabled ? <Eye size={15} /> : <EyeOff size={15} />}
        </button>
        <button title={title} aria-label={title} onClick={v.toggle}>
          {expanded ? <Minimize2 size={15} /> : <Maximize2 size={15} />}
        </button>
      </div>
      {expanded && (
        <div className="visual-tuning">
          {sliders.map(([key, name, max]) => (
            <label key={key}>
              {name}
              <input
                type="range"
                step=".05"
                min="0"
                max={max}
                value={s[key]}
                onChange={(e) => v.set({ ...s, [key]: Number(e.target.value) })}
              />
            </label>
          ))}
          <button onClick={() => v.move([0, 0])} title={tr('Centrar cámara', 'Center camera')}>
            <RotateCcw size={14} />
          </button>
        </div>
      )}
    </section>
  );
}
