/**
 * curado's commands as data, in the shape of `nu9ve-commands/1`
 * (vendor/nu9ve-core/contracts/nu9ve-commands-v1.md).
 *
 * Every action the engine or the interface takes (`Action.kind`) is one command with an id that
 * never changes. The deck, the sample slot or the beat FX unit is an argument, not part of the id
 * (ADR-045): `deck.play_pause` with `{deck: "b"}` is what Deck B's play key sends. Controller maps,
 * flows and an agent name these ids; the keys stay the interface's own.
 *
 * curado serves no engine methods, so no command has `run` or `mcp` yet: the catalog says what
 * exists, and `toAction` turns a command and its arguments into the action the app already sends.
 */
import { actionLabel } from './keyboard';
import { tr } from './language';
import type { Action } from './types';

export const COMMANDS_CONTRACT = 'nu9ve-commands/1';

/** What an action is aimed at: which deck, which sample pad, which beat FX unit, or nothing. */
export type Target = 'deck' | 'sample' | 'unit' | 'none';
type Group = 'deck' | 'loop' | 'mixer' | 'headphones' | 'fx' | 'sampler' | 'mix' | 'library';
interface Spec {
  id: string;
  group: Group;
  target: Target;
  /** The action carries a value that matters (a cue, a level, a length); otherwise it is 0. */
  value?: boolean;
  continuous?: boolean;
  /** Saved in the library without going through an undo: `act` (commands §1). */
  writes?: boolean;
}

const spec = (
  kind: string,
  id: string,
  group: Group,
  target: Target,
  extra: Omit<Spec, 'id' | 'group' | 'target'> = {},
): [string, Spec] => [kind, { id, group, target, ...extra }];
const V = { value: true };
const C = { value: true, continuous: true };

/** Every kind, once. The id on the right is forever: a new kind gets a new id, a gone one keeps its. */
export const COMMAND_SPECS: ReadonlyMap<string, Spec> = new Map([
  spec('toggle', 'deck.play_pause', 'deck', 'deck'),
  spec('play', 'deck.play', 'deck', 'deck'),
  spec('pause', 'deck.pause', 'deck', 'deck'),
  spec('seek', 'deck.seek', 'deck', 'deck', V),
  spec('nudge', 'deck.nudge', 'deck', 'deck', V),
  spec('cue', 'deck.hot_cue', 'deck', 'deck', V),
  spec('setCue', 'deck.save_hot_cue', 'deck', 'deck', { value: true, writes: true }),
  spec('clearCue', 'deck.delete_hot_cue', 'deck', 'deck', { value: true, writes: true }),
  spec('setLoopCue', 'deck.save_loop_cue', 'deck', 'deck', { value: true, writes: true }),
  spec('sync', 'deck.sync', 'deck', 'deck', V),
  spec('masterDeck', 'deck.make_master', 'deck', 'deck'),
  spec('keyLock', 'deck.key_lock', 'deck', 'deck', V),
  spec('keySync', 'deck.key_sync', 'deck', 'deck'),
  spec('tempo', 'deck.tempo', 'deck', 'deck', C),
  spec('rate', 'deck.speed', 'deck', 'deck', C),
  spec('transpose', 'deck.transpose', 'deck', 'deck', V),
  spec('transposeStep', 'deck.transpose_step', 'deck', 'deck', V),
  spec('slip', 'deck.slip', 'deck', 'deck', V),
  spec('reverse', 'deck.reverse', 'deck', 'deck', V),
  spec('brake', 'deck.brake', 'deck', 'deck', V),
  spec('beatJump', 'deck.beat_jump', 'deck', 'deck', V),
  spec('quantize', 'deck.quantize', 'deck', 'deck', V),
  spec('jog', 'deck.jog', 'deck', 'deck', C),
  spec('jogTouch', 'deck.platter_touch', 'deck', 'deck', V),
  spec('jogMove', 'deck.platter', 'deck', 'deck', C),
  spec('jogBend', 'deck.tempo_bend', 'deck', 'deck', C),
  spec('loop', 'loop.toggle', 'loop', 'deck'),
  spec('loopIn', 'loop.set_in', 'loop', 'deck'),
  spec('loopOut', 'loop.set_out', 'loop', 'deck'),
  spec('autoLoop', 'loop.auto', 'loop', 'deck'),
  spec('loopBeats', 'loop.beats', 'loop', 'deck', V),
  spec('toggleLoopBeats', 'loop.toggle_beats', 'loop', 'deck', V),
  spec('loopScale', 'loop.scale', 'loop', 'deck', V),
  spec('roll', 'loop.roll', 'loop', 'deck', V),
  spec('rollEnd', 'loop.roll_end', 'loop', 'deck'),
  spec('saveLoop', 'loop.save_to_library', 'loop', 'deck', { writes: true }),
  spec('gain', 'mixer.volume', 'mixer', 'deck', C),
  spec('trim', 'mixer.trim', 'mixer', 'deck', C),
  spec('high', 'mixer.eq_high', 'mixer', 'deck', C),
  spec('mid', 'mixer.eq_mid', 'mixer', 'deck', C),
  spec('low', 'mixer.eq_low', 'mixer', 'deck', C),
  spec('filter', 'mixer.filter_lp', 'mixer', 'deck', C),
  spec('highPass', 'mixer.filter_hp', 'mixer', 'deck', C),
  spec('echo', 'mixer.echo', 'mixer', 'deck', C),
  spec('echoBeats', 'mixer.echo_beats', 'mixer', 'deck', V),
  spec('crossfader', 'mixer.crossfader', 'mixer', 'none', C),
  spec('crossfaderCurve', 'mixer.crossfader_curve', 'mixer', 'none', V),
  spec('master', 'mixer.master', 'mixer', 'none', C),
  spec('autoGain', 'mixer.auto_gain', 'mixer', 'none', V),
  spec('panic', 'mixer.mute_all', 'mixer', 'none'),
  spec('channelCue', 'headphones.cue', 'headphones', 'deck', V),
  spec('masterCue', 'headphones.master', 'headphones', 'none', V),
  spec('cueMix', 'headphones.mix', 'headphones', 'none', C),
  spec('cueLevel', 'headphones.level', 'headphones', 'none', C),
  spec('color', 'fx.color', 'fx', 'deck', C),
  spec('colorFx', 'fx.color_kind', 'fx', 'deck', V),
  spec('colorParam', 'fx.color_param', 'fx', 'deck', C),
  spec('releaseFx', 'fx.release', 'fx', 'deck', V),
  spec('releaseEnd', 'fx.release_end', 'fx', 'deck'),
  spec('beatFx', 'fx.beat_kind', 'fx', 'unit', V),
  spec('beatFxOn', 'fx.beat_on', 'fx', 'unit', V),
  spec('beatFxBeats', 'fx.beat_division', 'fx', 'unit', V),
  spec('beatFxDepth', 'fx.beat_depth', 'fx', 'unit', C),
  spec('beatFxBpm', 'fx.beat_tempo', 'fx', 'unit', V),
  spec('trigger', 'sampler.trigger', 'sampler', 'sample'),
  spec('sampler', 'sampler.level', 'sampler', 'none', C),
  spec('bankMove', 'sampler.bank', 'sampler', 'none', V),
  spec('toggleBoth', 'mix.play_pause', 'mix', 'none'),
  spec('playBoth', 'mix.play', 'mix', 'none'),
  spec('pauseBoth', 'mix.pause', 'mix', 'none'),
  spec('cueBoth', 'mix.hot_cue', 'mix', 'none', V),
  spec('listMove', 'library.move', 'library', 'none', V),
  spec('listLoad', 'library.load', 'library', 'deck'),
]);

const DECKS = ['a', 'b'] as const;
const UNITS = ['a', 'b', 'master'] as const;
/** Sample pads 1–8 are slots 2–9. */
const SAMPLES = 8;

export type CommandArguments = {
  deck?: (typeof DECKS)[number];
  unit?: (typeof UNITS)[number];
  sample?: number;
  value?: number;
};

/** The command an action is, with its arguments; `null` for a kind curado does not know. */
export function toCommand(action: Action): { id: string; arguments: CommandArguments } | null {
  const s = COMMAND_SPECS.get(action.kind);
  if (!s) return null;
  const args: CommandArguments = {};
  if (s.target === 'deck') {
    if (action.slot > 1) return null;
    args.deck = DECKS[action.slot];
  } else if (s.target === 'unit') {
    if (action.slot > 2) return null;
    args.unit = UNITS[action.slot];
  } else if (s.target === 'sample') {
    if (action.slot < 2 || action.slot > SAMPLES + 1) return null;
    args.sample = action.slot - 1;
  }
  if (s.value) args.value = action.value;
  return { id: s.id, arguments: args };
}

const BY_ID = new Map([...COMMAND_SPECS].map(([kind, s]) => [s.id, { kind, ...s }]));

/** The action a command and its arguments send; `null` when the arguments do not fit it. */
export function toAction(id: string, args: CommandArguments = {}): Action | null {
  const s = BY_ID.get(id);
  if (!s) return null;
  // A target-less action ignores its slot in the engine: it goes on 0.
  let slot = 0;
  if (s.target === 'deck') {
    slot = DECKS.indexOf(args.deck as never);
    if (slot < 0) return null;
  } else if (s.target === 'unit') {
    slot = UNITS.indexOf(args.unit as never);
    if (slot < 0) return null;
  } else if (s.target === 'sample') {
    const n = args.sample;
    if (!Number.isInteger(n) || (n as number) < 1 || (n as number) > SAMPLES) return null;
    slot = (n as number) + 1;
  }
  const value = s.value ? args.value : 0;
  if (typeof value !== 'number' || !Number.isFinite(value)) return null;
  return { slot, kind: s.kind, value };
}

function groupTitle(group: Group) {
  return {
    deck: tr('Deck', 'Deck'),
    loop: tr('Loops', 'Loops'),
    mixer: tr('Mezclador', 'Mixer'),
    headphones: tr('Audífonos', 'Headphones'),
    fx: tr('Efectos', 'Effects'),
    sampler: tr('Sampler', 'Sampler'),
    mix: tr('Los dos decks', 'Both decks'),
    library: tr('Biblioteca', 'Library'),
  }[group];
}

function inputSchema(s: Spec) {
  const properties: Record<string, unknown> = {};
  const required: string[] = [];
  if (s.target === 'deck') properties.deck = { enum: [...DECKS] };
  if (s.target === 'unit') properties.unit = { enum: [...UNITS] };
  if (s.target === 'sample') properties.sample = { type: 'integer', minimum: 1, maximum: SAMPLES };
  if (s.target !== 'none') required.push(s.target);
  if (s.value) {
    properties.value = { type: 'number' };
    required.push('value');
  }
  return { type: 'object', properties, required, additionalProperties: false };
}

export interface Command {
  id: string;
  title: string;
  group: string;
  kind: 'trigger' | 'continuous';
  level: 'show' | 'act';
  input_schema: ReturnType<typeof inputSchema>;
}

/** Changes whenever the catalog does: a short hash of its commands. */
function revision(commands: Command[]) {
  let hash = 0x811c9dc5;
  for (const c of JSON.stringify(commands)) {
    hash ^= c.codePointAt(0) ?? 0;
    hash = Math.imul(hash, 0x01000193) >>> 0;
  }
  return hash.toString(16).padStart(8, '0');
}

/**
 * The data of a `commands` reply (§2), in the interface's language. Playing and mixing change
 * neither the library nor a document and the same command undoes them, so they are `show`; what
 * saves into the library without an undo is `act` (commands §1).
 */
export function commandsCatalog() {
  const commands: Command[] = [...COMMAND_SPECS].map(([kind, s]) => ({
    id: s.id,
    title: actionLabel(kind),
    group: groupTitle(s.group),
    kind: s.continuous ? 'continuous' : 'trigger',
    level: s.writes ? 'act' : 'show',
    input_schema: inputSchema(s),
  }));
  return { contract: COMMANDS_CONTRACT, revision: revision(commands), commands };
}

// ------------------------------------------------------------------------------- the client check

const ID = /^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)+$/;
const METHOD = /^[a-z][a-z0-9_]{0,63}$/;
const EXTENSION_ORIGIN = /^extension:[a-z0-9][a-z0-9.-]{0,63}$/;
const KINDS = ['trigger', 'continuous', 'gesture'];
const LEVELS = ['read', 'show', 'edit', 'act'];
const REQUIRED = ['id', 'title', 'group', 'kind', 'level'];
const OPTIONAL: [string, 'boolean' | 'string' | 'object' | 'array'][] = [
  ['irreversible', 'boolean'],
  ['short', 'string'],
  ['keys', 'string'],
  ['input_schema', 'object'],
  ['output_schema', 'object'],
  ['arguments', 'array'],
  ['long', 'boolean'],
  ['run', 'object'],
  ['mcp', 'boolean'],
  ['origin', 'string'],
];
type Json = Record<string, unknown>;
const isObject = (v: unknown): v is Json =>
  typeof v === 'object' && v !== null && !Array.isArray(v);
const typeOk = (v: unknown, t: string) =>
  t === 'object' ? isObject(v) : t === 'array' ? Array.isArray(v) : typeof v === t;
/** Python's len(): code points. */
const length = (s: string) => [...s].length;
const textOk = (v: unknown, longest: number) =>
  typeof v === 'string' &&
  length(v) >= 1 &&
  length(v) <= longest &&
  ![...v].some((c) => {
    const n = c.codePointAt(0) ?? 0;
    return n < 0x20 || (n >= 0x7f && n < 0xa0);
  });

function commandProblem(c: unknown, seen: Set<string>): string | null {
  if (!isObject(c)) return 'wrong_type';
  for (const name of REQUIRED) {
    if (!(name in c)) return 'missing_field';
    if (typeof c[name] !== 'string') return 'wrong_type';
  }
  for (const [name, type] of OPTIONAL) if (name in c && !typeOk(c[name], type)) return 'wrong_type';
  const id = c.id as string;
  if (length(id) > 64 || !ID.test(id)) return 'bad_id';
  if (seen.has(id)) return 'duplicate_id';
  if (!textOk(c.title, 120)) return 'bad_title';
  if (!textOk(c.group, 64)) return 'bad_group';
  if (!KINDS.includes(c.kind as string)) return 'bad_kind';
  if (!LEVELS.includes(c.level as string)) return 'bad_level';
  if ('short' in c && !textOk(c.short, 24)) return 'bad_short';
  for (const name of ['input_schema', 'output_schema'])
    if (name in c && (c[name] as Json).type !== 'object') return 'bad_schema';
  if ('arguments' in c) {
    const list = c.arguments as unknown[];
    if (
      list.length > 128 ||
      !list.every(
        (a) => isObject(a) && typeof a.value === 'string' && a.value !== '' && textOk(a.title, 120),
      )
    )
      return 'bad_arguments';
  }
  if ('run' in c) {
    const method = (c.run as Json).method;
    if (typeof method !== 'string' || !METHOD.test(method)) return 'bad_run';
  }
  if ('origin' in c && c.origin !== 'app' && !EXTENSION_ORIGIN.test(c.origin as string))
    return 'bad_origin';
  if (c.kind === 'gesture' && ('run' in c || c.mcp)) return 'gesture_runs';
  if (c.mcp && !('run' in c)) return 'mcp_without_run';
  if (c.irreversible && c.level !== 'act') return 'irreversible_not_act';
  return null;
}

/** §2: `null` when the text of a `commands` reply's data is valid, else its first problem's code. */
export function catalogProblem(text: string): string | null {
  if (new TextEncoder().encode(text).length > 512 * 1024) return 'too_large';
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return 'not_json';
  }
  if (!isObject(value)) return 'not_object';
  for (const [name, type] of [
    ['contract', 'string'],
    ['revision', 'string'],
    ['commands', 'array'],
  ] as const) {
    if (!(name in value)) return 'missing_field';
    if (!typeOk(value[name], type)) return 'wrong_type';
  }
  if (value.contract !== COMMANDS_CONTRACT) return 'unknown_contract';
  if (!textOk(value.revision, 64)) return 'bad_revision';
  const commands = value.commands as unknown[];
  if (commands.length > 1000) return 'too_many';
  const seen = new Set<string>();
  for (const c of commands) {
    const problem = commandProblem(c, seen);
    if (problem) return problem;
    seen.add((c as Json).id as string);
  }
  const names = commands
    .filter((c) => (c as Json).mcp)
    .map((c) => ((c as Json).id as string).replaceAll('.', '_'));
  if (new Set(names).size !== names.length) return 'name_collision';
  return null;
}
