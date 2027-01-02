import { afterEach, expect, test } from 'bun:test';
import { AGENT_WORDS, agentList, agentStatus, agentText } from './agent-offer';
import { setLanguage } from './language';

afterEach(() => setLanguage('es'));

test('the words are the ones every app of the suite uses', async () => {
  const swift = await Bun.file(
    new URL(
      '../../vendor/nu9ve-core/swift/Sources/Nu9veAgentOffer/AgentOfferText.swift',
      import.meta.url,
    ),
  ).text();
  const literal = String.raw`"((?:[^"\\]|\\.)*)"`;
  const blank = (words: string) =>
    words.replace(/\\\((\w+)\)/g, '{$1}').replace('{appName}', '{app}');
  const shared = [...swift.matchAll(new RegExp(`pick\\(\\s*${literal},\\s*${literal}\\)`, 'g'))]
    .map(([, es, en]) => [blank(es), blank(en)].join('\n'))
    .sort();
  expect(shared.length).toBeGreaterThan(20);
  expect(
    Object.values(AGENT_WORDS)
      .map((pair) => pair.join('\n'))
      .sort(),
  ).toEqual(shared);
});

test('what it enables here comes first, and without the account module the list says so', () => {
  expect(agentList(false)[0]).toStartWith('En curado: Configuración › MIDI');
  expect(agentList(false)[1]).toContain('se instala aparte');
  expect(agentList(true)[1]).not.toContain('se instala aparte');
  setLanguage('en');
  expect(agentList(false)[0]).toStartWith('In curado: Settings › MIDI');
});

test('every ending says what happened in words, never a bare code', () => {
  expect(agentStatus({ is: 'offered' })).toBeNull();
  expect(agentStatus({ is: 'activated' })?.text).toStartWith('Listo');
  expect(agentStatus({ is: 'unavailable', detail: 'app_elsewhere' })?.text).toContain(
    'mueve curado a la carpeta Aplicaciones',
  );
  expect(agentStatus({ is: 'unavailable', detail: 'team_mismatch' })?.text).toContain('firma');
  expect(agentStatus({ is: 'unavailable', detail: 'unsupported' })?.text).toContain('unsupported');
  const refused = agentStatus({ is: 'failed', detail: { why: 'refused', words: 'sin permiso.' } });
  expect(refused).toEqual({ text: 'No se pudieron activar: sin permiso.', error: true });
  expect(agentStatus({ is: 'failed', detail: { why: 'refused', words: '' } })?.text).toContain(
    'no dijo por qué',
  );
});

test('a Windows offer describes the login task and the official package', () => {
  expect(agentText('installs', {}, true)).toContain('Programador de tareas');
  expect(agentText('elsewhere', {}, true)).toContain('paquete oficial');
  setLanguage('en');
  expect(agentText('installs', {}, true)).toContain('Task Scheduler');
  expect(agentText('done', {}, true)).toContain('PC');
  expect(agentText('installs', {}, false)).toContain('System Settings');
});
