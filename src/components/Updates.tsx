import { useEffect, useState } from 'react';
import { native, useDeckPlaying } from '../lib/bridge';
import { tr, useLanguage } from '../lib/language';
import { updatesNotice, updatesStep, useUpdates, type UpdatesStep } from '../lib/updates';

/**
 * A newer version, or how a check the person asked for ended. It stops nothing. One that comes by itself waits
 * for silence to appear, so the layout never moves in the middle of a mix; once there, it stays.
 */
export function UpdatesNotice({ onError }: { onError: (e: unknown) => void }) {
  useLanguage();
  const notice = updatesNotice(useUpdates());
  const playing = useDeckPlaying();
  const wanted = notice !== null;
  const now = wanted && (notice.asked || !playing);
  const [shown, setShown] = useState(false);
  useEffect(() => {
    if (!wanted) setShown(false);
    else if (now) setShown(true);
  }, [wanted, now]);
  if (!notice || !(now || shown)) return null;
  const answer = (step: UpdatesStep) => () => void updatesStep(step).catch(onError);
  return (
    <div className="notice updates-notice" role="status">
      <span>{notice.text}</span>
      {notice.offers ? (
        <>
          <button onClick={answer('download')}>{tr('Descargar…', 'Download…')}</button>
          <button onClick={answer('later')}>{tr('Después', 'Later')}</button>
          <button onClick={answer('skip')}>{tr('Omitir esta versión', 'Skip this version')}</button>
        </>
      ) : (
        <button onClick={answer('close')}>{tr('Cerrar', 'Dismiss')}</button>
      )}
    </div>
  );
}

/** Settings → Avisos: whether curado asks alone, and asking now. */
export function UpdatesSettings({ onError }: { onError: (e: unknown) => void }) {
  useLanguage();
  const view = useUpdates();
  if (!native) return null;
  const notice = updatesNotice(view);
  const step = (next: UpdatesStep) => void updatesStep(next).catch(onError);
  return (
    <div className="settings-body">
      <h3>{tr('versiones nuevas', 'newer versions')}</h3>
      <p className="small-print">
        {tr(
          `Tienes la ${view.installed}. curado pregunta a GitHub una vez al día, sin enviar nada tuyo, y nunca descarga ni instala por su cuenta.`,
          `You have ${view.installed}. curado asks GitHub once a day, sends nothing about you, and never downloads or installs by itself.`,
        )}
      </p>
      <label className="settings-check">
        <input
          type="checkbox"
          checked={view.automatic}
          onChange={(e) => step(e.target.checked ? 'ask_alone' : 'never_ask_alone')}
        />
        {tr('Buscar versiones nuevas automáticamente', 'Check for newer versions automatically')}
      </label>
      <div className="settings-row">
        <button disabled={view.checking} onClick={() => step('check')}>
          {tr('Buscar actualizaciones…', 'Check for updates…')}
        </button>
        {notice?.offers && (
          <button onClick={() => step('download')}>{tr('Descargar…', 'Download…')}</button>
        )}
      </div>
      <p className="small-print" role="status">
        {notice?.text}
      </p>
    </div>
  );
}
