import { useEffect, useRef, useState } from 'react';
import { agentList, agentStatus, agentStep, agentText, useAgentOffer } from '../lib/agent-offer';
import type { AgentPhase } from '../lib/agent-offer';
import { useDeckPlaying } from '../lib/bridge';
import { tr, useLanguage } from '../lib/language';

/** How it goes, said aloud as it changes. */
function AgentStatus({ phase }: { phase: AgentPhase }) {
  const status = agentStatus(phase);
  return (
    <p className={status?.error ? 'error-text' : 'agent-status'} role="status">
      {status?.text}
    </p>
  );
}

/**
 * «Funciones de la suite» (nu9ve-agent-v1 §3.2): shown once, until the person answers. Return activates
 * and Escape is «Ahora no». While `allowed` is false (another sheet is open, or music plays) it waits, and
 * hiding it answers nothing.
 */
export function AgentOfferSheet({ allowed }: { allowed: boolean }) {
  useLanguage();
  const { phase, presented, carriesAccount } = useAgentOffer();
  const [checked, setChecked] = useState(false);
  const main = useRef<HTMLButtonElement>(null);
  const section = useRef<HTMLElement>(null);
  const installing = phase.is === 'installing';
  const playing = useDeckPlaying();
  const wanted = allowed && presented && !playing;
  useEffect(() => {
    if (!wanted) return;
    let gone = false;
    // Another app may have installed the agent since launch.
    void agentStep('may_open').then((view) => {
      if (!gone) setChecked(view.presented);
    });
    return () => {
      gone = true;
      setChecked(false);
    };
  }, [wanted]);
  const open = wanted && checked;
  const answerable = ['unknown', 'offered', 'installing', 'failed'].includes(phase.is);
  // Focus stays in the sheet, also when the button that had it leaves or is disabled.
  useEffect(() => {
    if (open) (installing ? section.current : main.current)?.focus();
  }, [open, installing, answerable]);
  useEffect(() => {
    if (!open) return;
    const keys = (e: KeyboardEvent) => {
      e.stopPropagation();
      if (e.code === 'Escape' && !installing) void agentStep(answerable ? 'decline' : 'close');
      if (e.code !== 'Tab') return;
      const buttons = [...(section.current?.querySelectorAll('button:enabled') ?? [])];
      const at = buttons.indexOf(document.activeElement as Element) + (e.shiftKey ? -1 : 1);
      e.preventDefault();
      (buttons.at(at % (buttons.length || 1)) as HTMLElement | undefined)?.focus();
    };
    window.addEventListener('keydown', keys, true);
    return () => window.removeEventListener('keydown', keys, true);
  }, [open, installing, answerable]);
  if (!open) return null;
  return (
    <div className="modal-backdrop">
      <section
        ref={section}
        tabIndex={-1}
        className="modal agent-offer"
        role="dialog"
        aria-modal="true"
        aria-labelledby="agent-offer-title"
      >
        <div className="modal-header">
          <h2 id="agent-offer-title">{agentText('title')}</h2>
        </div>
        <div>
          <h3>{agentText('enablesTitle')}</h3>
          <ul>
            {agentList(carriesAccount).map((item) => (
              <li key={item}>{item}</li>
            ))}
          </ul>
        </div>
        <div>
          <h3>{agentText('installsTitle')}</h3>
          <p>{agentText('installs')}</p>
        </div>
        <div>
          <h3>{agentText('permissionsTitle')}</h3>
          <p>{agentText('permissions')}</p>
        </div>
        <AgentStatus phase={phase} />
        <div className="button-row">
          {answerable ? (
            <>
              <button disabled={installing} onClick={() => void agentStep('decline')}>
                {agentText('notNow')}
              </button>
              <button
                ref={main}
                className="primary"
                disabled={installing}
                onClick={() => void agentStep('activate')}
              >
                {agentText('activate')}
              </button>
            </>
          ) : (
            <button ref={main} className="primary" onClick={() => void agentStep('close')}>
              {agentText('close')}
            </button>
          )}
        </div>
      </section>
    </div>
  );
}

/**
 * The same offer in Settings → MIDI, where the agent matters, also after «Ahora no»; and §5's «Arrancar» and
 * «Actualizar». Opening it only looks. Nothing in a build that carries no agent.
 */
export function AgentOfferInline() {
  useLanguage();
  const { phase, updated, state } = useAgentOffer();
  // Said once: kept here while this view is open.
  const [news] = useState(updated);
  useEffect(() => {
    void agentStep('look');
    if (news) void agentStep('seen');
  }, [news]);
  if (phase.is === 'unknown') return null;
  const present = phase.is === 'present';
  const stopped = present && state === 'installed';
  const outdated = present && state === 'outdated';
  if (present && !news && !stopped && !outdated) return null;
  const offered = ['offered', 'installing', 'failed'].includes(phase.is);
  return (
    <>
      <h4>{agentText('title')}</h4>
      <div className="learn-box">
        {!present && phase.is !== 'activated' && (
          <small className="small-print">{agentText('short')}</small>
        )}
        {news && <small className="small-print">{agentText('updated', { version: news })}</small>}
        <AgentStatus phase={phase} />
        {stopped && (
          <>
            <small className="small-print">
              {tr(
                'El agente está instalado pero no corre.',
                'The agent is installed but not running.',
              )}
            </small>
            <button type="button" onClick={() => void agentStep('start')}>
              {tr('Arrancar', 'Start')}
            </button>
          </>
        )}
        {(offered || outdated) && (
          <button
            type="button"
            className="primary"
            disabled={phase.is === 'installing'}
            onClick={() => void agentStep('activate')}
          >
            {outdated ? tr('Actualizar', 'Update') : agentText('activate')}
          </button>
        )}
      </div>
    </>
  );
}
