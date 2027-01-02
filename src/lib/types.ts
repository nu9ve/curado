import type { CommandArguments } from './commands';
export interface Track {
  id: number;
  path: string;
  title: string;
  artist: string;
  duration: number;
  sampleRate: number;
  favorite: boolean;
  music: MusicAnalysis | null;
  kind: 'track' | 'loop' | 'stem';
  tags: string[];
  /** The track a loop or a stem came from. */
  parent: number | null;
  stem: string | null;
  stemModel?: string | null;
  /** Played from a connected drive: known for its cues, not listed in the library. */
  device: boolean;
}
export interface DeviceInfo {
  id: string;
  name: string;
  rekordbox: boolean;
}
export interface DeviceTrack {
  id: number;
  title: string;
  artist: string;
  album: string;
  genre: string;
  key: string | null;
  bpm: number;
  duration: number;
  rating: number;
}
export interface DevicePlaylist {
  id: number;
  parent: number;
  name: string;
  folder: boolean;
  sort: number;
  tracks: number[];
}
export interface DeviceExport {
  tracks: DeviceTrack[];
  playlists: DevicePlaylist[];
}
export interface FolderEntry {
  entry: number;
  name: string;
}
export interface DeviceFolder {
  name: string;
  parent: number | null;
  folders: FolderEntry[];
  files: FolderEntry[];
  truncated: boolean;
}
export interface CueStyle {
  color: [number, number, number] | null;
  label: string | null;
}
export interface MemoryCue {
  start: number;
  end: number | null;
  color: [number, number, number] | null;
  label: string | null;
}
export interface CueInfo {
  hot: (CueStyle | null)[];
  memory: MemoryCue[];
  cues?: number[];
  cueEnds?: number[];
}
export interface MusicalKey {
  tonic: number;
  minor: boolean;
}
export interface MusicAnalysis {
  version: number;
  bpm: number | null;
  beatOffset: number;
  bpmConfidence: number;
  key: MusicalKey | null;
  keyConfidence: number;
  manual: boolean;
  /** Seconds of a bar's first beat; 0 when unknown, which reads as the first grid line. */
  downbeat: number;
  /** Seconds of the first audible sound: where an unsaved cue starts. */
  firstSound: number;
  /** Read from a rekordbox export rather than estimated. */
  imported: boolean;
}
export interface Tuning {
  rate: number;
  semitones: number;
  keyLock: boolean;
}
export const EMPTY_MUSIC: MusicAnalysis = {
  version: 2,
  bpm: null,
  beatOffset: 0,
  bpmConfidence: 0,
  key: null,
  keyConfidence: 0,
  manual: false,
  downbeat: 0,
  firstSound: 0,
  imported: false,
};
export const DEFAULT_TUNING: Tuning = { rate: 1, semitones: 0, keyLock: true };
export interface Playlist {
  id: number;
  name: string;
  tracks: number[];
}
export interface CollectionFilter {
  query: string;
  kind: string | null;
  tags: string[];
  maxDuration: number | null;
  favorite: boolean;
}
export interface Collection {
  id: number;
  name: string;
  filter: CollectionFilter;
}
export interface LibraryHealth {
  missing: number[];
  offline: number[];
  duplicates: number[];
  healed: number;
}
export interface RelinkReport {
  found: number;
  unsure: number;
  notFound: number;
  partial: boolean;
}
export interface StemsProgress {
  track: number;
  title: string;
  stage: string;
  message: string | null;
  overLimit: boolean;
}
export interface StemsStatus {
  runtime: { python: string; engine: string; version: string } | null;
  folder: string;
  usedBytes: number;
  limitGb: number;
  freeBytes: number | null;
  job: StemsProgress | null;
}
export interface Library {
  tracks: Track[];
  playlists: Playlist[];
  collections: Collection[];
  /** Eight pads each. */
  banks: (number | null)[][];
}
export interface Action {
  slot: number;
  kind: string;
  value: number;
}
export interface KeyBinding {
  code: string;
  shift: boolean;
  ctrl?: boolean;
  alt?: boolean;
  action: Action;
}
export type MidiKind = 'note' | 'cc' | 'pitchBend';
/** One physical control: channel 0–15, note or CC number. */
export interface MidiKey {
  kind: MidiKind;
  channel: number;
  number: number;
}
export type MidiEncoding = 'offset64' | 'twosComplement' | 'signBit';
export type MidiMode =
  | { type: 'auto' }
  | { type: 'button' }
  | { type: 'absolute' }
  | { type: 'relative'; encoding: MidiEncoding };
/** Why a stored MIDI binding cannot act (crates/midi `Unavailable`, ADR-055). */
export type MidiUnavailableReason =
  | 'unknown_kind'
  | 'no_such_target'
  | 'value_not_taken'
  | 'value_not_finite'
  | 'unknown_command'
  | 'argument_does_not_fit'
  | 'unreadable';
/**
 * A stored MIDI binding (src-tauri `Binding`): a command id and its argument, or, when no
 * command fits what it was, `unavailable` with that old action kept as it was (ADR-055).
 */
export interface MidiBinding {
  device: string;
  status: number;
  channel: number;
  number: number;
  action?: string;
  argument?: CommandArguments;
  unavailable?: { reason: MidiUnavailableReason; was: unknown };
  lsb: number | null;
  mode: MidiMode;
  invert: boolean;
  scale: number | null;
  deadband: number | null;
  range: number | null;
  label: string | null;
  preset: string | null;
}
/** What one gesture on a controller was (crates/midi `Detected`). */
export interface MidiDetected {
  key: MidiKey;
  lsb: number | null;
  mode: MidiMode;
  bits: number;
  min: number;
  max: number;
  count: number;
  mirrors: MidiKey[];
}
export interface MidiSeen {
  key: MidiKey;
  lsb: number | null;
  mode: MidiMode | null;
  count: number;
  min: number;
  max: number;
  last: number;
  noisy: boolean;
}
export interface MidiPresetInfo {
  id: string;
  name: string;
  vendor: string;
  controls: number;
  mapped: number;
  notes: string[];
  /** What it brings to a set-up: `mixer` sends the grid's mixing to it. */
  provides?: string[];
}
export interface MidiPort {
  name: string;
  preset: MidiPresetInfo | null;
  /** curado drives it by itself as a grid: it is not chosen as the input. */
  grid?: boolean;
}
/** The grid controller curado drives next to the chosen input (docs/MIDI.md#grid-controllers). */
export interface GridStatus {
  enabled: boolean;
  port: string | null;
  name: string | null;
  page: string | null;
  pages: { id: string; title: string; color?: GridColor }[];
  /** A mixer is connected, so the grid leaves the mix to it. */
  mixer: boolean;
  error: string | null;
  /** The shown page's controls; empty while the grid is off. */
  pads?: GridPad[];
  shift?: string | null;
  delete?: string | null;
  click?: string | null;
  /** The modifiers held on the device now. */
  shiftHeld?: boolean;
  deleteHeld?: boolean;
  clickHeld?: boolean;
  /** Pads held down now. */
  heldPads?: string[];
  pageControls?: string[];
  /** Who draws the grid: curado itself, the nu9ve agent, nobody for a moment, or off. */
  owner?: 'off' | 'direct' | 'agent' | 'waiting';
  /** The agent's version while it has the grid open for curado. */
  agent?: string | null;
  /** The person's grid file in use; null means curado's own. */
  source?: string | null;
  /** The folder of the agent's maps, where the person's grid file goes. */
  mapFolder?: string | null;
}
export type GridColor =
  'red' | 'orange' | 'yellow' | 'green' | 'cyan' | 'blue' | 'purple' | 'pink' | 'white';
export interface GridLayer {
  kind: string;
  slot: number;
  value: number;
  color: GridColor | null;
  /** A relative move, a part of the travel, instead of setting the position. */
  step?: number | null;
  /** The step goes toward the pad's place, up or down. */
  toward?: boolean;
}
/** One control of the grid's shown page, on a 10 × 10 frame (pads are rows/columns 1–8). */
export interface GridPad {
  control: string;
  row: number;
  col: number;
  color: GridColor;
  idle: GridColor | null;
  kind: string;
  slot: number;
  value: number;
  position: number | null;
  shift: GridLayer | null;
  delete: GridLayer | null;
  click?: GridLayer | null;
}
export interface MidiState {
  connected: string | null;
  remembered: string | null;
  bindingsVersion: number;
  mapped: number;
  preset: MidiPresetInfo | null;
  learning: Action | null;
  learned: MidiDetected | null;
  detected: MidiDetected | null;
  baselineLeftMs: number | null;
  noisy: MidiKey[];
  lastMessage: string | null;
  error: string | null;
  dropped: number;
  tempoPickup?: [boolean, boolean];
  grid?: GridStatus;
  /** The class the chosen port is mapped by, without the agent (ADR-054). */
  class?: 'grid' | 'dj' | 'keys' | 'mixer' | 'generic' | null;
  classMapped?: number;
}
/** No controller: the state before the engine reports one. */
export const EMPTY_MIDI: MidiState = {
  connected: null,
  remembered: null,
  bindingsVersion: 0,
  mapped: 0,
  preset: null,
  learning: null,
  learned: null,
  detected: null,
  baselineLeftMs: null,
  noisy: [],
  lastMessage: null,
  error: null,
  dropped: 0,
};
export interface Slot {
  cue: boolean;
  trim: number;
  /** Bipolar: nothing at center, and a different effect on each side. */
  color: number;
  colorParam: number;
  /** 0 is off; then the order of COLOR_FX, from 1. */
  colorFx: number;
  brake: number;
  slip: boolean;
  reverse: boolean;
  rolling: boolean;
  /** A roll's release returns to where the track would be. */
  rollSlip: boolean;
  /** Where the track really is while a slip or a roll plays something else, in seconds. */
  real: number | null;
  id: number;
  position: number;
  duration: number;
  playing: boolean;
  looping: boolean;
  peak: number;
  gain: number;
  rate: number;
  outputBpm?: number | null;
  low: number;
  mid: number;
  high: number;
  filter: number;
  echo: number;
  highPass: number;
  echoBeats: number;
  cues: number[];
  /** Where a hot cue's loop ends, or 0 for a plain cue. */
  cueEnds: number[];
  loopIn: number;
  loopOut: number;
  loadTicket: number;
  stemMask?: number | null;
  music: MusicAnalysis;
  tuning: Tuning;
  quantize: boolean;
  sync: boolean;
  loopBeats: number;
  queued: boolean;
}
export interface BeatFxState {
  kind: number;
  on: boolean;
  beats: number;
  depth: number;
  bpm: number;
}
/** One of a channel's three effect slots (ADR-052). */
export interface FxSlotState {
  kind: number;
  on: boolean;
}
/** A channel's three slots and the depth and division they share. */
export interface FxSlotsState {
  slots: FxSlotState[];
  depth: number;
  beats: number;
}
export interface Audio {
  /** Channel A, channel B, master. */
  beatFx: BeatFxState[];
  /** Channel A's and B's effect slots. */
  fxSlots?: FxSlotsState[];
  /** What a held effect is doing on channel A, channel B and the master. */
  touchFx?: BeatFxState[];
  /** The kinds the touch voices play now, one bit per kind: A, B and master. */
  touchKinds?: number[];
  sampler: number;
  autoGain: boolean;
  crossfaderCurve: number;
  cueMaster: boolean;
  cueMix: number;
  cueLevel: number;
  slots: Slot[];
  peak: number;
  rms: number;
  waveform: number[];
  crossfader: number;
  master: number;
  streamError: boolean;
  callbacks: number;
  clipped: number;
  limited: number;
  limiterDb: number;
  masterDeck: number;
}
export interface Output {
  device: string;
  sampleRate: number;
  channels: number;
  bufferFrames: number | null;
  backend: string;
}
export interface QueueStatus {
  revision: number;
  busy: boolean;
  count: number;
  index: number;
  active: boolean;
  repeat: string;
  error: string | null;
}
export interface AppSnapshot {
  devices: DeviceInfo[];
  mode: 'player' | 'mix';
  tempoRanges?: [number, number];
  persistenceError: string | null;
  resumeNotice?: string | null;
  recovered?: { copy: string | null; kept: string } | null;
  queue: QueueStatus;
  audio: Audio | null;
  output: Output | null;
  error: string | null;
  midi: MidiState;
}
export interface RekordboxExportReport {
  saved: boolean;
  tracks: number;
  changed: number;
  hotCues: number;
  memoryCues: number;
  grids: number;
  playlists: number;
  relocated: number;
  onDevice: number;
  searchComplete: boolean;
}
export interface ImportReport {
  added: number;
  skipped: number;
  duplicates: number;
  relinked: number;
  errors: string[];
  cancelled: boolean;
}
export type LibraryEdit =
  | { kind: 'createPlaylist'; name: string }
  | { kind: 'renamePlaylist'; id: number; name: string }
  | { kind: 'deletePlaylist'; id: number }
  | { kind: 'reorderPlaylist'; playlist: number; expected: number[]; tracks: number[] }
  | { kind: 'addToPlaylist' | 'removeFromPlaylist'; playlist: number; track: number }
  | { kind: 'favorite'; track: number; value: boolean }
  | { kind: 'removeTrack'; track: number }
  | { kind: 'addTag' | 'removeTag'; track: number; tag: string }
  | { kind: 'saveCollection'; name: string; filter: CollectionFilter }
  | { kind: 'deleteCollection'; id: number }
  | { kind: 'saveBank'; index: number; tracks: (number | null)[] };
export const EMPTY_SLOT: Slot = {
  cue: false,
  trim: 1,
  color: 0,
  colorParam: 0.5,
  colorFx: 0,
  brake: 0,
  slip: false,
  reverse: false,
  rolling: false,
  rollSlip: true,
  real: null,
  loadTicket: 0,
  music: EMPTY_MUSIC,
  tuning: DEFAULT_TUNING,
  quantize: true,
  sync: false,
  loopBeats: 4,
  queued: false,
  id: 0,
  position: 0,
  duration: 0,
  playing: false,
  looping: false,
  peak: 0,
  gain: 0.8,
  rate: 1,
  low: 1,
  mid: 1,
  high: 1,
  filter: 1,
  echo: 0,
  highPass: 0,
  echoBeats: 0.5,
  cues: [0, 0, 0, 0, 0, 0, 0, 0],
  cueEnds: [0, 0, 0, 0, 0, 0, 0, 0],
  loopIn: 0,
  loopOut: 0,
};
export const time = (seconds: number) =>
  `${Math.floor(seconds / 60)
    .toString()
    .padStart(2, '0')}:${Math.floor(seconds % 60)
    .toString()
    .padStart(2, '0')}`;
/** Seconds remaining, shown as −mm:ss like a club deck. */
export const remaining = (slot: Pick<Slot, 'position' | 'duration'>) =>
  `−${time(Math.max(0, slot.duration - slot.position))}`;
export const deckName = (slot: number) => (slot < 2 ? (slot ? 'B' : 'A') : `S${slot - 1}`);
