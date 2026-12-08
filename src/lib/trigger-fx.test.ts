import { expect, test } from 'bun:test';
import { createTrigger, triggerDepth } from './trigger-fx';

const setup = () => {
  const sent: [string, number][] = [];
  return {
    sent,
    trigger: createTrigger(),
    send: (kind: string, value: number) => sent.push([kind, value]),
  };
};

test('pressing harder means more, from a level that is already audible', () => {
  expect(triggerDepth(0)).toBe(0.35);
  expect(triggerDepth(1)).toBe(1);
  expect(triggerDepth(5)).toBe(1);
});

test('holding runs it on the touch unit and letting go ends only that kind', () => {
  const { sent, trigger, send } = setup();
  trigger.press(3, false, false, send);
  expect(sent).toEqual([
    ['fxTouch', 3],
    ['fxTouchDepth', 0.35],
  ]);
  sent.length = 0;
  trigger.lift(3, send);
  expect(sent).toEqual([['fxTouchEnd', 4]]);
  expect(trigger.holds(3)).toBe(false);
});

test('it never sends a Beat FX unit command', () => {
  const { sent, trigger, send } = setup();
  trigger.press(3, false, false, send);
  trigger.press(4, false, true, send);
  trigger.lift(4, send);
  trigger.press(5, true, false, send);
  trigger.press(5, false, true, send);
  expect(sent.every(([kind]) => kind.startsWith('fxTouch'))).toBe(true);
});

test('Shift keeps it until pressed again', () => {
  const { sent, trigger, send } = setup();
  trigger.press(3, true, false, send);
  trigger.lift(3, send);
  expect(trigger.latched(3)).toBe(true);
  sent.length = 0;
  trigger.press(3, false, true, send);
  expect(sent).toEqual([['fxTouchEnd', 4]]);
  expect(trigger.holds(3)).toBe(false);
});

test('two pads held at once both play, and each lift ends its own', () => {
  const { sent, trigger, send } = setup();
  trigger.press(3, false, false, send);
  trigger.press(4, false, true, send);
  expect(trigger.holds(3) && trigger.holds(4)).toBe(true);
  sent.length = 0;
  trigger.lift(3, send);
  expect(sent).toEqual([['fxTouchEnd', 4]]);
  expect(trigger.holds(4)).toBe(true);
  trigger.lift(4, send);
  expect(sent).toEqual([
    ['fxTouchEnd', 4],
    ['fxTouchEnd', 5],
  ]);
});
