import { tr, useLanguage } from './lib/language';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { CSSProperties, ReactNode } from 'react';
import {
  Search,
  Library as LibraryIcon,
  Star,
  ListMusic,
  Plus,
  Settings2,
  Headphones,
  SlidersHorizontal,
  X,
  LoaderCircle,
  Sparkles,
  PictureInPicture2,
  Radio,
  Folder,
  HardDrive,
  Usb,
  PanelLeftClose,
  PanelLeftOpen,
  PanelRightClose,
  PanelRightOpen,
} from 'lucide-react';
import { connectTheme } from './lib/theme-store';
import {
  call,
  connect,
  control,
  getSnapshot,
  native,
  useDevices,
  useSnapshot,
  useMode,
  useMasterSound,
  setSessionMode,
} from './lib/bridge';
import { gridLibrary, libraryMap, nextPlaylist, parseKeyName } from './lib/grid-library';
import type { MapTrack, MasterSound } from './lib/grid-library';
import type {
  DeviceExport,
  DeviceInfo,
  ImportReport,
  LibraryHealth,
  RelinkReport,
  StemsProgress,
  RekordboxExportReport,
  KeyBinding,
  Library as LibraryData,
  LibraryEdit,
  Track,
} from './lib/types';
import { EMPTY_SLOT } from './lib/types';
import {
  DEFAULT_KEYS,
  LIBRARY_KINDS,
  TEXT_ENTRY,
  allowedInMode,
  keyIsForTheMix,
  matchKey,
  resolveAction,
  withAutoLoopKeys,
} from './lib/keyboard';
import { feedback, midiFeedback } from './lib/feedback';
import { playPadKey, releasePadKeys } from './lib/pad-keys';
import { refreshWaveform } from './lib/waveform';
import { invalidateCueInfo } from './lib/cues';
import {
  deviceViewId,
  exportSummary,
  parseDeviceView,
  playlistTree,
  tracksInSection,
} from './lib/devices';
import type { PlaylistRow } from './lib/devices';
import { setMiniWindow } from './lib/window';
import { MIX_LAYOUTS, readMixLayout, saveMixLayout, suggestedMixLayout } from './lib/mix-layout';
import type { MixLayout } from './lib/mix-layout';
import { Deck } from './components/Deck';
import { MixMonitor } from './components/MixMonitor';
import { DdjSbConsole } from './components/DdjSbConsole';
import { DeckKeyNotation } from './components/DeckReadout';
import { Mixer, SampleBank } from './components/Mixer';
import { DeckTools, HardwareConsole, KeyboardGuide } from './components/HardwareConsole';
import type { ScreenKey } from './components/HardwareConsole';
import { Library } from './components/Library';
import { LiveStems } from './components/LiveStems';
import { DeviceBrowser } from './components/DeviceBrowser';
import { VisualPanel, VisualSurface, VisualThumb, useViewer } from './components/Visual';
import type { Selection as NuunSelection, Addition } from './lib/nuun';
import { AgentOfferSheet } from './components/AgentOffer';
import { UpdatesNotice } from './components/Updates';
import { Settings } from './components/Settings';
import { connectAgentOffer } from './lib/agent-offer';
import { connectUpdates } from './lib/updates';
import { ZoomWave } from './components/Waveform';
import { KeyHud } from './components/KeyboardMap';
import { MidiGuide } from './components/MidiGuide';
import { canNavigate } from './lib/queue';
import { BottomBar, MiniPlayer, NowPlaying } from './components/Player';
import { Logo, Wordmark } from './components/Logo';
import { WebExplorer } from './components/WebExplorer';
import { ActionChip, ActionPanel } from './components/ActionProgress';
import { connectSystemProgress } from './lib/action-system';
import { connectNotificationClicks, tellNotificationLanguage } from './lib/notifications';
import { runAction, useActionRuns } from './lib/action-runs';
import { listen } from '@tauri-apps/api/event';
import { setHapticsEnabled } from './lib/haptics';
import { matchesPiece } from './lib/pieces';
import type { PieceFilter } from './lib/pieces';
import { isArrow, mixerMove, mixerTarget, showMixerKeys } from './lib/mixer-keys';
import type { MixerTarget } from './lib/mixer-keys';
import { deviceValue, libraryValue, nextSort, sortTracks } from './lib/sorting';
import type { SortColumn } from './lib/sorting';
import { TrackInfo } from './components/TrackInfo';
import { BeatFxPanel, ColorFxPanel, FxSlotsPanel } from './components/Performance';
import {
  clampSplit,
  DEFAULT_WORKSPACE,
  readSavedView,
  saveView,
  useWorkspace,
} from './lib/workspace';
import type { SidePanel, Workspace } from './lib/workspace';

export default function App() {
  const language = useLanguage();
  useEffect(() => tellNotificationLanguage(language), [language]);
  const [workspace, updateWorkspace] = useWorkspace();
  useEffect(() => setHapticsEnabled(workspace.haptics), [workspace.haptics]);
  const [library, setLibrary] = useState<LibraryData>({
    tracks: [],
    playlists: [],
    collections: [],
    banks: [],
  });
  // The last list opened comes back; one on a device waits for that device to appear.
  const [view, setView] = useState(() => {
    const saved = readSavedView();
    return saved && !parseDeviceView(saved.view) ? saved.view : 'all';
  });
  const pendingView = useRef(readSavedView());
  const mode = useMode();
  const [keys, setKeys] = useState(DEFAULT_KEYS);
  const [selected, setSelected] = useState<number | null>(() =>
    parseDeviceView(readSavedView()?.view ?? '') ? null : (readSavedView()?.selected ?? null),
  );
  const [settings, setSettings] = useState(false);
  const [mini, setMini] = useState(false);
  const [helpExpanded, setHelpExpanded] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const actionRuns = useActionRuns();
  // The Dock or taskbar mirrors long actions, and asks for attention once when one ends unseen.
  useEffect(() => connectSystemProgress(), []);
  // A click on a system notification opens the action it names (nu9ve-notifications-v1).
  useEffect(() => connectNotificationClicks(), []);
  // The suite's agent, offered once at first use (nu9ve-agent-v1 §3.2).
  useEffect(() => connectAgentOffer(), []);
  useEffect(() => connectUpdates(), []);
  const [loading, setLoading] = useState<number[]>([]);
  const [notice, setNotice] = useState<{ text: string; error: boolean } | null>(null);
  const [newPlaylist, setNewPlaylist] = useState(false);
  const [playlistName, setPlaylistName] = useState('');
  const [editingPlaylist, setEditingPlaylist] = useState<number | null>(null);
  const noticeTimer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const notify = useCallback((text: string, error = false) => {
    setNotice({ text, error });
    clearTimeout(noticeTimer.current);
    noticeTimer.current = setTimeout(() => setNotice(null), error ? 14000 : 7000);
  }, []);
  const onError = useCallback(
    (e: unknown) => notify(e instanceof Error ? e.message : String(e), true),
    [notify],
  );
  useEffect(() => {
    void connectTheme().catch(onError);
    let disposed = false;
    let off: undefined | (() => void);
    connect()
      .then((fn) => {
        if (disposed) fn();
        else off = fn;
      })
      .catch(onError);
    if (native) {
      // The engine starts with it off, and this is a preference rather than mix state.
      if (workspace.autoGain)
        call('audio_action', { action: { slot: 0, kind: 'autoGain', value: 1 } }).catch(onError);
      call<LibraryData>('get_library')
        .then((data) => {
          if (!disposed) setLibrary(data);
        })
        .catch(onError);
      call<KeyBinding[] | null>('get_keyboard')
        .then((data) => {
          // Saved under the old layout, without the bar's new meaning: it stays stored until a
          // new choice is saved, but the scheme it was made for is gone.
          if (data && !disposed && data.some((key) => key.action.kind === 'toggleBoth'))
            setKeys(withAutoLoopKeys(data));
        })
        .catch(onError);
    }
    return () => {
      disposed = true;
      off?.();
      clearTimeout(noticeTimer.current);
    };
    // Applied once at startup; changes go through the console's own control.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [onError]);
  const saveKeys = useCallback(async (bindings: KeyBinding[]) => {
    await call('save_keyboard', { bindings });
    setKeys(bindings);
  }, []);
  const listKeys = useRef({
    move: (_delta: number) => {},
    load: (_slot: number) => {},
    saveLoop: (_slot: number) => {},
    bank: (_delta: number) => {},
    mode: (_mode: 'player' | 'mix') => {},
    /** The library page and Shift on Up/Down: kinds the interface carries out. */
    library: (_kind: string, _slot: number, _value: number) => {},
  });
  /** Keyboard, keycap clicks and the HUD share one dispatch path to the native queue. */
  const trigger = useCallback(
    (binding: KeyBinding) => {
      const allowed = allowedInMode(binding.action, mode);
      feedback(binding, allowed);
      if (!allowed) return;
      const { kind, slot, value } = binding.action;
      if (kind === 'listMove') listKeys.current.move(value);
      else if (kind === 'listLoad') listKeys.current.load(slot);
      else if (kind === 'saveLoop') listKeys.current.saveLoop(slot);
      else if (kind === 'bankMove') listKeys.current.bank(value);
      else if (LIBRARY_KINDS.has(kind)) listKeys.current.library(kind, slot, value);
      else {
        const action = resolveAction(binding.action, getSnapshot().audio, mode);
        call('audio_action', { action }).catch(onError);
      }
    },
    [mode, onError],
  );
  useEffect(() => {
    if (settings || newPlaylist) return;
    let pressed = 0;
    let mixerAim: MixerTarget | null = null;
    /** Option, a control's key, then arrows, which keep working until Option is let go. */
    const handleMixer = (e: KeyboardEvent) => {
      if (mode !== 'mix' || !e.altKey || e.ctrlKey || e.metaKey) return false;
      const aim = mixerTarget(e.code);
      if (aim) {
        mixerAim = aim;
        showMixerKeys(true, aim);
        e.preventDefault();
        return true;
      }
      if (!mixerAim || !isArrow(e.code)) return false;
      e.preventDefault();
      const audio = getSnapshot().audio;
      // Only steps run while held: the rest would just repeat the same jump.
      if (!audio || (e.repeat && !e.shiftKey)) return true;
      const action = mixerMove(mixerAim, e.code, e.shiftKey, audio);
      if (action) {
        call('audio_action', { action }).catch(onError);
        feedback({ code: mixerAim.code, shift: false, alt: true, action });
      }
      return true;
    };
    const handleUp = (e: KeyboardEvent) => {
      releasePadKeys(e.code);
      if (e.key !== 'Alt') return;
      mixerAim = null;
      showMixerKeys(false);
    };
    const handle = (e: KeyboardEvent) => {
      if (!keyIsForTheMix(e.target as HTMLElement, e.code)) return;
      // With a pointer down, Option is the fine drag (nu9ve-interaction-v1 §2), not the mixer's keys.
      if (e.key === 'Alt' && mode === 'mix' && pressed === 0) showMixerKeys(true, mixerAim);
      if (pressed === 0 && handleMixer(e)) return;
      // Match ignoring mode first so blocked keys still explain themselves in the HUD.
      const binding = matchKey(e, keys, 'mix', pressed > 0);
      if (!binding) return;
      e.preventDefault();
      if (mode === 'mix' && playPadKey(binding, onError)) return;
      trigger(binding);
    };
    /** Pressing anything but a field gives the keyboard back, even where a press takes no focus. */
    const press = (e: PointerEvent) => {
      pressed++;
      const active = document.activeElement as HTMLElement | null;
      if (!active || active === document.body) return;
      if (!(e.target as Element).closest?.(`${TEXT_ENTRY},select`)) active.blur();
    };
    const lift = () => {
      pressed = Math.max(0, pressed - 1);
    };
    const forget = () => {
      releasePadKeys();
      pressed = 0;
      mixerAim = null;
      showMixerKeys(false);
    };
    window.addEventListener('keydown', handle);
    window.addEventListener('keyup', handleUp);
    window.addEventListener('pointerdown', press, true);
    window.addEventListener('pointerup', lift, true);
    window.addEventListener('pointercancel', lift, true);
    window.addEventListener('blur', forget);
    return () => {
      releasePadKeys();
      window.removeEventListener('keydown', handle);
      window.removeEventListener('keyup', handleUp);
      window.removeEventListener('pointerdown', press, true);
      window.removeEventListener('pointerup', lift, true);
      window.removeEventListener('pointercancel', lift, true);
      window.removeEventListener('blur', forget);
    };
  }, [keys, settings, newPlaylist, trigger, mode, onError]);
  const loadWith = useCallback(
    async (slot: number, start: () => Promise<number | null>) => {
      setLoading((prev) => [...prev, slot]);
      try {
        const id = await start();
        if (id === null) return;
        invalidateCueInfo(id);
        setLibrary(await call<LibraryData>('get_library'));
        void refreshWaveform(id);
        const destination = slot < 2 ? `deck ${slot ? 'B' : 'A'}` : `sample ${slot - 1}`;
        notify(tr(`Pista lista en ${destination}.`, `Track ready in ${destination}.`));
      } catch (e) {
        onError(e);
      } finally {
        // One entry per load: a slot stays busy while a newer load is still running.
        setLoading((prev) => prev.filter((value, i) => i !== prev.indexOf(slot) || value !== slot));
      }
    },
    [notify, onError],
  );
  const load = useCallback(
    (slot: number, id: number, stemModel?: string) =>
      loadWith(slot, async () =>
        (await call<boolean>('load_track', { slot, id, stemModel })) ? id : null,
      ),
    [loadWith],
  );
  const devices = useDevices();
  const deviceView = parseDeviceView(view);
  const activeDevice = deviceView
    ? (devices.find((device) => device.id === deviceView.device) ?? null)
    : null;
  const [deviceLibraries, setDeviceLibraries] = useState<Record<string, DeviceExport>>({});
  const [deviceError, setDeviceError] = useState<string | null>(null);
  const [deviceSelected, setDeviceSelected] = useState<number | null>(null);
  // A list saved on a device opens once that device is plugged in, unless another was chosen.
  useEffect(() => {
    const saved = pendingView.current;
    const onDevice = saved && parseDeviceView(saved.view);
    if (!saved || !onDevice) {
      pendingView.current = null;
      return;
    }
    if (view !== 'all') {
      pendingView.current = null;
      return;
    }
    if (devices.some((d) => d.id === onDevice.device)) {
      pendingView.current = null;
      setView(saved.view);
      setDeviceSelected(saved.selected);
    }
  }, [devices, view]);
  useEffect(() => {
    if (pendingView.current || view === 'web') return;
    saveView({ view, selected: parseDeviceView(view) ? deviceSelected : selected });
  }, [view, selected, deviceSelected]);
  // Listed on opening each device, so a drive exported again while plugged in is picked up.
  const openDevice = activeDevice?.rekordbox ? activeDevice.id : null;
  useEffect(() => {
    setDeviceError(null);
    if (!openDevice) return;
    let current = true;
    call<DeviceExport>('device_library', { device: openDevice })
      .then((library) => {
        if (current) setDeviceLibraries((known) => ({ ...known, [openDevice]: library }));
      })
      .catch((error) => {
        if (current) setDeviceError(String(error));
      });
    return () => {
      current = false;
    };
  }, [openDevice]);
  useEffect(() => {
    // A drive that was pulled out takes its view with it. What is already loaded keeps playing.
    if (deviceView && !activeDevice) setView('all');
    setDeviceLibraries((known) => {
      const kept = Object.entries(known).filter(([id]) => devices.some((d) => d.id === id));
      return kept.length === Object.keys(known).length ? known : Object.fromEntries(kept);
    });
  }, [devices, deviceView, activeDevice]);
  const openedLibrary = activeDevice ? (deviceLibraries[activeDevice.id] ?? null) : null;
  const deviceRows = useMemo(
    () => (openedLibrary ? playlistTree(openedLibrary.playlists) : []),
    [openedLibrary],
  );
  const localLibrary = useMemo(
    () => ({ ...library, tracks: library.tracks.filter((track) => !track.device) }),
    [library],
  );
  const edit = useCallback(
    async (edit: LibraryEdit) => {
      try {
        const data = await call<LibraryData>('edit_library', { edit });
        setLibrary(data);
        if (edit.kind === 'deletePlaylist') setView('all');
        return true;
      } catch (e) {
        onError(e);
        return false;
      }
    },
    [onError],
  );
  const [health, setHealth] = useState<LibraryHealth>(HEALTHY);
  const refreshHealth = useCallback(async () => {
    if (!native) return;
    try {
      const next = await call<LibraryHealth>('library_health');
      setHealth(next);
      if (next.healed) setLibrary(await call<LibraryData>('get_library'));
    } catch (e) {
      onError(e);
    }
  }, [onError]);
  const driveCount = devices.length;
  useEffect(() => {
    void refreshHealth();
  }, [refreshHealth, driveCount]);
  const relinkSearch = useCallback(async () => {
    try {
      notify(tr('Buscando archivos movidos…', 'Looking for moved files…'));
      const report = await call<RelinkReport>('relink_search');
      setLibrary(await call<LibraryData>('get_library'));
      await refreshHealth();
      notify(
        tr(
          `${report.found} recuperadas · ${report.unsure} por elegir · ${report.notFound} sin encontrar`,
          `${report.found} found · ${report.unsure} to choose · ${report.notFound} not found`,
        ) + (report.partial ? tr(' · búsqueda incompleta', ' · search incomplete') : ''),
        report.notFound + report.unsure > 0,
      );
    } catch (e) {
      onError(e);
    }
  }, [notify, onError, refreshHealth]);
  const relinkTrack = useCallback(
    async (id: number) => {
      try {
        setLibrary(await call<LibraryData>('relink_track', { id }));
        await refreshHealth();
      } catch (e) {
        onError(e);
      }
    },
    [onError, refreshHealth],
  );
  const saveLoop = useCallback(
    async (slot: number) => {
      try {
        setLibrary(await call<LibraryData>('save_loop', { slot }));
        notify(tr('Loop guardado en la biblioteca', 'Loop saved to the library'));
      } catch (e) {
        onError(e);
      }
    },
    [notify, onError],
  );
  // A controller's browse knob and LOAD buttons move the same list the keyboard does.
  useEffect(() => {
    if (!native) return;
    let off: undefined | (() => void);
    let gone = false;
    const stopFeedback = listen<Parameters<typeof midiFeedback>[0]>('input:action', (event) => {
      if (!gone) midiFeedback(event.payload);
    }).catch(onError);
    void listen<{ slot: number; kind: string; value: number }>('midi:local', (event) => {
      const { slot, kind, value } = event.payload;
      if (kind === 'listMove') listKeys.current.move(value);
      else if (kind === 'listLoad') listKeys.current.load(slot);
      else if (kind === 'bankMove') listKeys.current.bank(value);
      else if (kind === 'mode') listKeys.current.mode(value === 1 ? 'mix' : 'player');
      else if (LIBRARY_KINDS.has(kind)) listKeys.current.library(kind, slot, value);
    }).then((stop) => {
      if (gone) stop();
      else off = stop;
    });
    return () => {
      gone = true;
      void stopFeedback.then((stop) => stop?.());
      off?.();
    };
  }, [onError]);
  const [stemJob, setStemJob] = useState<StemsProgress | null>(null);
  useEffect(() => {
    if (!native) return;
    let off: undefined | (() => void);
    let gone = false;
    void listen<StemsProgress>('stems:progress', async (event) => {
      setStemJob(event.payload);
      const { stage, message, title, overLimit } = event.payload;
      if (stage === 'done') {
        setLibrary(await call<LibraryData>('get_library'));
        void refreshHealth();
        notify(
          overLimit
            ? tr(
                `Stems de ${title} listos, sobre el límite: lo demás está marcado para quedarse`,
                `Stems of ${title} ready, over the limit: the rest is marked to stay`,
              )
            : tr(`Stems de ${title} listos`, `Stems of ${title} ready`),
          overLimit,
        );
      } else if (stage === 'error') {
        onError(message ?? tr('Falló la separación', 'Separation failed'));
      }
    }).then((stop) => {
      if (gone) stop();
      else off = stop;
    });
    return () => {
      gone = true;
      off?.();
    };
  }, [notify, onError, refreshHealth]);
  const startStems = useCallback(
    (id: number, model: string) => {
      runAction('separate', (progressId) => call('stems_start', { id, model, progressId })).catch(
        onError,
      );
    },
    [onError],
  );
  const addNuun = useCallback(
    async (value: NuunSelection) => {
      setBusy(tr('Verificando audio de nüün…', 'Verifying nüün audio…'));
      try {
        const result = await call<Addition>('nuun_add', value);
        setLibrary(await call<LibraryData>('get_library'));
        setSelected(result.id);
        void refreshHealth();
        notify(
          result.outcome === 'relinked'
            ? tr('Pista reubicada', 'Track relinked')
            : result.outcome === 'existing'
              ? tr('La pista ya está en tu biblioteca', 'Track already in your library')
              : tr('Pista añadida', 'Track added'),
        );
      } finally {
        setBusy(null);
      }
    },
    [notify, refreshHealth],
  );
  const importMedia = useCallback(
    async (folder: boolean) => {
      setBusy(tr('Importando y analizando música…', 'Importing and analyzing music…'));
      try {
        const report = await runAction('import', (progressId) =>
          call<ImportReport>('import_media', { folder, progressId }),
        );
        // The panel shows how it ended, with its summary and warnings; only the library is left.
        if (report.added || report.relinked) setLibrary(await call<LibraryData>('get_library'));
        void refreshHealth();
      } catch (e) {
        onError(e);
      } finally {
        setBusy(null);
      }
    },
    [notify, onError],
  );
  const importRekordbox = useCallback(async () => {
    setBusy(tr('Leyendo XML de rekordbox…', 'Reading rekordbox XML…'));
    try {
      const result = await call<{
        tracks: number;
        matched: number;
        cues: number;
        grids: number;
        playlists: number;
        skipped: number;
      } | null>('import_rekordbox_xml');
      if (!result) return;
      setLibrary(await call<LibraryData>('get_library'));
      const { tracks, matched, cues, grids, playlists, skipped } = result;
      notify(
        tr(
          `rekordbox · ${matched}/${tracks} pistas encontradas · ${cues} cues · ${grids} rejillas · ${playlists} playlists · ${skipped} datos omitidos`,
          `rekordbox · ${matched}/${tracks} tracks matched · ${cues} cues · ${grids} grids · ${playlists} playlists · ${skipped} items skipped`,
        ),
        matched < tracks || skipped > 0,
      );
    } catch (e) {
      onError(e);
    } finally {
      setBusy(null);
    }
  }, [notify, onError]);
  const exportRekordbox = useCallback(async () => {
    setBusy(tr('Exportando a rekordbox…', 'Exporting to rekordbox…'));
    try {
      const report = await call<RekordboxExportReport>('export_rekordbox_xml');
      if (report.saved) notify(exportSummary(report), report.onDevice > 0);
    } catch (e) {
      onError(e);
    } finally {
      setBusy(null);
    }
  }, [notify, onError]);
  const demo = async () => {
    setBusy(tr('Preparando sesión de prueba…', 'Preparing demo session…'));
    try {
      const data = await call<LibraryData>('create_demo');
      setLibrary(data);
      const demos = data.tracks
        .filter((t) => t.path.includes('/demo/') || t.path.includes('\\demo\\'))
        .sort((a, b) => a.title.localeCompare(b.title));
      for (let i = 0; i < Math.min(6, demos.length); i++)
        await call('load_track', { slot: i, id: demos[i].id });
      notify(
        tr(
          'Sesión de prueba lista. Dale Play; cambia a Mezcla para usar ambos decks y samples.',
          'Demo ready. Press Play; switch to Mix to use both decks and samples.',
        ),
      );
    } catch (e) {
      onError(e);
    } finally {
      setBusy(null);
    }
  };
  const changeMode = async (next: 'player' | 'mix') => {
    viewer.expand(false);
    if (next === mode) return;
    try {
      await setSessionMode(next);
    } catch (e) {
      onError(e);
    }
  };
  const toggleMini = async (on: boolean) => {
    if (on === mini || viewer.changingSize.current) return;
    viewer.changingSize.current = true;
    try {
      await setMiniWindow(on);
      setMini(on);
    } catch (e) {
      viewer.changingSize.current = false;
      onError(e);
    }
  };
  const next = (direction: number) => {
    const { audio, queue } = getSnapshot();
    if (queue.active) {
      if (canNavigate(queue, direction)) {
        void call('edit_queue', {
          revision: queue.revision,
          edit: { kind: direction > 0 ? 'next' : 'previous' },
        }).catch(onError);
      }
      return;
    }
    const current = audio?.slots[0].id;
    const i = library.tracks.findIndex((t) => t.id === current);
    const track = library.tracks[(i + direction + library.tracks.length) % library.tracks.length];
    if (track) load(0, track.id);
  };
  const favorites = library.tracks.filter((t) => t.favorite).length;

  /** The keys above the console's screen drive the side panel, which is where lists live. */
  const screenKey = (key: ScreenKey) => {
    if (key === 'menu') {
      setSettings(true);
      return;
    }
    updateWorkspace({ panelOpen: true, panel: 'library' });
    if (key === 'tag') setView('favorites');
    if (key === 'playlist' && library.playlists[0]) setView(`playlist:${library.playlists[0].id}`);
    if (key === 'search' || key === 'source') {
      const target =
        key === 'search' ? '.mix-panel .search input' : '.mix-panel .source-select select';
      requestAnimationFrame(() => document.querySelector<HTMLElement>(target)?.focus());
    }
  };
  const listOrder = useRef<number[] | null>(null);
  const [fitOnly, setFitOnly] = useState(false);
  const masterKey = useMasterSound();
  const onSort = (column: SortColumn | null) =>
    updateWorkspace({ sort: column && nextSort(workspace.sort, column) });
  /** The selector and the arrows move through what the panel lists, in its order. */
  const browseBy = (delta: number) => {
    const onDevice = !!deviceView && !!openedLibrary;
    if (deviceView && !openedLibrary) return;
    // With the list closed there is nothing on screen to follow, so work out what it would show.
    const closedList = () => {
      if (onDevice) {
        const { tracks, playlists } = openedLibrary;
        const inSection = tracksInSection(tracks, playlists, deviceView.section);
        return sortTracks(inSection, workspace.sort, deviceValue).map((t) => t.id);
      }
      const active = library.playlists.find((p) => `playlist:${p.id}` === view);
      const collection = library.collections.find((c) => `collection:${c.id}` === view);
      const listed = active
        ? active.tracks.flatMap((id) => localLibrary.tracks.filter((t) => t.id === id))
        : view === 'favorites'
          ? localLibrary.tracks.filter((t) => t.favorite)
          : collection
            ? localLibrary.tracks.filter((t) => matchesPiece(t, collection.filter as PieceFilter))
            : localLibrary.tracks;
      return sortTracks(listed, workspace.sort, libraryValue).map((t) => t.id);
    };
    const listed = listOrder.current ?? closedList();
    if (!listed.length) return;
    const at = listed.indexOf((onDevice ? deviceSelected : selected) ?? -1);
    const next = at < 0 ? 0 : Math.max(0, Math.min(listed.length - 1, at + delta));
    (onDevice ? setDeviceSelected : setSelected)(listed[next]);
  };
  /** The local list as the panel orders it, for the grid's map: device lists have no map. */
  /** The open list as the panel orders it, from the library or the open device, for the map. */
  const listedTracks = (): MapTrack[] => {
    if (deviceView) {
      if (!openedLibrary) return [];
      const byId = new Map(openedLibrary.tracks.map((t) => [t.id, t]));
      const ids =
        listOrder.current ??
        sortTracks(
          tracksInSection(openedLibrary.tracks, openedLibrary.playlists, deviceView.section),
          workspace.sort,
          deviceValue,
        ).map((t) => t.id);
      return ids.flatMap((id) => {
        const t = byId.get(id);
        return t ? [{ id, title: t.title, bpm: t.bpm || null, key: parseKeyName(t.key) }] : [];
      });
    }
    const byId = new Map(localLibrary.tracks.map((t) => [t.id, t]));
    const active = library.playlists.find((p) => `playlist:${p.id}` === view);
    const collection = library.collections.find((c) => `collection:${c.id}` === view);
    const ids =
      listOrder.current ??
      sortTracks(
        active
          ? active.tracks.flatMap((id) => (byId.has(id) ? [byId.get(id)!] : []))
          : view === 'favorites'
            ? localLibrary.tracks.filter((t) => t.favorite)
            : collection
              ? localLibrary.tracks.filter((t) => matchesPiece(t, collection.filter as PieceFilter))
              : localLibrary.tracks,
        workspace.sort,
        libraryValue,
      ).map((t) => t.id);
    return ids.flatMap((id) => {
      const t = byId.get(id);
      return t
        ? [{ id, title: t.title, bpm: t.music?.bpm ?? null, key: t.music?.key ?? null }]
        : [];
    });
  };
  /** The open source's playlists, in its order, and the one shown: the library's or the device's. */
  const sourcePlaylists = deviceView
    ? deviceRows.filter(({ node }) => !node.folder).map(({ node }) => node)
    : library.playlists;
  const shownPlaylist = deviceView
    ? deviceView.section.kind === 'playlist'
      ? deviceView.section.id
      : null
    : (library.playlists.find((p) => `playlist:${p.id}` === view)?.id ?? null);
  const playlistIds = sourcePlaylists.map((p) => p.id);
  const chosen = deviceView ? deviceSelected : selected;
  const master: MasterSound = JSON.parse(masterKey);
  const listed = listedTracks();
  const map = libraryMap(listed, chosen, fitOnly, master);
  const mapTitles = map.ids.map((id) => listed.find((t) => t.id === id)?.title ?? '');
  const gridView = gridLibrary(
    playlistIds,
    shownPlaylist,
    map.codes,
    fitOnly,
    workspace.sort?.column ?? null,
  );
  const gridViewKey = JSON.stringify(gridView);
  useEffect(() => {
    if (!native) return;
    call('midi_grid_library', { view: JSON.parse(gridViewKey) }).catch(() => {});
  }, [gridViewKey]);
  const showPlaylist = (id: number | null | undefined) => {
    if (id == null) return;
    setView(
      deviceView ? deviceViewId(deviceView.device, { kind: 'playlist', id }) : `playlist:${id}`,
    );
    notify(sourcePlaylists.find((p) => p.id === id)?.name ?? '');
  };
  const libraryKey = (kind: string, slot: number, value: number) => {
    if (kind === 'playlistMove') showPlaylist(nextPlaylist(playlistIds, shownPlaylist, value));
    else if (kind === 'playlistPick') showPlaylist(playlistIds[value]);
    else if (kind === 'listPick') {
      const id = map.ids[value];
      if (id !== undefined) (deviceView ? setDeviceSelected : setSelected)(id);
    } else if (kind === 'listTop') browseBy(-1e9);
    else if (kind === 'listCompatible') setFitOnly((on) => !on);
    else if (kind === 'listSort') {
      const column = value === 1 ? 'key' : 'bpm';
      updateWorkspace({
        sort: workspace.sort?.column === column ? null : { column, descending: false },
      });
    } else if (kind === 'listLoadSync') {
      if (chosen === null) return;
      const loading = deviceView ? loadDeviceTrack(slot, chosen) : load(slot, chosen);
      void loading?.then(() => control(slot, 'sync', 1).catch(onError));
    }
  };
  const loadDeviceTrack = (slot: number, track: number) => {
    if (!activeDevice) return;
    return loadWith(slot, () =>
      call<number | null>('device_load_track', { slot, device: activeDevice.id, track }),
    );
  };
  const loadChosen = (slot: number) => {
    if (deviceView) {
      if (deviceSelected !== null) loadDeviceTrack(slot, deviceSelected);
    } else if (selected !== null) load(slot, selected);
  };
  /** Each pad of a bank loads as any other track does; pads it leaves empty keep what they have. */
  const recallBank = (index: number) => {
    const pads = library.banks[index] ?? [];
    pads.forEach((id, pad) => {
      if (id !== null && localLibrary.tracks.some((t) => t.id === id)) void load(pad + 2, id);
    });
    updateWorkspace({ bank: index });
  };
  const saveBank = (index: number) => {
    const slots = getSnapshot().audio?.slots ?? [];
    const tracks = Array.from({ length: 8 }, (_, pad) => slots[pad + 2]?.id || null);
    void edit({ kind: 'saveBank', index, tracks });
    updateWorkspace({ bank: index });
    notify(tr(`Banco ${index + 1} guardado`, `Bank ${index + 1} saved`));
  };
  listKeys.current = {
    move: browseBy,
    load: loadChosen,
    saveLoop: (slot) => void saveLoop(slot),
    bank: (delta) => recallBank((workspace.bank + delta + 4) % 4),
    mode: (next) => void changeMode(next),
    library: libraryKey,
  };
  const rail = mode === 'mix' ? workspace.railMix : workspace.railPlayer;
  const inWorkspace = mode === 'mix' && view !== 'web';
  const browser = (
    <>
      {inWorkspace && (
        <SourceSelect
          view={view}
          onView={setView}
          playlists={library.playlists}
          collections={library.collections}
          devices={devices}
          activeDevice={activeDevice?.id}
          rows={deviceRows}
        />
      )}
      {activeDevice && deviceView && (
        <DeviceBrowser
          device={activeDevice}
          section={deviceView.section}
          library={openedLibrary}
          error={deviceError}
          mix={mode === 'mix'}
          loading={loading.length > 0}
          onError={onError}
          selected={deviceSelected}
          sort={workspace.sort}
          onSort={onSort}
          listOrder={listOrder}
          onSelect={setDeviceSelected}
          onLoadTrack={loadDeviceTrack}
          onLoadFile={(slot, entry) =>
            void loadWith(slot, () => call<number | null>('device_load_file', { slot, entry }))
          }
        />
      )}
      {view !== 'web' && !deviceView && (
        <Library
          data={localLibrary}
          view={view}
          selected={selected}
          sort={workspace.sort}
          onSort={onSort}
          listOrder={listOrder}
          health={health}
          stemJob={stemJob}
          onNuun={addNuun}
          onRelinkSearch={() => void relinkSearch()}
          onRelinkTrack={(id) => void relinkTrack(id)}
          onStems={startStems}
          onStemsCancel={() => void call('stems_cancel').catch(onError)}
          onSelect={setSelected}
          onLoad={load}
          onEdit={edit}
          onImport={importMedia}
          onXmlImport={() => void importRekordbox()}
          onExport={() => void exportRekordbox()}
          onQueue={(ids, repeat) =>
            call('play_queue', { ids, repeat })
              .then(() =>
                notify(
                  repeat === 'off'
                    ? tr(
                        'Cola en reproducción. Se detendrá al terminar la selección.',
                        'Queue playing. It will stop at the end of the selection.',
                      )
                    : tr(
                        'Cola en reproducción con repetición activada.',
                        'Queue playing with repeat enabled.',
                      ),
                ),
              )
              .catch(onError)
          }
          busy={busy}
          mode={mode}
        />
      )}
    </>
  );
  const viewer = useViewer(keys, mini || view !== 'web', mini, () => {
    if (view === 'web') setView('all');
    void toggleMini(false);
  });
  if (mini)
    return (
      <div className="app-shell is-mini">
        <VisualSurface viewer={viewer} />
        <MiniPlayer
          visual={<VisualThumb viewer={viewer} mini />}
          tracks={library.tracks}
          onError={onError}
          onExit={() => toggleMini(false)}
          onNext={next}
        />
        <KeyHud />
        {notice && <Toast notice={notice} onClose={() => setNotice(null)} />}
      </div>
    );

  return (
    <div
      className={`app-shell view-${mode} ${helpExpanded ? 'help-expanded' : ''} ${rail ? 'sidebar-rail' : ''} ${inWorkspace ? 'is-workspace' : ''}`}
    >
      <VisualSurface viewer={viewer} />
      <div className="window-drag-region" data-tauri-drag-region aria-hidden="true" />
      <aside className="sidebar">
        <div className="brand" data-tauri-drag-region>
          <Logo size={26} />
          <Wordmark />
        </div>
        <nav className="side-nav" aria-label={tr('Colección', 'Collection')}>
          <span className="eyebrow">{tr('colección', 'collection')}</span>
          <NavItem
            active={view === 'all'}
            onClick={() => setView('all')}
            icon={<LibraryIcon size={16} />}
            label={tr('toda la música', 'all music')}
            count={localLibrary.tracks.length}
          />
          <NavItem
            active={view === 'favorites'}
            onClick={() => setView('favorites')}
            icon={<Star size={16} />}
            label={tr('favoritos', 'favorites')}
            count={favorites}
          />
        </nav>
        {library.collections.length > 0 && (
          <nav className="side-nav" aria-label={tr('Colecciones', 'Collections')}>
            <span className="eyebrow">{tr('colecciones', 'collections')}</span>
            {library.collections.map((collection) => (
              <NavItem
                key={collection.id}
                active={view === `collection:${collection.id}`}
                onClick={() => setView(`collection:${collection.id}`)}
                icon={<Search size={16} />}
                label={collection.name}
                count={
                  localLibrary.tracks.filter((t) =>
                    matchesPiece(t, collection.filter as PieceFilter),
                  ).length
                }
              />
            ))}
          </nav>
        )}
        <nav className="side-nav playlists" aria-label="Playlists">
          <div className="section-line">
            <span className="eyebrow">playlists</span>
            <button
              className="icon-button"
              aria-label={tr('Crear playlist', 'Create playlist')}
              onClick={() => setNewPlaylist(true)}
            >
              <Plus size={14} />
            </button>
          </div>
          {library.playlists.map((p) => (
            <NavItem
              key={p.id}
              active={view === `playlist:${p.id}`}
              onClick={() => setView(`playlist:${p.id}`)}
              onDoubleClick={() => {
                setEditingPlaylist(p.id);
                setPlaylistName(p.name);
                setNewPlaylist(true);
              }}
              title={`${p.name} · ${tr('doble clic para renombrar', 'double-click to rename')}`}
              icon={<ListMusic size={15} />}
              label={p.name}
              count={p.tracks.length}
              chip
            />
          ))}
          {!library.playlists.length && (
            <button className="sidebar-hint" onClick={() => setNewPlaylist(true)}>
              <Plus size={13} /> {tr('un lugar para cada mood', 'a place for every mood')}{' '}
            </button>
          )}
        </nav>
        {devices.length > 0 && (
          <nav
            className="side-nav devices"
            aria-label={tr('Dispositivos', 'Devices')}
            data-help="devices"
          >
            <span className="eyebrow">{tr('dispositivos', 'devices')}</span>
            {devices.map((device) => {
              const open = activeDevice?.id === device.id;
              const first = device.rekordbox ? 'tracks' : 'files';
              return (
                <div className="device-group" key={device.id}>
                  <NavItem
                    active={open}
                    onClick={() => setView(deviceViewId(device.id, { kind: first }))}
                    icon={device.rekordbox ? <Usb size={15} /> : <HardDrive size={15} />}
                    label={device.name}
                  />
                  {open && device.rekordbox && (
                    <NavItem
                      nested
                      active={deviceView?.section.kind === 'tracks'}
                      onClick={() => setView(deviceViewId(device.id, { kind: 'tracks' }))}
                      icon={<LibraryIcon size={13} />}
                      label={tr('todas las pistas', 'all tracks')}
                      count={openedLibrary?.tracks.length}
                    />
                  )}
                  {open &&
                    deviceRows.map(({ node, depth }) =>
                      node.folder ? (
                        <span
                          key={node.id}
                          className="nav-folder"
                          style={{ '--depth': depth } as CSSProperties}
                        >
                          <Folder size={12} />
                          {node.name}
                        </span>
                      ) : (
                        <NavItem
                          key={node.id}
                          nested
                          depth={depth}
                          active={
                            deviceView?.section.kind === 'playlist' &&
                            deviceView.section.id === node.id
                          }
                          onClick={() =>
                            setView(deviceViewId(device.id, { kind: 'playlist', id: node.id }))
                          }
                          icon={<ListMusic size={13} />}
                          label={node.name}
                          count={node.tracks.length}
                          chip
                        />
                      ),
                    )}
                  {open && (
                    <NavItem
                      nested
                      active={deviceView?.section.kind === 'files'}
                      onClick={() => setView(deviceViewId(device.id, { kind: 'files' }))}
                      icon={<Folder size={13} />}
                      label={tr('archivos', 'files')}
                    />
                  )}
                </div>
              );
            })}
          </nav>
        )}
        <div className="sidebar-bottom">
          <button
            className="settings-button"
            onClick={() => setView('web')}
            aria-pressed={view === 'web'}
            aria-label="radio / web"
            title="radio / web"
            data-help="web-explorer"
          >
            <Radio size={15} />
            <span className="nav-label">radio / web</span>
          </button>
          <button className="demo-button" disabled={!!busy} onClick={demo}>
            <Sparkles size={15} />
            <span>
              {tr('sesión de prueba', 'demo session')}{' '}
              <small>{tr('2 tracks + 4 samples locales', '2 tracks + 4 local samples')}</small>
            </span>
          </button>
          <button
            className="settings-button"
            aria-label={tr('Configuración', 'Settings')}
            title={tr('Configuración', 'Settings')}
            onClick={() => setSettings(true)}
          >
            <Settings2 size={15} />
            <span className="nav-label">{tr('configuración', 'settings')}</span>
          </button>
          <span className="build-label">curado 0.1 · local first</span>
        </div>
      </aside>
      <header className="topbar" data-tauri-drag-region>
        <div className="breadcrumb" data-tauri-drag-region>
          <button
            className="icon-button rail-toggle"
            aria-pressed={rail}
            aria-label={tr('Barra lateral compacta', 'Compact sidebar')}
            title={
              rail
                ? tr('Mostrar la barra lateral completa', 'Show the full sidebar')
                : tr('Compactar la barra lateral', 'Compact the sidebar')
            }
            onClick={() =>
              updateWorkspace(mode === 'mix' ? { railMix: !rail } : { railPlayer: !rail })
            }
          >
            {rail ? <PanelLeftOpen size={15} /> : <PanelLeftClose size={15} />}
          </button>
          <span>{tr('tu espacio', 'your space')}</span>
          <i>/</i>
          <b>
            {view === 'web'
              ? 'radio / web'
              : mode === 'player'
                ? tr('reproductor', 'player')
                : tr('mezcla', 'mix')}
          </b>
        </div>
        <div
          className={`mode-switch is-${mode}`}
          role="group"
          aria-label={tr('Modo de uso', 'Mode')}
        >
          <i className="mode-indicator" aria-hidden="true" />
          <button
            className={mode === 'player' ? 'active' : ''}
            aria-pressed={mode === 'player'}
            data-help="player"
            onClick={() => changeMode('player')}
          >
            <Headphones size={14} />
            {tr('reproductor', 'player')}{' '}
          </button>
          <button
            className={mode === 'mix' ? 'active' : ''}
            aria-pressed={mode === 'mix'}
            data-help="mix"
            onClick={() => changeMode('mix')}
          >
            <SlidersHorizontal size={14} />
            {tr('mezcla', 'mix')}{' '}
          </button>
        </div>
        <div className="header-right">
          {viewer.available && !viewer.expanded && <VisualThumb viewer={viewer} />}
          <ActionChip />
          <ConnectionStatus />
          <button
            className="icon-button"
            aria-label={tr('Vista mini siempre visible', 'Always-on-top mini view')}
            data-help="mini"
            title={tr('Vista mini · siempre encima', 'Mini view · always on top')}
            onClick={() => toggleMini(true)}
          >
            <PictureInPicture2 size={16} />
          </button>
          <button
            className="icon-button"
            aria-label={tr('Abrir configuración', 'Open settings')}
            data-help="settings"
            title={tr('Configuración', 'Settings')}
            onClick={() => setSettings(true)}
          >
            <Settings2 size={16} />
          </button>
        </div>
      </header>
      <main className="sheet">
        <div
          inert={viewer.expanded || undefined}
          className={`sheet-scroll ${view === 'web' ? 'is-web' : ''} ${inWorkspace ? 'is-workspace' : ''}`}
        >
          <PersistenceNotice />
          <ResumeNotice />
          <RecoveredNotice />
          <UpdatesNotice onError={onError} />
          {!native && (
            <div className="notice">
              {tr(
                'Vista previa de la interfaz · el audio y las integraciones requieren la app de escritorio.',
                'Interface preview · audio and integrations require the desktop app.',
              )}{' '}
            </div>
          )}
          {view === 'web' ? (
            <WebExplorer onError={onError} suspended={settings || newPlaylist} />
          ) : mode === 'mix' ? (
            <MixView
              library={library}
              mapTracks={mapTitles}
              gridPlaylists={sourcePlaylists.map((p) => p.name)}
              keys={keys}
              onError={onError}
              loading={loading}
              onLoad={load}
              selected={selected}
              browseSelection={
                deviceView
                  ? openedLibrary?.tracks.find((track) => track.id === deviceSelected)?.title
                  : localLibrary.tracks.find((track) => track.id === selected)?.title
              }
              onLoadChosen={loadChosen}
              onTrigger={trigger}
              onLibrary={setLibrary}
              onEdit={edit}
              workspace={workspace}
              onWorkspace={updateWorkspace}
              browser={browser}
              onScreenKey={screenKey}
              onBrowse={browseBy}
              onRecallBank={recallBank}
              onSaveBank={saveBank}
              onSaveLoop={(slot) => void saveLoop(slot)}
            />
          ) : (
            <div className="listen-stage">
              <NowPlaying tracks={library.tracks} keys={keys} onError={onError} />
              {viewer.expanded ? (
                <div className="visual-reserve" />
              ) : (
                <VisualPanel viewer={viewer} mix={false} onError={onError} />
              )}
            </div>
          )}
          {!inWorkspace && browser}
        </div>
        {viewer.expanded && <VisualPanel viewer={viewer} mix={inWorkspace} onError={onError} />}
        <KeyHud />
      </main>
      <BottomBar
        tracks={library.tracks}
        keys={keys}
        helpExpanded={helpExpanded}
        onHelpExpand={setHelpExpanded}
        onError={onError}
        onNext={next}
      />
      <ActionPanel />
      {busy && !actionRuns.length && (
        <div className="busy-indicator" role="status">
          <LoaderCircle size={15} className="spinning" />
          {busy}
        </div>
      )}
      {notice && <Toast notice={notice} onClose={() => setNotice(null)} />}
      <AgentOfferSheet allowed={!settings && !newPlaylist} />
      {settings && (
        <Settings
          keys={keys}
          onKeys={saveKeys}
          onClose={() => setSettings(false)}
          onError={onError}
        />
      )}
      {newPlaylist && (
        <div className="modal-backdrop">
          <form
            className="modal playlist-modal"
            onSubmit={async (e) => {
              e.preventDefault();
              if (!playlistName.trim()) return;
              const saved = await edit(
                editingPlaylist !== null
                  ? { kind: 'renamePlaylist', id: editingPlaylist, name: playlistName }
                  : { kind: 'createPlaylist', name: playlistName },
              );
              if (saved) {
                setNewPlaylist(false);
                setPlaylistName('');
                setEditingPlaylist(null);
              }
            }}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                setNewPlaylist(false);
                setEditingPlaylist(null);
                setPlaylistName('');
              }
            }}
          >
            <div className="modal-header">
              <h2>
                {editingPlaylist !== null
                  ? tr('renombrar playlist', 'rename playlist')
                  : tr('nueva playlist', 'new playlist')}
              </h2>
              <button
                type="button"
                aria-label="Cancelar"
                onClick={() => {
                  setNewPlaylist(false);
                  setEditingPlaylist(null);
                  setPlaylistName('');
                }}
              >
                <X size={18} />
              </button>
            </div>
            <label>
              {tr('Nombre', 'Name')}{' '}
              <input
                autoFocus
                maxLength={80}
                value={playlistName}
                onChange={(e) => setPlaylistName(e.target.value)}
                placeholder={tr('Una selección para…', 'A selection for…')}
                required
              />
            </label>
            <button className="primary" type="submit">
              <Plus size={14} />
              {editingPlaylist !== null
                ? tr('Guardar nombre', 'Save name')
                : tr('Crear playlist', 'Create playlist')}
            </button>
          </form>
        </div>
      )}
    </div>
  );
}

function NavItem({
  active,
  icon,
  label,
  count,
  nested = false,
  depth = 0,
  chip = false,
  title,
  ...rest
}: {
  active: boolean;
  icon: ReactNode;
  label: string;
  count?: number;
  nested?: boolean;
  depth?: number;
  /** On the rail its two first letters stand in, because many lists share one icon. */
  chip?: boolean;
  onClick: () => void;
  onDoubleClick?: () => void;
  title?: string;
}) {
  return (
    <button
      className={`nav-item ${active ? 'active' : ''} ${nested ? 'nested' : ''} ${chip ? 'has-chip' : ''}`}
      aria-current={active ? 'page' : undefined}
      aria-label={label}
      title={title ?? label}
      style={nested ? ({ '--depth': depth } as CSSProperties) : undefined}
      {...rest}
    >
      {icon}
      {chip && (
        <span className="nav-chip" aria-hidden="true">
          {label.slice(0, 2)}
        </span>
      )}
      <span className="nav-label">{label}</span>
      {count !== undefined && <span className="nav-count">{count}</span>}
    </button>
  );
}

function MixView({
  library,
  mapTracks,
  gridPlaylists,
  keys,
  onError,
  loading,
  onLoad,
  selected,
  browseSelection,
  onLoadChosen,
  onTrigger,
  onLibrary,
  onEdit,
  workspace,
  onWorkspace,
  browser,
  onScreenKey,
  onBrowse,
  onRecallBank,
  onSaveBank,
  onSaveLoop,
}: {
  library: LibraryData;
  /** What each pad of the grid's library map holds. */
  mapTracks: string[];
  /** The names of the playlists the library page's pads take, from the open source. */
  gridPlaylists: string[];
  keys: KeyBinding[];
  onError: (e: unknown) => void;
  loading: number[];
  onLoad: (slot: number, id: number) => void;
  selected: number | null;
  browseSelection?: string;
  onLoadChosen: (slot: number) => void;
  onTrigger: (binding: KeyBinding) => void;
  onLibrary: (data: LibraryData) => void;
  onEdit: (edit: LibraryEdit) => unknown;
  workspace: Workspace;
  onWorkspace: (change: Partial<Workspace>) => void;
  browser: ReactNode;
  onScreenKey: (key: ScreenKey) => void;
  onBrowse: (delta: number) => void;
  onRecallBank: (index: number) => void;
  onSaveBank: (index: number) => void;
  onSaveLoop: (slot: number) => void;
}) {
  const { audio, midi } = useSnapshot();
  const [layout, setLayout] = useState<MixLayout>(() => {
    try {
      return readMixLayout(globalThis.localStorage);
    } catch {
      return 'console';
    }
  });
  const chooseLayout = (next: MixLayout) => {
    setLayout(next);
    try {
      saveMixLayout(globalThis.localStorage, next);
    } catch {
      // Access to the storage object itself can be blocked by the WebView.
    }
  };
  const slots = [0, 1].map((i) => audio?.slots[i] ?? EMPTY_SLOT);
  const layoutLabels: Record<MixLayout, string> = {
    console: 'RX3',
    'ddj-sb': 'DDJ-SB',
    classic: 'curado',
    compact: tr('Compacta', 'Compact'),
    monitor: tr('Monitor', 'Monitor'),
  };
  const suggested = suggestedMixLayout(midi.connected, midi.preset?.id);
  const waves = (
    <div className="zoom-stack">
      {slots.map((slot, i) => (
        <ZoomWave
          key={i}
          name={i ? 'B' : 'A'}
          tone={i ? 'b' : 'a'}
          trackId={library.tracks.some((t) => t.id === slot.id) ? slot.id : undefined}
          slot={slot}
          onSeek={
            slot.id
              ? (s) =>
                  call('audio_action', { action: { slot: i, kind: 'seek', value: s } }).catch(
                    onError,
                  )
              : undefined
          }
        />
      ))}
    </div>
  );
  const panels: { id: SidePanel; label: string }[] = [
    { id: 'library', label: tr('biblioteca', 'library') },
    { id: 'tools', label: tr('herramientas', 'tools') },
    { id: 'keyboard', label: tr('teclado', 'keyboard') },
    { id: 'midi', label: 'midi' },
  ];
  const workspaceRef = useRef<HTMLDivElement>(null);
  const moveSplit = (x: number) => {
    const bounds = workspaceRef.current?.getBoundingClientRect();
    if (bounds?.width) onWorkspace({ split: clampSplit((x - bounds.left) / bounds.width) });
  };
  return (
    <div
      ref={workspaceRef}
      className={`mix-workspace ${workspace.panelOpen ? '' : 'panel-closed'}`}
      style={{ '--split': workspace.split } as CSSProperties}
    >
      <section className="mix-main">
        <div
          className="mix-layout-bar"
          role="toolbar"
          aria-label={tr('Vista de mezcla', 'Mix layout')}
        >
          {MIX_LAYOUTS.map((option) => {
            const recommend = suggested === option && layout !== option;
            return (
              <button
                key={option}
                type="button"
                aria-pressed={layout === option}
                className={recommend ? 'mix-layout-suggested' : undefined}
                title={
                  recommend
                    ? tr(
                        'Vista sugerida para el DDJ-SB conectado',
                        'Suggested view for the connected DDJ-SB',
                      )
                    : undefined
                }
                onClick={() => chooseLayout(option)}
              >
                {layoutLabels[option]}
                {recommend ? tr(' · sugerida', ' · suggested') : ''}
              </button>
            );
          })}
          <button
            type="button"
            aria-pressed={workspace.deckKeyNotation === 'camelot'}
            aria-label={tr('Tonalidad principal en Camelot', 'Primary key in Camelot')}
            title={tr(
              'Intercambia Camelot y la nota musical en los decks',
              'Swap Camelot and the musical note on the decks',
            )}
            onClick={() =>
              onWorkspace({
                deckKeyNotation: workspace.deckKeyNotation === 'camelot' ? 'american' : 'camelot',
              })
            }
          >
            {workspace.deckKeyNotation === 'camelot' ? 'Camelot' : tr('Notas', 'Notes')}
          </button>
          {layout === 'console' && (
            <button
              type="button"
              aria-pressed={workspace.badges}
              title={tr(
                'Muestra en cada control su atajo de teclado',
                'Shows each control its keyboard shortcut',
              )}
              onClick={() => onWorkspace({ badges: !workspace.badges })}
            >
              {tr('teclas', 'keys')}
            </button>
          )}
          <button
            type="button"
            aria-pressed={workspace.haptics}
            title={tr(
              'Toques al mover controles, en un trackpad con Force Touch',
              'Taps when moving controls, on a Force Touch trackpad',
            )}
            onClick={() => onWorkspace({ haptics: !workspace.haptics })}
          >
            {tr('toques', 'haptics')}
          </button>
          <span className="mix-bar-gap" />
          <button
            type="button"
            className="icon-button"
            aria-pressed={workspace.panelOpen}
            aria-label={tr('Panel lateral', 'Side panel')}
            title={
              workspace.panelOpen
                ? tr(
                    'Ocultar el panel para enfocarte en la mezcla',
                    'Hide the panel to focus on mixing',
                  )
                : tr('Mostrar el panel', 'Show the panel')
            }
            onClick={() => onWorkspace({ panelOpen: !workspace.panelOpen })}
          >
            {workspace.panelOpen ? <PanelRightClose size={15} /> : <PanelRightOpen size={15} />}
          </button>
        </div>
        <LiveStems slots={slots} onError={onError} />
        <div className="mix-stage">
          <DeckKeyNotation.Provider value={workspace.deckKeyNotation}>
            {layout === 'console' ? (
              <HardwareConsole
                library={library}
                keys={keys}
                loading={loading}
                onError={onError}
                selected={selected}
                onLoad={onLoad}
                onEdit={onEdit}
                badges={workspace.badges}
                autoGain={workspace.autoGain}
                onAutoGain={(autoGain) => onWorkspace({ autoGain })}
                onScreenKey={onScreenKey}
                onBrowse={onBrowse}
                bank={workspace.bank}
                onRecallBank={onRecallBank}
                onSaveBank={onSaveBank}
                onSaveLoop={onSaveLoop}
              />
            ) : (
              <div className={`mix-classic mix-${layout}-layout`}>
                {waves}
                {layout === 'ddj-sb' ? (
                  <DdjSbConsole
                    tracks={library.tracks}
                    loading={loading}
                    sampleSelection={selected}
                    browseSelection={browseSelection}
                    onLoad={onLoad}
                    onLoadChosen={onLoadChosen}
                    onBrowse={onBrowse}
                    onOpenLibrary={() => onScreenKey('browse')}
                    onError={onError}
                  />
                ) : layout === 'monitor' ? (
                  <MixMonitor
                    slots={slots}
                    titles={slots.map(
                      (slot) => library.tracks.find((track) => track.id === slot.id)?.title,
                    )}
                    crossfader={audio?.crossfader ?? 0.5}
                    masterPeak={audio?.peak ?? 0}
                    onError={onError}
                  />
                ) : (
                  <div className="console">
                    <Deck
                      index={0}
                      onLibrary={onLibrary}
                      tracks={library.tracks}
                      keys={keys}
                      onError={onError}
                      loading={loading.includes(0)}
                    />
                    <Mixer keys={keys} onError={onError} />
                    <Deck
                      index={1}
                      onLibrary={onLibrary}
                      tracks={library.tracks}
                      keys={keys}
                      onError={onError}
                      loading={loading.includes(1)}
                    />
                  </div>
                )}
              </div>
            )}
          </DeckKeyNotation.Provider>
        </div>
      </section>
      {workspace.panelOpen && (
        <>
          <div
            className="mix-divider"
            role="separator"
            aria-orientation="vertical"
            aria-label={tr('Ancho del panel lateral', 'Side panel width')}
            aria-valuemin={35}
            aria-valuemax={82}
            aria-valuenow={Math.round(workspace.split * 100)}
            tabIndex={0}
            title={tr(
              'Arrastra para ajustar · doble clic: restablecer',
              'Drag to adjust · double-click: reset',
            )}
            onPointerDown={(e) => e.currentTarget.setPointerCapture(e.pointerId)}
            onPointerMove={(e) => {
              if (e.currentTarget.hasPointerCapture(e.pointerId)) moveSplit(e.clientX);
            }}
            onDoubleClick={() => onWorkspace({ split: DEFAULT_WORKSPACE.split })}
            onKeyDown={(e) => {
              const step = { ArrowLeft: -0.02, ArrowRight: 0.02 }[e.key];
              if (!step) return;
              e.preventDefault();
              e.stopPropagation();
              onWorkspace({ split: clampSplit(workspace.split + step) });
            }}
          />
          <aside className="mix-panel" aria-label={tr('Panel lateral', 'Side panel')}>
            <TrackInfo
              library={library}
              selected={selected}
              open={workspace.info}
              onToggle={() => onWorkspace({ info: !workspace.info })}
              onLoad={onLoad}
              loading={loading}
            />
            <div className="mix-panel-tabs" role="tablist">
              {panels.map((panel) => (
                <button
                  key={panel.id}
                  type="button"
                  role="tab"
                  aria-selected={workspace.panel === panel.id}
                  onClick={() => onWorkspace({ panel: panel.id })}
                >
                  {panel.label}
                </button>
              ))}
            </div>
            <div className="mix-panel-body" role="tabpanel">
              {workspace.panel === 'library' && browser}
              {workspace.panel === 'tools' && (
                <div className="mix-tools">
                  {layout === 'console' ? (
                    <DeckTools
                      library={library}
                      loading={loading}
                      onError={onError}
                      onLibrary={onLibrary}
                    />
                  ) : (
                    <div className="classic-fx">
                      <div>
                        <ColorFxPanel slots={slots} onError={onError} />
                      </div>
                      <div>
                        <BeatFxPanel units={audio?.beatFx ?? []} onError={onError} />
                        <button
                          className="rx-fx-on"
                          aria-pressed={workspace.autoGain}
                          title={tr(
                            'Iguala el nivel de las pistas a −14 LUFS, hasta ±12 dB',
                            'Matches track levels to −14 LUFS, up to ±12 dB',
                          )}
                          onClick={() => {
                            onWorkspace({ autoGain: !workspace.autoGain });
                            call('audio_action', {
                              action: {
                                slot: 0,
                                kind: 'autoGain',
                                value: workspace.autoGain ? 0 : 1,
                              },
                            }).catch(onError);
                          }}
                        >
                          AUTO GAIN
                        </button>
                      </div>
                      <div>
                        <FxSlotsPanel banks={audio?.fxSlots ?? []} onError={onError} />
                      </div>
                    </div>
                  )}
                  <SampleBank
                    tracks={library.tracks}
                    keys={keys}
                    onError={onError}
                    onLoad={onLoad}
                    selected={selected}
                  />
                  {layout === 'console' && (
                    <details className="rx-extra">
                      <summary>{tr('Mixer completo de curado', 'Full curado mixer')}</summary>
                      <Mixer keys={keys} onError={onError} />
                    </details>
                  )}
                </div>
              )}
              {workspace.panel === 'keyboard' && (
                <KeyboardGuide keys={keys} onTrigger={onTrigger} />
              )}
              {workspace.panel === 'midi' && (
                <MidiGuide playlists={gridPlaylists} mapTracks={mapTracks} />
              )}
            </div>
          </aside>
        </>
      )}
    </div>
  );
}

const HEALTHY: LibraryHealth = { missing: [], offline: [], duplicates: [], healed: 0 };
function SourceSelect({
  view,
  onView,
  playlists,
  collections,
  devices,
  activeDevice,
  rows,
}: {
  view: string;
  onView: (view: string) => void;
  playlists: LibraryData['playlists'];
  collections: LibraryData['collections'];
  devices: DeviceInfo[];
  activeDevice?: string;
  rows: PlaylistRow[];
}) {
  return (
    <label className="source-select">
      <span>{tr('Fuente', 'Source')}</span>
      <select
        aria-label={tr('Fuente de pistas', 'Track source')}
        value={view}
        onChange={(e) => onView(e.target.value)}
      >
        <option value="all">{tr('toda la música', 'all music')}</option>
        <option value="favorites">{tr('favoritos', 'favorites')}</option>
        {playlists.length > 0 && (
          <optgroup label="playlists">
            {playlists.map((playlist) => (
              <option key={playlist.id} value={`playlist:${playlist.id}`}>
                {playlist.name}
              </option>
            ))}
          </optgroup>
        )}
        {collections.length > 0 && (
          <optgroup label={tr('colecciones', 'collections')}>
            {collections.map((collection) => (
              <option key={collection.id} value={`collection:${collection.id}`}>
                {collection.name}
              </option>
            ))}
          </optgroup>
        )}
        {devices.map((device) => (
          <optgroup key={device.id} label={device.name}>
            {device.rekordbox && (
              <option value={deviceViewId(device.id, { kind: 'tracks' })}>
                {tr('todas las pistas', 'all tracks')}
              </option>
            )}
            {device.id === activeDevice &&
              rows
                .filter(({ node }) => !node.folder)
                .map(({ node, depth }) => (
                  <option
                    key={node.id}
                    value={deviceViewId(device.id, { kind: 'playlist', id: node.id })}
                  >
                    {`${'  '.repeat(depth)}${node.name}`}
                  </option>
                ))}
            <option value={deviceViewId(device.id, { kind: 'files' })}>
              {tr('archivos', 'files')}
            </option>
          </optgroup>
        ))}
      </select>
    </label>
  );
}

function Toast({
  notice,
  onClose,
}: {
  notice: { text: string; error: boolean };
  onClose: () => void;
}) {
  return (
    <div
      className={`toast ${notice.error ? 'error' : ''}`}
      role={notice.error ? 'alert' : 'status'}
    >
      <span>{notice.text}</span>
      <button aria-label={tr('Cerrar aviso', 'Close notice')} onClick={onClose}>
        <X size={15} />
      </button>
    </div>
  );
}

function ConnectionStatus() {
  const s = useSnapshot();
  const failed = !!s.error || s.audio?.streamError;
  return (
    <span
      className={`connection ${failed ? 'failed' : ''}`}
      title={
        failed
          ? tr(
              'Recupera la salida en Configuración → Audio',
              'Recover the output in Settings → Audio',
            )
          : (s.output?.device ?? tr('Iniciando motor', 'Starting engine'))
      }
    >
      <span className={`status-dot ${!failed && s.output ? 'active' : ''}`} />
      {failed && !s.output
        ? tr('sin salida de audio', 'no audio output')
        : failed
          ? tr('audio en pausa · Configuración', 'audio paused · Settings')
          : s.output
            ? `${s.output.backend} · ${s.output.sampleRate / 1000} kHz`
            : tr('audio nativo', 'native audio')}
    </span>
  );
}

function ResumeNotice() {
  const { resumeNotice } = useSnapshot();
  const [dismissed, setDismissed] = useState<string>();
  if (!resumeNotice || resumeNotice === dismissed) return null;
  return (
    <div className="notice" role="status">
      {tr('Sesión', 'Session')} · {resumeNotice}{' '}
      <button onClick={() => setDismissed(resumeNotice)}>{tr('Cerrar', 'Dismiss')}</button>
    </div>
  );
}

/** The library file was damaged at launch: says what is in use now and where the damaged one is. */
function RecoveredNotice() {
  const { recovered } = useSnapshot();
  const [dismissed, setDismissed] = useState(false);
  if (!recovered || dismissed) return null;
  const { copy, kept } = recovered;
  return (
    <div className="notice" role="alert">
      {copy
        ? tr(
            `La biblioteca estaba dañada. Se restauró el respaldo del ${copy}; faltan los cambios posteriores.`,
            `The library was damaged. The backup from ${copy} is in use; later changes are missing.`,
          )
        : tr(
            'La biblioteca estaba dañada y no había respaldo, así que empieza vacía. Tu música sigue en su lugar: vuelve a importarla.',
            'The library was damaged and had no backup, so it starts empty. Your music is where it was: import it again.',
          )}{' '}
      {tr(
        `El archivo dañado se guardó en la carpeta «${kept}», junto a la biblioteca.`,
        `The damaged file is kept in the “${kept}” folder, next to the library.`,
      )}{' '}
      <button onClick={() => setDismissed(true)}>{tr('Cerrar', 'Dismiss')}</button>
    </div>
  );
}

function PersistenceNotice() {
  const { persistenceError } = useSnapshot();
  return persistenceError ? (
    <div role="alert" className="notice error-text">
      {tr('No se pudieron guardar los cues:', 'Could not save cues:')} {persistenceError}
      {tr(
        '. Comprueba el espacio en disco antes de salir.',
        '. Check disk space before quitting.',
      )}{' '}
    </div>
  ) : null;
}
