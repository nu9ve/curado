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

test('holding runs it on the touch unit and letting go ends it, with nothing to give back', () => {
  const { sent, trigger, send } = setup();
  trigger.press(3, false, false, send);
  expect(sent).toEqual([
    ['fxTouch', 3],
    ['fxTouchDepth', 0.35],
  ]);
  sent.length = 0;
  trigger.lift(3, send);
  expect(sent).toEqual([['fxTouchEnd', 0]]);
  expect(trigger.active()).toBeNull();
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
  expect(trigger.active()).toBe(3);
  sent.length = 0;
  trigger.press(3, false, true, send);
  expect(sent).toEqual([['fxTouchEnd', 0]]);
  expect(trigger.active()).toBeNull();
});

test('a second pad while one is held takes over, and lifting the first does not end it', () => {
  const { sent, trigger, send } = setup();
  trigger.press(3, false, false, send);
  trigger.press(4, false, true, send);
  sent.length = 0;
  trigger.lift(3, send);
  expect(sent).toEqual([]);
  trigger.lift(4, send);
  expect(sent).toEqual([['fxTouchEnd', 0]]);
});
