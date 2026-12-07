import { afterEach, describe, expect, test } from 'bun:test';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { join } from 'node:path';
import examples from '../../vendor/nu9ve-core/data/commands-examples-v1.json';
import ddjSb from '../../crates/midi/presets/pioneer-ddj-sb.json';
import { COMMAND_SPECS, catalogProblem, commandsCatalog, toAction, toCommand } from './commands';
import { DEFAULT_KEYS, LOCAL_KINDS } from './keyboard';
import { setLanguage } from './language';
import { learnTargets } from './midi';
import { MIXER_TARGETS } from './mixer-keys';
import type { Action } from './types';

const ROOT = join(import.meta.dir, '..', '..');

afterEach(() => setLanguage('es'));

describe('commands (nu9ve-commands-v1)', () => {
  test('every valid example is valid', () => {
    expect(examples.valid.length).toBeGreaterThan(0);
    for (const { name, text } of examples.valid) expect(catalogProblem(text), name).toBeNull();
  });
  test('every invalid example is refused for its own reason', () => {
    expect(examples.invalid.length).toBe(26);
    for (const { name, text, problem } of examples.invalid)
      expect(catalogProblem(text), name).toBe(problem);
  });

  test("curado's catalog is valid in both languages, and its revision follows the titles", () => {
    const revisions = (['es', 'en'] as const).map((language) => {
      setLanguage(language);
      const catalog = commandsCatalog();
      expect(catalogProblem(JSON.stringify(catalog))).toBeNull();
      expect(catalog.commands.length).toBe(COMMAND_SPECS.size);
      return catalog.revision;
    });
    expect(revisions[0]).not.toBe(revisions[1]);
  });

  test('the reference validator accepts it too', () => {
    const script = join(ROOT, 'vendor/nu9ve-core/scripts/commands-examples.py');
    const file = join(ROOT, 'target', 'curado-commands.json');
    mkdirSync(join(ROOT, 'target'), { recursive: true });
    writeFileSync(file, JSON.stringify(commandsCatalog()));
    const run = spawnSync('python3', ['-I', script, '--validate', file], { encoding: 'utf8' });
    expect(run.stderr + run.stdout, 'commands-examples.py --validate').toContain(
      '"surface_catalog"',
    );
    expect(run.status).toBe(0);
  });

  test('ids are the agreed shape: a domain, then the action; the deck is never in the id', () => {
    for (const [kind, s] of COMMAND_SPECS) {
      expect(s.id, kind).toMatch(/^(deck|loop|mixer|headphones|fx|sampler|mix|library)\.[a-z_]+$/);
      expect(s.id, kind).not.toMatch(/(^|[._])(a|b|deck_a|deck_b)($|[._])/);
    }
  });

  test('only what saves into the library without an undo is act', () => {
    const act = commandsCatalog()
      .commands.filter((c) => c.level === 'act')
      .map((c) => c.id);
    expect(act.sort()).toEqual([
      'deck.delete_hot_cue',
      'deck.save_hot_cue',
      'deck.save_loop_cue',
      'loop.save_to_library',
    ]);
  });

  test('every kind the engine validates has a command', () => {
    const engine = readFileSync(join(ROOT, 'crates/audio-engine/src/lib.rs'), 'utf8');
    const validate = engine.slice(
      engine.indexOf('pub fn validate(&self) -> Result<Control, String>'),
      engine.indexOf('fn apply_action('),
    );
    const kinds = [...validate.matchAll(/^\s*"([a-zA-Z]+)"\s+(?:if\b|=>)/gm)].map((m) => m[1]);
    expect(kinds.length).toBeGreaterThan(60);
    for (const kind of kinds) expect(COMMAND_SPECS.has(kind), kind).toBe(true);
    for (const kind of LOCAL_KINDS) expect(COMMAND_SPECS.has(kind), kind).toBe(true);
  });

  test('every action the app sends goes to a command and back unchanged', () => {
    const actions: Action[] = [
      ...DEFAULT_KEYS.map((binding) => binding.action),
      ...learnTargets(),
      ...MIXER_TARGETS.flatMap((target) =>
        target.type === 'value' ? [{ slot: target.slot, kind: target.kind, value: 0.5 }] : [],
      ),
      ...ddjSb.init,
      ...ddjSb.mappings.map((mapping) => mapping.action),
    ];
    expect(actions.length).toBeGreaterThan(300);
    for (const action of actions) {
      const command = toCommand(action);
      expect(command, JSON.stringify(action)).not.toBeNull();
      // The engine ignores the slot of an action without a target (the sampler level comes on 0
      // from the keys and on 2 from learning), so the command does not carry it.
      const global = COMMAND_SPECS.get(action.kind)!.target === 'none';
      expect(toAction(command!.id, command!.arguments), command!.id).toEqual(
        global ? { ...action, slot: 0 } : action,
      );
    }
  });

  test('the deck is an argument', () => {
    expect(toCommand({ slot: 1, kind: 'toggle', value: 0 })).toEqual({
      id: 'deck.play_pause',
      arguments: { deck: 'b' },
    });
    expect(toCommand({ slot: 0, kind: 'cue', value: 3 })).toEqual({
      id: 'deck.hot_cue',
      arguments: { deck: 'a', value: 3 },
    });
    expect(toAction('sampler.trigger', { sample: 8 })).toEqual({
      slot: 9,
      kind: 'trigger',
      value: 0,
    });
    expect(toAction('fx.beat_on', { unit: 'master', value: 1 })).toEqual({
      slot: 2,
      kind: 'beatFxOn',
      value: 1,
    });
    expect(toAction('mixer.crossfader', { value: 0.5 })).toEqual({
      slot: 0,
      kind: 'crossfader',
      value: 0.5,
    });
  });

  test('arguments that do not fit are refused', () => {
    expect(toAction('deck.play_pause', {})).toBeNull();
    expect(toAction('deck.play_pause', { deck: 'c' as never })).toBeNull();
    expect(toAction('deck.hot_cue', { deck: 'a' })).toBeNull();
    expect(toAction('sampler.trigger', { sample: 0 })).toBeNull();
    expect(toAction('sampler.trigger', { sample: 9 })).toBeNull();
    expect(toAction('nothing.here')).toBeNull();
    expect(toCommand({ slot: 3, kind: 'toggle', value: 0 })).toBeNull();
    expect(toCommand({ slot: 0, kind: 'unknownKind', value: 0 })).toBeNull();
  });
});
