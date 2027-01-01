import { expect, test } from 'bun:test';
import { existsSync, readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import base from '../src-tauri/tauri.conf.json';

const root = resolve(import.meta.dir, '..');
const setup = join(root, 'installer', 'windows', 'Curado.Setup');
const text = (path: string) => Bun.file(path).text();
const manifest = await text(join(setup, '..', 'Package', 'AppxManifest.template.xml'));
const sources = new Map<string, string>();
for (const name of readdirSync(setup).filter((name) => name.endsWith('.cs')))
  sources.set(name, await text(join(setup, name)));
const all = [...sources.values()].join('\n');

test('the package is the app the configuration names, and the setup installs only that one', () => {
  expect(manifest).toContain(`<Identity Name="${base.identifier}"`);
  expect(manifest).toContain('Executable="curado.exe"');
  expect(all).toContain(`Identity = "${base.identifier}"`);
});

test('the library stays where it was: the package virtualizes no writes', () => {
  for (const name of ['FileSystemWriteVirtualization', 'RegistryWriteVirtualization'])
    expect(manifest).toContain(`<desktop6:${name}>disabled</desktop6:${name}>`);
});

test('the package asks for nothing beyond running as a desktop app', () => {
  const asked = [...manifest.matchAll(/Capability Name="(\w+)"/g)].map((m) => m[1]);
  expect(asked).toEqual(['runFullTrust', 'unvirtualizedResources']);
  expect(manifest).not.toContain('<Extensions>');
});

test('the setup never ends a running curado', () => {
  expect(all).not.toMatch(/\.Kill\(|CloseMainWindow|taskkill|PostMessage|SendMessage|WM_CLOSE/i);
  expect(sources.get('CuradoSetup.cs')).toContain('Before = _ => InstalledCurado.Wait(language)');
});

test('the earlier installation is removed only by its own uninstaller, which keeps the library', () => {
  const source = sources.get('InstalledCurado.cs')!;
  // Its check box to delete the library exists only in its window, which /S never shows.
  expect(source.match(/Process\.Start\(/g)).toHaveLength(1);
  expect(source).toContain('new ProcessStartInfo(earlier.Uninstaller, "/S")');
  expect(all).not.toMatch(/(Directory|File)\.(Delete|Move)|DeleteSubKey|DeleteValue/);
});

test('only one curado stays: replacing the earlier one is part of installing, and is said before', () => {
  expect(sources.get('InstalledCurado.cs')).toMatch(
    /Act = new StageWaitAct\([\s\S]*?\(\) => Remove\(language\)\) \{ Unattended = true \}/,
  );
  expect(sources.get('CuradoSetup.cs')).toContain('After = () => InstalledCurado.Left(language)');
  expect(sources.get('CuradoSetup.cs')).toContain('Say("Reemplaza", "Replaces"), Say($"tu curado {earlier.Version}"');
});

test('each style carries its sound, with the entrance to the app at the end of its effects', () => {
  const words = sources.get('CuradoSetup.cs')!;
  const names = words.match(/effects = \[([^\]]*)\]/)![1].match(/\w+/g)!;
  expect(names.at(-1)).toBe('open');
  for (const style of ['curado', 'sonidero'])
    for (const name of ['calma.m4a', 'lleno.m4a', 'efectos.m4a', 'icono.png', 'app.ico'])
      expect(existsSync(join(setup, 'Assets', style, name))).toBe(true);
});
