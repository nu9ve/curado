// The suite's agent offered at first use (nu9ve-agent-v1 §3.2, ADR-057). Rust runs the binary and keeps the
// state (src-tauri/src/agent.rs); this side has the words and the store the sheet and Settings read.
import { listen } from '@tauri-apps/api/event';
import { useSyncExternalStore } from 'react';
import { call, native } from './bridge';
import { currentLanguage, tr } from './language';

export interface AgentFailure {
  why: 'not_runnable' | 'timed_out' | 'bad_reply' | 'refused';
  /** The binary's own, when it refused. */
  words?: string;
}
export type AgentPhase =
  | { is: 'unknown' | 'offered' | 'installing' | 'activated' | 'present' }
  | { is: 'unavailable'; detail: string }
  | { is: 'failed'; detail: AgentFailure };
export interface AgentView {
  phase: AgentPhase;
  presented: boolean;
  updated: string | null;
  carriesAccount: boolean;
  state: 'absent' | 'installed' | 'running' | 'outdated' | null;
}
export type AgentStep =
  'read' | 'look' | 'may_open' | 'activate' | 'start' | 'decline' | 'close' | 'seen';

/**
 * The words every app of the suite uses, Spanish then English: the ones of `AgentOfferText.swift` in the
 * pinned core. The test compares them, so a new pin that changes one fails until it changes here.
 */
export const AGENT_WORDS = {
  title: ['Funciones de la suite', 'Suite features'],
  enablesTitle: ['Qué habilita', 'What you get'],
  here: ['En {app}: {enables}', 'In {app}: {enables}'],
  account: [
    'Entrar con tu cuenta y ver tus máquinas.',
    'Sign in to your account and see your machines.',
  ],
  accountApart: [
    ' El módulo de la cuenta se instala aparte.',
    ' The account module is installed separately.',
  ],
  machines: ['Que tus otras Macs sepan qué tiene ésta.', 'Your other Macs know what this one has.'],
  mcp: [
    'Que Claude u otro asistente use tus apps por MCP.',
    'Claude or another assistant can use your apps over MCP.',
  ],
  controller: ['El controlador y las luces.', 'Your controller and lights.'],
  installsTitle: ['Qué instala', 'What it installs'],
  installs: [
    'Un servicio pequeño que corre al iniciar sesión: uno por Mac, compartido por todas las apps de la suite. No sube nada a ningún lado sin que entres con tu cuenta. Se puede apagar en Ajustes del Sistema › General, en los elementos de inicio.',
    'A small service that runs when you log in: one per Mac, shared by every app of the suite. It uploads nothing anywhere unless you sign in to your account. You can turn it off in System Settings › General, under login items.',
  ],
  permissionsTitle: ['Qué puede pedir el sistema', 'What the system may ask'],
  permissions: [
    'macOS puede avisar que se agregó un elemento de inicio de sesión: es este servicio. Más adelante puede pedir Accesibilidad, sólo para los atajos de la página de la suite.',
    'macOS may say that a login item was added: it is this service. Later it may ask for Accessibility, only for the shortcuts of the suite page.',
  ],
  short: [
    'Esto necesita el servicio de la suite: uno pequeño que corre al iniciar sesión, compartido por todas sus apps. No sube nada sin que entres con tu cuenta.',
    'This needs the suite service: a small one that runs when you log in, shared by all its apps. It uploads nothing unless you sign in to your account.',
  ],
  activate: ['Activar', 'Activate'],
  notNow: ['Ahora no', 'Not now'],
  close: ['Cerrar', 'Close'],
  installing: ['Activando…', 'Activating…'],
  done: [
    'Listo: las funciones de la suite están activas en esta Mac.',
    'Done: the suite features are active on this Mac.',
  ],
  updated: ['Se actualizó el agente a {version}', 'The agent was updated to {version}'],
  elsewhere: [
    'Para activarlas, mueve {app} a la carpeta Aplicaciones y ábrela desde ahí.',
    'To activate them, move {app} to the Applications folder and open it from there.',
  ],
  unsigned: [
    'Esta copia de {app} no lleva la firma de la suite, así que no puede activarlas. Instala la versión oficial.',
    'This copy of {app} is not signed by the suite, so it cannot activate them. Install the official version.',
  ],
  cannot: [
    '{app} no puede activarlas en esta Mac ({reason}).',
    '{app} cannot activate them on this Mac ({reason}).',
  ],
  notRunnable: [
    'no se pudo abrir el servicio que trae {app}',
    'the service inside {app} could not be opened',
  ],
  timedOut: [
    'está tardando demasiado; puede terminar solo en un momento',
    'it is taking too long; it may still finish on its own',
  ],
  badReply: ['el instalador no dijo por qué', 'the installer did not say why'],
  failed: ['No se pudieron activar: {why}.', 'They could not be activated: {why}.'],
} as const satisfies Record<string, readonly [string, string]>;

const windowsWords: Partial<Record<keyof typeof AGENT_WORDS, readonly [string, string]>> = {
  machines: [
    'Que tus otros equipos sepan qué tiene este.',
    'Let your other computers know what is on this one.',
  ],
  installs: [
    'Un servicio compartido por las apps de la suite. Se inicia con tu sesión de Windows y no sube nada sin que entres con tu cuenta. Puedes desactivar la tarea «nu9ve agent» en el Programador de tareas.',
    'One service shared by the suite starts when you sign in to Windows. It uploads nothing until you sign in to your account. You can disable “nu9ve agent” in Task Scheduler.',
  ],
  permissions: [
    'Windows registra una tarea para tu usuario. El agente se ejecuta sin permisos de administrador.',
    'Windows registers a task for your user. The agent runs without administrator privileges.',
  ],
  done: [
    'Las funciones de la suite están activas en esta PC.',
    'Suite features are active on this PC.',
  ],
  elsewhere: [
    'Instala el paquete oficial de {app} y abre la aplicación desde Inicio.',
    'Install the official {app} package and open it from Start.',
  ],
  cannot: [
    '{app} no puede activarlas en esta PC ({reason}).',
    '{app} cannot activate them on this PC ({reason}).',
  ],
};

/** One of the shared words in the interface's language, with its blanks filled. */
export function agentText(
  key: keyof typeof AGENT_WORDS,
  blanks: Record<string, string> = {},
  windows = typeof navigator !== 'undefined' && /Windows/i.test(navigator.userAgent),
): string {
  const words = ((windows && windowsWords[key]) || AGENT_WORDS[key])[
    currentLanguage() === 'en' ? 1 : 0
  ];
  return words.replace(/\{(\w+)\}/g, (_, name: string) =>
    name === 'app' ? 'curado' : (blanks[name] ?? ''),
  );
}
/** What the agent enables, first in curado. */
export function agentList(carriesAccount: boolean): string[] {
  return [
    agentText('here', {
      enables: tr(
        'Configuración › MIDI, con la rejilla y tus controladores compartidos con las otras apps.',
        'Settings › MIDI, with the grid and your controllers shared with the other apps.',
      ),
    }),
    agentText('account') + (carriesAccount ? '' : agentText('accountApart')),
    agentText('machines'),
    agentText('mcp'),
    agentText('controller'),
  ];
}
/** How it goes, or why not; nothing while there is only something to offer. */
export function agentStatus(phase: AgentPhase): { text: string; error: boolean } | null {
  switch (phase.is) {
    case 'installing':
      return { text: agentText('installing'), error: false };
    case 'activated':
      return { text: agentText('done'), error: false };
    case 'unavailable':
      return { text: unavailable(phase.detail), error: false };
    case 'failed':
      return { text: agentText('failed', { why: why(phase.detail) }), error: true };
    default:
      return null;
  }
}
function unavailable(reason: string): string {
  if (reason === 'not_in_app' || reason === 'app_elsewhere') return agentText('elsewhere');
  if (['unsigned', 'team_not_suite', 'team_mismatch'].includes(reason))
    return agentText('unsigned');
  return agentText('cannot', { reason });
}
function why(failure: AgentFailure): string {
  if (failure.why === 'not_runnable') return agentText('notRunnable');
  if (failure.why === 'timed_out') return agentText('timedOut');
  if (failure.why === 'bad_reply' || !failure.words) return agentText('badReply');
  return failure.words.replace(/\.$/, '');
}

let view: AgentView = {
  phase: { is: 'unknown' },
  presented: false,
  updated: null,
  carriesAccount: false,
  state: null,
};
const listeners = new Set<() => void>();
function show(next: AgentView) {
  view = next;
  listeners.forEach((listener) => listener());
}
export function useAgentOffer(): AgentView {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => view,
  );
}
/** Follows the state Rust keeps, from before this window loaded. */
export function connectAgentOffer() {
  if (!native) return () => {};
  const stop = listen<AgentView>('agent:offer', (event) => show(event.payload));
  void stop.then(() => agentStep('read'));
  return () => {
    void stop.then((unlisten) => unlisten());
  };
}
export async function agentStep(step: AgentStep): Promise<AgentView> {
  if (native) {
    try {
      show(await call<AgentView>('agent_offer', { step }));
    } catch (error) {
      console.error('agent offer', error);
    }
  }
  return view;
}
