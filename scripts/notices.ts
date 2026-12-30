/**
 * The third-party notices a public build carries: every crate linked into curado and into the suite's
 * agent, and every package in the interface, with its license text, from the lockfiles and the sources
 * they already downloaded. Fonts and Signalsmith Stretch have theirs in licenses/. On Windows also the
 * Visual C++ runtime that curado.exe links, and what the setup carries from .NET, in a file of its own.
 *
 *   bun scripts/notices.ts     write target/notices and a Tauri overlay that bundles it
 *
 * It fails when something ships without a license it knows how to include.
 */
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { mkdir } from 'node:fs/promises';
import { dirname, join } from 'node:path';

const root = join(import.meta.dir, '..');
const out = join(root, 'target/notices');
const TEXT = /^(licen[cs]e|copying|notice|unlicense|copyright)/i;

export interface Part {
  name: string;
  version: string;
  license: string;
  source: string;
  authors: string[];
  texts: string[];
}
interface Package {
  id: string;
  name: string;
  version: string;
  license: string | null;
  repository: string | null;
  source: string | null;
  manifest_path: string;
  authors: string[];
}
interface Metadata {
  packages: Package[];
  resolve: {
    nodes: { id: string; deps: { pkg: string; dep_kinds: { kind: string | null }[] }[] }[];
  };
}

function texts(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && TEXT.test(entry.name) && !/\.(rs|json)$/.test(entry.name))
    .map((entry) => entry.name)
    .sort()
    .map((name) => readFileSync(join(folder, name), 'utf8').replace(/\r\n/g, '\n').trim())
    .filter((text) => text.length > 0);
}

/** What a binary links: normal dependencies only, for one target. */
export function crates(manifest: string, binary: string, target: string): Part[] {
  const run = Bun.spawnSync(
    [
      'cargo',
      ...['metadata', '--format-version', '1', '--locked', '--filter-platform', target],
      ...['--manifest-path', join(root, manifest)],
    ],
    { cwd: root, stdout: 'pipe', stderr: 'pipe' },
  );
  if (run.exitCode !== 0) throw new Error(run.stderr.toString());
  const data = JSON.parse(run.stdout.toString()) as Metadata;
  const packages = new Map(data.packages.map((p) => [p.id, p]));
  const nodes = new Map(data.resolve.nodes.map((n) => [n.id, n]));
  const first = data.packages.find((p) => p.name === binary && !p.source);
  if (!first) throw new Error(`No ${binary} in ${manifest}`);
  const seen = new Set<string>();
  const waiting = [first.id];
  for (let id = waiting.pop(); id; id = waiting.pop()) {
    if (seen.has(id)) continue;
    seen.add(id);
    for (const dep of nodes.get(id)?.deps ?? [])
      if (dep.dep_kinds.some((k) => k.kind === null)) waiting.push(dep.pkg);
  }
  return [...seen]
    .map((id) => packages.get(id)!)
    .filter((p) => p.source)
    .map((p) => ({
      name: p.name,
      version: p.version,
      license: p.license ?? '',
      source: p.repository ?? `https://crates.io/crates/${p.name}`,
      authors: p.authors,
      texts: texts(dirname(p.manifest_path)),
    }));
}

/** The interface: package.json's dependencies and theirs. The fonts are in licenses/fonts. */
export function modules(): Part[] {
  const found = new Map<string, Part>();
  const visit = (name: string, from: string) => {
    if (name.startsWith('@fontsource/') || found.has(name)) return;
    let folder = join(from, 'node_modules', name);
    if (!existsSync(folder)) folder = join(root, 'node_modules', name);
    const data = JSON.parse(readFileSync(join(folder, 'package.json'), 'utf8'));
    const repository = typeof data.repository === 'string' ? data.repository : data.repository?.url;
    found.set(name, {
      name,
      version: data.version,
      license: data.license ?? '',
      source: repository ?? `https://www.npmjs.com/package/${name}`,
      authors: [],
      texts: texts(folder),
    });
    for (const dep of Object.keys(data.dependencies ?? {})) visit(dep, folder);
  };
  const own = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
  for (const name of Object.keys(own.dependencies)) visit(name, root);
  return [...found.values()];
}

/** The runtime of .cargo/config.toml. Microsoft allows carrying it under terms that protect it: the core's. */
export function visualCpp(): Part {
  const terms = join(root, 'vendor/nu9ve-core/scripts/windows/visual-cpp-notice.txt');
  return {
    name: 'Microsoft Visual C++ Runtime',
    version: '14',
    license: 'Microsoft',
    source: 'https://aka.ms/vs/18/redistribution',
    authors: ['Microsoft'],
    texts: [readFileSync(terms, 'utf8').replace(/\r\n/g, '\n').trim()],
  };
}

/** Windows App SDK, Win2D and the .NET runtime, with the core's generator: NuGet's cache is its subject. */
function setupNotices(file: string) {
  const setup = join(root, 'installer/windows/Curado.Setup');
  for (const command of [
    ['dotnet', 'restore', setup, '-r', 'win-x64', '--nologo', '-v', 'quiet'],
    [
      ...['py', '-3', '-I', join(root, 'vendor/nu9ve-core/scripts/nu9ve_notices.py'), file],
      ...['--app', 'CuradoSetup', '--assets', join(setup, 'obj/project.assets.json')],
    ],
  ]) {
    const run = Bun.spawnSync(command, { cwd: root, stdio: ['ignore', 'inherit', 'inherit'] });
    if (run.exitCode !== 0) throw new Error(`${command.slice(0, 2).join(' ')} failed`);
  }
}

const mit = (part: Part) =>
  `MIT License

Copyright (c) ${part.authors.length ? part.authors.map((a) => a.replace(/\s*<[^>]*>/, '')).join(', ') : `the ${part.name} authors`}

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.`;

/** A crate published without its license file: its own repository's text, or the license it declares. */
export function complete(parts: Part[]): Part[] {
  const mpl = parts.flatMap((p) => p.texts).find((t) => /^Mozilla Public License/i.test(t));
  return parts.map((part) => {
    if (part.texts.length) return part;
    const sibling = parts.find((p) => p.source === part.source && p.texts.length);
    if (sibling) return { ...part, texts: sibling.texts };
    if (/^MPL-2\.0$/.test(part.license) && mpl) return { ...part, texts: [mpl] };
    if (/(^|\W)MIT(\W|$)/.test(part.license) && !/ AND /.test(part.license))
      return { ...part, texts: [mit(part)] };
    throw new Error(
      `${part.name} ${part.version} (${part.license || 'no license'}): no license text`,
    );
  });
}

export function notices(parts: Part[]): string {
  const unique = new Map(parts.map((p) => [`${p.name} ${p.version}`, p]));
  const sorted = [...unique.values()].sort((a, b) =>
    a.name < b.name ? -1 : a.name > b.name ? 1 : a.version < b.version ? -1 : 1,
  );
  const covered = sorted.filter((p) => /MPL-2\.0/.test(p.license));
  const groups = new Map<string, string[]>();
  for (const part of sorted)
    for (const text of part.texts)
      groups.set(text, [...(groups.get(text) ?? []), `${part.name} ${part.version}`]);
  const rule = '='.repeat(80);
  return [
    'curado: third-party software',
    '',
    'curado is MIT OR Apache-2.0 (LICENSE-MIT and LICENSE-APACHE, in this folder). It includes the software',
    'below, each part under its own license. The fonts and Signalsmith Stretch have theirs in the folders',
    'next to this file. The Rust standard library, also included, is MIT OR Apache-2.0',
    '(https://github.com/rust-lang/rust).',
    '',
    rule,
    'Source code under the Mozilla Public License 2.0',
    rule,
    '',
    'curado uses these parts without modifying them. The exact source code of each is available, free of',
    'charge, at its address:',
    '',
    ...covered.map(
      (p) =>
        `  ${p.name} ${p.version}  https://static.crates.io/crates/${p.name}/${p.name}-${p.version}.crate`,
    ),
    '',
    rule,
    'What is included',
    rule,
    '',
    ...sorted.map((p) => `  ${p.name} ${p.version}  ${p.license}  ${p.source}`),
    '',
    ...[...groups].flatMap(([text, names]) => [rule, names.join(', '), rule, '', text, '']),
  ].join('\n');
}

if (import.meta.main) {
  const host = process.arch === 'arm64' ? 'aarch64' : 'x86_64';
  const target = `${host}-${process.platform === 'darwin' ? 'apple-darwin' : 'pc-windows-msvc'}`;
  const parts = [...crates('Cargo.toml', 'curado', target), ...modules()];
  // The suite's agent travels only in the macOS bundle.
  if (process.platform === 'darwin') parts.push(...crates('agent/Cargo.toml', 'nu9ve-mcp', target));
  if (process.platform === 'win32') parts.push(visualCpp());
  await mkdir(out, { recursive: true });
  await Bun.write(join(out, 'THIRD-PARTY.txt'), notices(complete(parts)));
  const files: Record<string, string> = {
    '../target/notices/THIRD-PARTY.txt': 'licenses/THIRD-PARTY.txt',
    '../LICENSE-MIT': 'licenses/LICENSE-MIT',
    '../LICENSE-APACHE': 'licenses/LICENSE-APACHE',
  };
  if (process.platform === 'win32') {
    setupNotices(join(out, 'THIRD-PARTY-SETUP.txt'));
    files['../target/notices/THIRD-PARTY-SETUP.txt'] = 'licenses/THIRD-PARTY-SETUP.txt';
  }
  await Bun.write(
    join(out, 'tauri.json'),
    `${JSON.stringify({ bundle: { resources: files } }, null, 2)}\n`,
  );
  console.log(`Third-party notices: ${parts.length} parts, ${join(out, 'THIRD-PARTY.txt')}`);
}
