import { tr } from './language';

export type Project = { id: string; name: string };
export type Source = { id: string; revision: string; name: string; online: boolean };
export type Selection = { project: Project; asset: string; revision: string };
export type Addition = { id: number; outcome: 'existing' | 'relinked' | 'added' };

export function selection(project: Project, row: Source): Selection {
  return { project: { id: project.id, name: project.name }, asset: row.id, revision: row.revision };
}

export function problem(error: unknown) {
  switch (String(error)) {
    case 'nuun_unavailable':
      return tr(
        'nüün no está disponible. Puedes seguir usando Importar música.',
        'nüün is unavailable. You can still use Import music.',
      );
    case 'nuun_offline':
      return tr(
        'Conecta el disco y actualiza la lista.',
        'Connect the drive and refresh the list.',
      );
    case 'nuun_ambiguous':
      return tr(
        'Hay varias copias o falta comprobar la anterior. Revisa la pista en la biblioteca.',
        'Multiple copies or an unverified previous entry. Check the track in your library.',
      );
    case 'nuun_changed':
      return tr(
        'Cambió el archivo o su revisión. Actualiza la lista.',
        'The file or revision changed. Refresh the list.',
      );
    case 'nuun_invalid':
      return tr(
        'No se pudo verificar el catálogo de nüün.',
        'The nüün catalog could not be verified.',
      );
    default:
      return tr(
        'No se pudo añadir la pista. Revisa el archivo y el espacio disponible.',
        'Could not add the track. Check the file and available space.',
      );
  }
}
