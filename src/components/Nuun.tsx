import { useEffect, useState } from 'react';
import { call } from '../lib/bridge';
import { tr, useLanguage } from '../lib/language';
import { problem, selection, type Project, type Source, type Selection } from '../lib/nuun';

export function Nuun({ busy, add }: { busy: boolean; add: (value: Selection) => Promise<void> }) {
  useLanguage();
  const [projects, setProjects] = useState<Project[]>([]);
  const [project, setProject] = useState<Project>();
  const [tracks, setTracks] = useState<Source[]>([]);
  const [index, setIndex] = useState(0);
  const [refresh, setRefresh] = useState(0);
  const [loading, setLoading] = useState(true);
  const [failure, setFailure] = useState<unknown>(null);
  useEffect(() => {
    let live = true;
    setLoading(true);
    setFailure(null);
    setTracks([]);
    setIndex(0);
    async function read() {
      if (project) {
        const rows = await call<Source[]>('nuun_sources', { project });
        if (live) {
          setTracks(rows);
          setIndex(
            Math.max(
              0,
              rows.findIndex((t) => t.online),
            ),
          );
        }
      } else {
        const list = await call<Project[]>('nuun_projects');
        if (live) setProjects(list);
      }
    }
    void read()
      .catch((e) => {
        if (live) setFailure(e);
      })
      .finally(() => {
        if (live) setLoading(false);
      });
    return () => {
      live = false;
    };
  }, [project, refresh]);
  const row = tracks[index];
  const blocked = loading || busy;
  return (
    <div className="library-health nuun-picker" id="nuun-picker" aria-busy={blocked}>
      <select
        aria-label={tr('Proyecto de nüün', 'nüün project')}
        disabled={blocked}
        value={project?.id ?? ''}
        onChange={(e) => setProject(projects.find((p) => p.id === e.target.value))}
      >
        <option value="" disabled>
          {tr('Elige un proyecto', 'Choose a project')}
        </option>
        {projects.map((p) => (
          <option key={p.id} value={p.id}>
            {p.name}
          </option>
        ))}
      </select>
      {project && tracks.length > 0 && (
        <>
          <select
            aria-label={tr('Audio de nüün', 'nüün audio')}
            value={index}
            disabled={blocked}
            onChange={(e) => setIndex(Number(e.target.value))}
          >
            {tracks.map((track, i) => (
              <option key={i} value={i} disabled={!track.online}>
                {track.name}
                {!track.online && tr(' · no disponible', ' · unavailable')}
              </option>
            ))}
          </select>
          <button
            disabled={blocked || !row?.online}
            onClick={() => {
              setFailure(null);
              void add(selection(project, row)).catch(setFailure);
            }}
          >
            {tr('Añadir o reubicar', 'Add or relink')}
          </button>
        </>
      )}
      <button
        className="subtle"
        disabled={blocked}
        onClick={() => {
          setProjects([]);
          setProject(undefined);
          setRefresh((n) => n + 1);
        }}
      >
        {tr('Actualizar', 'Refresh')}
      </button>
      <small role="status">
        {loading
          ? tr('Consultando nüün…', 'Reading nüün…')
          : failure
            ? problem(failure)
            : !projects.length
              ? tr('Sin proyectos', 'No projects')
              : project && !tracks.length
                ? tr('Sin audio compatible', 'No supported audio')
                : tr('Solo se guarda la referencia local.', 'Only a local reference is saved.')}
      </small>
    </div>
  );
}
