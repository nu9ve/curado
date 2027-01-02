import { call } from '../lib/bridge';
import { tr, useLanguage } from '../lib/language';
import type { Slot } from '../lib/types';

export function LiveStems({
  slots,
  onError,
}: {
  slots: Slot[];
  onError: (error: unknown) => void;
}) {
  useLanguage();
  if (!slots.some((slot) => slot.stemMask != null)) return null;
  const parts = [
    tr('Batería', 'Drums'),
    tr('Bajo', 'Bass'),
    tr('Otros', 'Other'),
    tr('Voz', 'Vocals'),
  ];
  return (
    <div className="live-stems">
      {slots.map(({ stemMask, loadTicket }, index) => {
        if (stemMask == null) return null;
        const deck = index ? 'B' : 'A';
        const change = (part: number | null) =>
          void call('set_stem_mask', { slot: index, ticket: loadTicket, part }).catch(onError);
        return (
          <div key={index} role="group" aria-label={'Stems · ' + deck}>
            <b>{deck}</b>
            {parts.map((label, i) => (
              <button key={i} aria-pressed={!!(stemMask & (1 << i))} onClick={() => change(i)}>
                {label}
              </button>
            ))}
            <button disabled={stemMask === 15} onClick={() => change(null)}>
              Original
            </button>
          </div>
        );
      })}
    </div>
  );
}
