import { describe, expect, test } from 'bun:test';
import before from '../../crates/midi/tests/stored-bindings/before.json';
import after from '../../crates/midi/tests/stored-bindings/after.json';
import { COMMAND_SPECS, bindingAction, bindingCommand } from './commands';
import { bindingLabel, bindingTarget, learnCommand, learnTargets } from './midi';
import type { Action, MidiBinding } from './types';

// The same files the Rust test reads (src-tauri `midi::tests`): what a person's `midi` setting
// held before ADR-055, and what curado makes of it, mapping by mapping.
const old = before as unknown as (Omit<MidiBinding, 'action'> & { action: Action })[];
const migrated = after as unknown as MidiBinding[];

describe('stored MIDI bindings in command ids (ADR-055)', () => {
  test('every old mapping becomes what Rust made of it', () => {
    expect(migrated.length).toBe(old.length);
    old.forEach((was, i) => {
      const now = migrated[i];
      const command = bindingCommand(was.action);
      if ('unavailable' in command) {
        expect(now.unavailable, `mapping ${i}`).toEqual({
          reason: command.unavailable,
          was: was.action,
        });
        expect(now.action, `mapping ${i}`).toBeUndefined();
      } else {
        expect({ action: now.action, argument: now.argument }, `mapping ${i}`).toEqual(command);
        expect(now.unavailable, `mapping ${i}`).toBeUndefined();
      }
      const { action: _a, ...rest } = was;
      const { action: _b, argument: _c, unavailable: _d, ...kept } = now;
      expect(kept, `mapping ${i}`).toEqual(rest);
    });
  });

  test('a converted mapping sends what the old one sent', () => {
    let converted = 0;
    old.forEach((was, i) => {
      const action = bindingTarget(migrated[i]);
      if (!action) return;
      converted++;
      // A target-less action goes on slot 0, whose slot the engine ignores (ADR-045).
      const none = COMMAND_SPECS.get(was.action.kind)?.target === 'none';
      expect(action, `mapping ${i}`).toEqual({ ...was.action, slot: none ? 0 : was.action.slot });
    });
    expect(converted).toBe(old.length - 5);
  });

  test('the DDJ-SB as a library stored it converts whole', () => {
    const ddj = migrated.filter((b) => b.preset === 'pioneer-ddj-sb');
    expect(ddj.length).toBe(95);
    expect(ddj.every((b) => !b.unavailable && bindingTarget(b))).toBe(true);
  });

  test('an unavailable mapping says why', () => {
    const kept = migrated.filter((b) => b.unavailable);
    expect(kept.map((b) => b.unavailable?.reason)).toEqual([
      'unknown_kind',
      'no_such_target',
      'no_such_target',
      'value_not_taken',
      'unreadable',
    ]);
    for (const b of kept) expect(bindingLabel(b)).toStartWith('No disponible: ');
  });

  test('every learn target is learned as a command that sends it back', () => {
    for (const target of learnTargets()) {
      const { command } = learnCommand(target);
      const none = COMMAND_SPECS.get(target.kind)?.target === 'none';
      expect(command && bindingAction(command.action, command.argument)).toEqual({
        ...target,
        slot: none ? 0 : target.slot,
      });
    }
    expect(learnCommand(null)).toEqual({ command: null });
    expect(() => learnCommand({ slot: 0, kind: 'warp', value: 0 })).toThrow();
  });

  test('an argument the command does not take is refused, as in Rust', () => {
    expect(bindingAction('deck.play_pause', { deck: 'a', value: 1 })).toBeNull();
    expect(bindingAction('mixer.crossfader', { deck: 'a', value: 0 })).toBeNull();
    expect(bindingAction('deck.speed', { deck: 'b' })).toEqual({ slot: 1, kind: 'rate', value: 0 });
    expect(bindingAction('deck.speed', { deck: 'b', value: 1 })).toEqual({
      slot: 1,
      kind: 'rate',
      value: 1,
    });
  });
});
