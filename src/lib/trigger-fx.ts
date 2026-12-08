/**
 * Trigger FX: a Beat FX for as long as a pad is held, harder meaning more, and unlike Release FX
 * the track carries on. Shift keeps it on. It plays on the channel's touch unit (ADR-052), so the
 * channel's Beat FX and its three slots stay exactly as they were, with nothing to give back.
 */
type Send = (kind: string, value: number) => void;
const LOWEST = 0.35;
export const triggerDepth = (level: number) =>
  Math.round((LOWEST + (1 - LOWEST) * Math.max(0, Math.min(1, level))) * 1000) / 1000;

export function createTrigger() {
  // Several kinds may be held at once: each plays on its own touch voice (ADR-052).
  const held = new Map<number, boolean>();
  const finish = (kind: number, send: Send) => {
    held.delete(kind);
    send('fxTouchEnd', kind + 1);
  };
  return {
    /** Whether this kind was pressed here and not yet lifted or toggled off. */
    holds: (kind: number) => held.has(kind),
    latched: (kind: number) => held.get(kind) === true,
    /** `touching` is whether the engine reports this kind playing now. */
    press(kind: number, latch: boolean, touching: boolean, send: Send) {
      if (held.get(kind) === true && touching) {
        finish(kind, send);
        return;
      }
      held.set(kind, latch);
      send('fxTouch', kind);
      send('fxTouchDepth', triggerDepth(0));
    },
    lift(kind: number, send: Send) {
      if (held.get(kind) === false) finish(kind, send);
    },
  };
}
export const DECK_TRIGGERS = [createTrigger(), createTrigger()];
