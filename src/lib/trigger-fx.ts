/**
 * Trigger FX: a Beat FX for as long as a pad is held, harder meaning more, and unlike Release FX
 * the track carries on. Shift keeps it on. It plays on the channel's touch unit (ADR-051), so the
 * channel's Beat FX and its three slots stay exactly as they were, with nothing to give back.
 */
type Send = (kind: string, value: number) => void;
const LOWEST = 0.35;
export const triggerDepth = (level: number) =>
  Math.round((LOWEST + (1 - LOWEST) * Math.max(0, Math.min(1, level))) * 1000) / 1000;

export function createTrigger() {
  let active: number | null = null;
  let latched = false;
  const finish = (send: Send) => {
    active = null;
    latched = false;
    send('fxTouchEnd', 0);
  };
  return {
    active: () => active,
    latched: () => latched,
    /** `touching` is whether the engine reports the touch unit on now. */
    press(kind: number, latch: boolean, touching: boolean, send: Send) {
      if (active === kind && latched && touching) {
        finish(send);
        return;
      }
      active = kind;
      latched = latch;
      send('fxTouch', kind);
      send('fxTouchDepth', triggerDepth(0));
    },
    lift(kind: number, send: Send) {
      if (active === kind && !latched) finish(send);
    },
  };
}
export const DECK_TRIGGERS = [createTrigger(), createTrigger()];
