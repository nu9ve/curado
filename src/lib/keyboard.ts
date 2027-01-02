import type { Audio, KeyBinding } from './types';
import { currentLanguage } from './language';
type Modifier = '' | 'shift' | 'ctrl' | 'alt';
const key = (
  code: string,
  slot: number,
  kind: string,
  value = 0,
  mod: Modifier = '',
): KeyBinding => ({
  code,
  shift: mod === 'shift',
  ...(mod === 'ctrl' ? { ctrl: true } : {}),
  ...(mod === 'alt' ? { alt: true } : {}),
  action: { slot, kind, value },
});
/** What each hand reaches, mirrored: the same finger does the same job on either deck. */
export const HANDS = [
  {
    slot: 0,
    pads: ['Digit1', 'Digit2', 'Digit3', 'Digit4', 'KeyQ', 'KeyW', 'KeyE', 'KeyR'],
    play: 'KeyF',
    cue: 'KeyD',
    sync: 'KeyG',
    back: 'KeyA',
    forward: 'KeyS',
    loopIn: 'KeyZ',
    loopOut: 'KeyX',
    reloop: 'KeyC',
    slip: 'KeyV',
    fx: 'KeyT',
    auto: 'KeyB',
  },
  {
    slot: 1,
    pads: ['Digit7', 'Digit8', 'Digit9', 'Digit0', 'KeyU', 'KeyI', 'KeyO', 'KeyP'],
    play: 'KeyJ',
    cue: 'KeyK',
    sync: 'KeyH',
    back: 'KeyL',
    forward: 'Semicolon',
    loopIn: 'Slash',
    loopOut: 'Period',
    reloop: 'Comma',
    slip: 'KeyM',
    fx: 'KeyY',
    auto: 'KeyN',
  },
];
export const DEFAULT_KEYS: KeyBinding[] = [
  // Everyone's first reach: the bar stops or starts the whole mix.
  key('Space', 0, 'toggleBoth'),
  key('Escape', 0, 'panic'),
  // The list: up and down to choose, Shift and a side to load into that deck.
  key('ArrowUp', 0, 'listMove', -1),
  key('ArrowDown', 0, 'listMove', 1),
  key('ArrowUp', 0, 'listMove', -8, 'shift'),
  key('ArrowDown', 0, 'listMove', 8, 'shift'),
  key('ArrowLeft', 0, 'listLoad', 0, 'shift'),
  key('ArrowRight', 1, 'listLoad', 0, 'shift'),
  key('ArrowLeft', 0, 'crossfader', 0, 'ctrl'),
  key('ArrowDown', 0, 'crossfader', 0.5, 'ctrl'),
  key('ArrowRight', 0, 'crossfader', 1, 'ctrl'),
  key('KeyB', 2, 'beatFxOn', 1, 'alt'),
  key('BracketLeft', 0, 'bankMove', -1, 'alt'),
  key('BracketRight', 0, 'bankMove', 1, 'alt'),
  ...HANDS.flatMap((hand) => [
    // Plain plays a cue, Shift saves it, Control deletes it.
    ...hand.pads.flatMap((code, cue) => [
      key(code, hand.slot, 'cue', cue),
      key(code, hand.slot, 'setCue', cue, 'shift'),
      key(code, hand.slot, 'clearCue', cue, 'ctrl'),
    ]),
    key(hand.play, hand.slot, 'toggle'),
    key(hand.cue, hand.slot, 'cue', 0),
    key(hand.sync, hand.slot, 'sync', 1),
    key(hand.sync, hand.slot, 'masterDeck', 0, 'shift'),
    key(hand.sync, hand.slot, 'keyLock', 1, 'ctrl'),
    key(hand.back, hand.slot, 'nudge', -0.05),
    key(hand.forward, hand.slot, 'nudge', 0.05),
    key(hand.back, hand.slot, 'beatJump', -1, 'shift'),
    key(hand.forward, hand.slot, 'beatJump', 1, 'shift'),
    key(hand.back, hand.slot, 'beatJump', -4, 'ctrl'),
    key(hand.forward, hand.slot, 'beatJump', 4, 'ctrl'),
    key(hand.loopIn, hand.slot, 'loopIn'),
    key(hand.loopOut, hand.slot, 'loopOut'),
    key(hand.reloop, hand.slot, 'loop'),
    key(hand.loopIn, hand.slot, 'loopScale', 0.5, 'shift'),
    key(hand.loopOut, hand.slot, 'loopScale', 2, 'shift'),
    key(hand.reloop, hand.slot, 'quantize', 1, 'shift'),
    key(hand.reloop, hand.slot, 'saveLoop', 0, 'ctrl'),
    key(hand.slip, hand.slot, 'slip', 1),
    key(hand.slip, hand.slot, 'reverse', 1, 'shift'),
    key(hand.fx, hand.slot, 'beatFxOn', 1),
    // One press for a loop, Shift and Control for its length, before or during it.
    key(hand.auto, hand.slot, 'autoLoop'),
    key(hand.auto, hand.slot, 'loopScale', 0.5, 'shift'),
    key(hand.auto, hand.slot, 'loopScale', 2, 'ctrl'),
  ]),
  // Option with a pad's key fires the sample at that place.
  ...['Digit1', 'Digit2', 'Digit3', 'Digit4', 'Digit7', 'Digit8', 'Digit9', 'Digit0'].map(
    (code, i) => key(code, i + 2, 'trigger', 0, 'alt'),
  ),
];
/** A key can only say "pressed": these flip whatever the engine reports now. */
export const TOGGLE_KINDS = new Set([
  'slip',
  'rollSlip',
  'reverse',
  'beatFxOn',
  'keyLock',
  'sync',
  'quantize',
  'fxSlot1On',
  'fxSlot2On',
  'fxSlot3On',
]);
/** Handled by the interface: they move through a list, which the engine knows nothing about. */
/** The library page's moves and Shift on Up/Down: the interface owns the list and playlists. */
export const LIBRARY_KINDS = new Set([
  'playlistMove',
  'playlistPick',
  'listPick',
  'listTop',
  'listCompatible',
  'listSort',
  'listLoadSync',
]);
export const LOCAL_KINDS = new Set([
  'listMove',
  'listLoad',
  'saveLoop',
  'bankMove',
  ...LIBRARY_KINDS,
]);
/** What can be typed in. It keeps its keys while it has focus, and only then. */
export const TEXT_ENTRY =
  'input:not([type="range"],[type="checkbox"],[type="radio"],[type="button"],[type="color"]),textarea,[contenteditable="true"]';
/** The keys controls work with themselves. */
const CONTROL_KEYS = new Set(['Space', 'Enter', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight']);
const CONTROLS = 'button,select,summary,a[href],[role="slider"]';
/**
 * Whether focus came from walking the page with Tab. `:focus-visible` cannot tell: browsers turn
 * it on for whatever has focus at the first key pressed, so a clicked row or knob would then
 * take the arrows.
 */
let tabbing = false;
export const reachedWithTab = () => tabbing;
if (typeof window !== 'undefined') {
  window.addEventListener(
    'keydown',
    (event) => {
      if (event.code === 'Tab') tabbing = true;
    },
    true,
  );
  window.addEventListener(
    'pointerdown',
    () => {
      tabbing = false;
    },
    true,
  );
}
/**
 * A control reached with Tab keeps the keys it works with, so the app can be used without a
 * pointer. The focus a click leaves behind claims nothing: having touched a knob, a menu or a
 * row must not take the keyboard away from the mix.
 */
export function keyIsForTheMix(
  target: Pick<Element, 'closest'>,
  code: string,
  tabbed = reachedWithTab(),
) {
  if (target.closest(TEXT_ENTRY)) return false;
  return !(tabbed && CONTROL_KEYS.has(code) && target.closest(CONTROLS));
}
const LATER_KINDS = new Set(['autoLoop', 'saveLoop', 'bankMove']);
/** A layout saved before these existed gets their keys, where they are still free. */
export function withAutoLoopKeys(saved: KeyBinding[]) {
  const combo = (b: KeyBinding) => `${b.code}:${b.shift}:${!!b.ctrl}:${!!b.alt}`;
  const taken = new Set(saved.map(combo));
  const known = new Set(saved.map((binding) => binding.action.kind));
  const added = DEFAULT_KEYS.filter(
    (binding) =>
      !taken.has(combo(binding)) &&
      (LATER_KINDS.has(binding.action.kind)
        ? !known.has(binding.action.kind)
        : binding.action.kind === 'loopScale' &&
          ['KeyB', 'KeyN'].includes(binding.code) &&
          !known.has('autoLoop')),
  );
  return added.length ? [...saved, ...added] : saved;
}
export function keyLabel(code: string) {
  return (
    (
      {
        Space: '␣',
        ArrowLeft: '←',
        ArrowRight: '→',
        ArrowDown: '↓',
        ArrowUp: '↑',
        Escape: 'ESC',
        Semicolon: ';',
        Comma: ',',
        Period: '.',
        Slash: '/',
        BracketLeft: '[',
        BracketRight: ']',
      } as Record<string, string>
    )[code] ?? code.replace('Key', '').replace('Digit', '')
  );
}
/**
 * macOS draws modifiers as symbols and calls Alt "Option"; Windows and Linux keyboards print Ctrl
 * and Alt. ⇧ is on both. Without a document, as in tests, the macOS form is the default.
 */
export function isMacPlatform() {
  return typeof document === 'undefined' || document.documentElement.dataset.platform === 'macos';
}
/** The Alt key's name in sentences: "Mantén Option" on a Mac, "Mantén Alt" elsewhere. */
export function altName(mac = isMacPlatform()) {
  return mac ? 'Option' : 'Alt';
}
/** The Alt key on a badge. */
export function altSymbol(mac = isMacPlatform()) {
  return mac ? '⌥' : 'Alt';
}
export function bindingLabel(binding: KeyBinding, mac = isMacPlatform()) {
  const modifier = mac
    ? `${binding.ctrl ? '⌃' : ''}${binding.alt ? '⌥' : ''}${binding.shift ? '⇧' : ''}`
    : [binding.ctrl && 'Ctrl', binding.alt && 'Alt', binding.shift && '⇧']
        .filter(Boolean)
        .join('+');
  return `${modifier ? `${modifier} ` : ''}${keyLabel(binding.code)}`;
}
/** Unit 2 is the master for effects, but sample 1 for transport. */
export function isMasterFx({ slot, kind }: KeyBinding['action']) {
  return slot === 2 && (kind.startsWith('beatFx') || kind.startsWith('fxTouch'));
}

export function actionLabel(kind: string) {
  if (currentLanguage() === 'en') {
    const english: Record<string, string> = {
      toggleBoth: 'Play / pause all',
      autoLoop: 'Auto loop',
      setLoopCue: 'Save loop cue',
      saveLoop: 'Save loop to library',
      bankMove: 'Sample bank',
      listMove: 'Move in the list',
      listLoad: 'Load the selection',
      listLoadSync: 'Load the selection with sync',
      playlistMove: 'Previous/next playlist',
      playlistPick: 'Show a playlist',
      listPick: 'Pick a track of the grid map',
      listTop: 'Top of the list',
      listCompatible: 'Only tracks that fit the master',
      listSort: 'Sort by BPM or key',
      releaseFx: 'Release FX',
      channelCue: 'Headphone cue',
      masterCue: 'Master in headphones',
      clearCue: 'Delete cue',
      crossfaderCurve: 'Crossfader curve',
      trim: 'Trim',
      color: 'Color FX knob',
      colorFx: 'Color FX on this channel',
      colorParam: 'Color FX parameter',
      beatFx: 'Beat FX',
      beatFxOn: 'Beat FX on/off',
      beatFxBeats: 'Beat FX division',
      beatFxDepth: 'Beat FX level/depth',
      beatFxBpm: 'Beat FX tempo',
      fxSlot1On: 'FX 1 on/off',
      fxSlot2On: 'FX 2 on/off',
      fxSlot3On: 'FX 3 on/off',
      fxSlot1Kind: 'FX 1 effect',
      fxSlot2Kind: 'FX 2 effect',
      fxSlot3Kind: 'FX 3 effect',
      fxSlotsDepth: 'FX 1–3 level/depth',
      fxSlotsBeats: 'FX 1–3 division',
      fxTouch: 'Touch FX (while held)',
      fxTouchEnd: 'Touch FX release',
      fxTouchDepth: 'Touch FX level/depth',
      fxTouchBeats: 'Touch FX division',
      slip: 'Slip',
      rollSlip: 'Slip roll (on/off)',
      reverse: 'Reverse',
      roll: 'Roll',
      rollEnd: 'Roll release',
      beatJump: 'Beat jump',
      loopScale: 'Loop length',
      jogTouch: 'Platter touch',
      jogMove: 'Platter',
      jogBend: 'Tempo bend',
      jog: 'Jog (scratch when touched, bend otherwise)',
      cueMix: 'Headphones mix',
      cueLevel: 'Headphones level',
      brake: 'Vinyl brake',
      sampler: 'Sampler level',
      autoGain: 'Auto gain',
      nudge: 'Nudge (seconds)',
      toggle: 'Play / pause',
      cue: 'Hot cue',
      setCue: 'Save cue',
      playBoth: 'Play A + B',
      pauseBoth: 'Pause A + B',
      cueBoth: 'Hot cue A + B',
      loop: 'Loop on/off',
      loopIn: 'Loop IN',
      loopOut: 'Loop OUT',
      trigger: 'Trigger sample',
      crossfader: 'Crossfader',
      panic: 'Mute all',
      gain: 'Volume',
      rate: 'Speed',
      low: 'Low',
      mid: 'Mid',
      high: 'High',
      filter: 'LP filter',
      echo: 'Echo',
      highPass: 'HP filter',
      echoBeats: 'Echo in beats',
      quantize: 'Quantize',
      loopBeats: 'Beat loop',
      sync: 'Tempo sync',
      masterDeck: 'Master deck',
      tempo: 'Tempo',
      transpose: 'Transpose',
      transposeStep: 'Transpose one semitone',
      keyLock: 'Key lock',
      keySync: 'Key sync',
      master: 'Master',
    };
    return english[kind] ?? kind;
  }
  return (
    (
      {
        toggleBoth: 'Play / pausa general',
        listMove: 'Moverse en la lista',
        listLoad: 'Cargar la selección',
        listLoadSync: 'Cargar la selección con sync',
        playlistMove: 'Playlist anterior/siguiente',
        playlistPick: 'Mostrar una playlist',
        listPick: 'Elegir una pista del mapa de la rejilla',
        listTop: 'Al principio de la lista',
        listCompatible: 'Solo pistas que encajan con el master',
        listSort: 'Ordenar por BPM o tonalidad',
        releaseFx: 'Release FX',
        channelCue: 'Cue de audífonos',
        masterCue: 'Master en audífonos',
        clearCue: 'Borrar cue',
        crossfaderCurve: 'Curva del crossfader',
        trim: 'Trim',
        color: 'Perilla Color FX',
        colorFx: 'Color FX de este canal',
        colorParam: 'Parámetro Color FX',
        beatFx: 'Beat FX',
        beatFxOn: 'Beat FX on/off',
        beatFxBeats: 'División Beat FX',
        beatFxDepth: 'Nivel/profundidad Beat FX',
        beatFxBpm: 'Tempo Beat FX',
        fxSlot1On: 'FX 1 on/off',
        fxSlot2On: 'FX 2 on/off',
        fxSlot3On: 'FX 3 on/off',
        fxSlot1Kind: 'Efecto de FX 1',
        fxSlot2Kind: 'Efecto de FX 2',
        fxSlot3Kind: 'Efecto de FX 3',
        fxSlotsDepth: 'Nivel/profundidad FX 1–3',
        fxSlotsBeats: 'División FX 1–3',
        fxTouch: 'FX touch (mientras se mantiene)',
        fxTouchEnd: 'Soltar FX touch',
        fxTouchDepth: 'Nivel/profundidad FX touch',
        fxTouchBeats: 'División FX touch',
        slip: 'Slip',
        rollSlip: 'Roll con slip (sí/no)',
        reverse: 'Reversa',
        roll: 'Roll',
        rollEnd: 'Soltar roll',
        beatJump: 'Salto en beats',
        loopScale: 'Largo del loop',
        jogTouch: 'Tocar plato',
        jogMove: 'Plato',
        jogBend: 'Doblar tempo',
        jog: 'Jog (scratch al tocar, si no dobla el tempo)',
        cueMix: 'Mezcla de audífonos',
        cueLevel: 'Volumen de audífonos',
        brake: 'Freno de vinilo',
        sampler: 'Nivel del sampler',
        autoGain: 'Ganancia automática',
        nudge: 'Nudge (segundos)',
        toggle: 'Play / pausa',
        cue: 'Hot cue',
        setCue: 'Guardar cue',
        playBoth: 'Reproducir A + B',
        pauseBoth: 'Pausar A + B',
        cueBoth: 'Hot cue A + B',
        loop: 'Loop on/off',
        loopIn: 'Loop IN',
        loopOut: 'Loop OUT',
        trigger: 'Disparar sample',
        crossfader: 'Crossfader',
        panic: 'Silenciar todo',
        gain: 'Volumen',
        rate: 'Velocidad',
        low: 'Graves',
        mid: 'Medios',
        high: 'Agudos',
        filter: 'Filtro LP',
        echo: 'Echo',
        highPass: 'Filtro HP',
        echoBeats: 'Echo en beats',
        quantize: 'Cuantizado',
        setLoopCue: 'Guardar loop cue',
        saveLoop: 'Guardar loop en la biblioteca',
        bankMove: 'Banco de samples',
        autoLoop: 'Auto loop',
        loopBeats: 'Loop en beats',
        sync: 'Sync de tempo',
        masterDeck: 'Deck master',
        tempo: 'Tempo',
        transpose: 'Transposición',
        transposeStep: 'Transponer un semitono',
        keyLock: 'Key lock',
        keySync: 'Key sync',
        master: 'Master',
      } as Record<string, string>
    )[kind] ?? kind
  );
}
/** Player mode keeps only deck A transport (mirrors `session.rs`, slightly stricter). */
export function allowedInMode(action: KeyBinding['action'], mode: 'player' | 'mix') {
  if (['playBoth', 'pauseBoth', 'cueBoth'].includes(action.kind)) return mode === 'mix';
  // The bar means play and pause in both modes: in the player that is its one deck.
  if (action.kind === 'toggleBoth') return true;
  return mode === 'mix' || (action.slot === 0 && action.kind !== 'crossfader');
}
/** What a key really sends, from what the engine reports at this moment. */
export function resolveAction(
  action: KeyBinding['action'],
  audio: Audio | null | undefined,
  mode: 'player' | 'mix',
): KeyBinding['action'] {
  if (action.kind === 'toggleBoth' && mode === 'player')
    return { slot: 0, kind: 'toggle', value: 0 };
  if (!TOGGLE_KINDS.has(action.kind)) return action;
  const slot = audio?.slots[action.slot];
  const on = {
    slip: slot?.slip,
    rollSlip: slot?.rollSlip,
    reverse: slot?.reverse,
    beatFxOn: audio?.beatFx?.[action.slot]?.on,
    keyLock: slot?.tuning.keyLock,
    sync: slot?.sync,
    quantize: slot?.quantize,
    fxSlot1On: audio?.fxSlots?.[action.slot]?.slots[0]?.on,
    fxSlot2On: audio?.fxSlots?.[action.slot]?.slots[1]?.on,
    fxSlot3On: audio?.fxSlots?.[action.slot]?.slots[2]?.on,
  }[action.kind];
  return { ...action, value: on ? 0 : 1 };
}
export function matchKey(
  event: Pick<KeyboardEvent, 'code' | 'shiftKey' | 'metaKey' | 'ctrlKey' | 'altKey' | 'repeat'>,
  bindings: KeyBinding[],
  mode: 'player' | 'mix',
  /** A pointer is down: a modifier may be there for the drag, so it need not mean a thing here. */
  dragging = false,
) {
  // Command stays the system's and the app's: quit, copy, close.
  if (event.metaKey) return undefined;
  const find = (shift: boolean, ctrl: boolean, alt: boolean) =>
    bindings.find(
      (b) => b.code === event.code && b.shift === shift && !!b.ctrl === ctrl && !!b.alt === alt,
    );
  const binding =
    find(event.shiftKey, event.ctrlKey, event.altKey) ??
    (dragging ? find(false, false, false) : undefined);
  // Holding an arrow runs down a list; holding anything else must not stutter the music.
  if (event.repeat && binding?.action.kind !== 'listMove') return undefined;
  return binding && allowedInMode(binding.action, mode) ? binding : undefined;
}
