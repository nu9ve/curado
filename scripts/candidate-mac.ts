/** Local QA only. Preserve the exact disk tested, never contact the notary. */
import { createHash } from 'node:crypto';
import {
  existsSync,
  linkSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { join, resolve } from 'node:path';
import config from '../src-tauri/tauri.conf.json';

export function candidateLabel(version: string, sequence: string) {
  if (!/^\d+\.\d+\.\d+$/.test(version) || !/^[1-9]\d{0,5}$/.test(sequence))
    throw new Error('Expected a numeric app version and a positive candidate number');
  return version + '-rc.' + sequence;
}

function run(args: string[], env = process.env) {
  const result = Bun.spawnSync(args, { env, stdio: ['inherit', 'inherit', 'inherit'] });
  if (result.exitCode !== 0) throw new Error('Failed: ' + args.join(' '));
}

function read(...args: string[]) {
  const result = Bun.spawnSync(args);
  if (result.exitCode !== 0) throw new Error(result.stderr.toString());
  return result.stdout.toString().trim();
}

function sha256(file: string) {
  return createHash('sha256').update(readFileSync(file)).digest('hex');
}

if (import.meta.main) {
  if (process.platform !== 'darwin' || process.arch !== 'arm64' || process.argv.length !== 3)
    throw new Error('Usage on Apple Silicon: bun run desktop:candidate 1');
  process.chdir(resolve(import.meta.dir, '..'));
  const sequence = process.argv[2];
  const label = candidateLabel(config.version, sequence);
  const dir = resolve('target/installer');
  const name = 'curado-' + label + '-macos-arm64.dmg';
  const files = [name, name + '.sha256', name + '.json'];
  if (files.some((file) => existsSync(join(dir, file))))
    throw new Error('Candidate already exists. Use a new number.');
  run(['bun', 'run', 'core:check']);
  run(['bun', 'run', 'check']);
  run(['bun', 'run', 'desktop:build'], { ...process.env, CURADO_LOCAL_RC: sequence });
  const app = resolve('target/release/bundle/macos/curado.app');
  run(['bun', 'run', 'installer:mac:check', app]);
  const info = JSON.parse(
    read('/usr/bin/plutil', '-convert', 'json', '-o', '-', join(app, 'Contents/Info.plist')),
  );
  const player = join(app, 'Contents/MacOS/curado');
  if (info.CuradoCandidate !== label || read('/usr/bin/lipo', '-archs', player) !== 'arm64')
    throw new Error('Unexpected candidate or architecture');
  const core = readFileSync('vendor/nu9ve-core/SOURCE', 'utf8').match(
    /^commit=([a-f0-9]{40})$/m,
  )?.[1];
  if (!core) throw new Error('Missing core pin');

  const stage = mkdtempSync(join(dir, '.candidate-'));
  const disk = join(stage, name);
  const mount = join(stage, 'volume');
  mkdirSync(mount);
  // Never recursively remove a directory that may still be a mount point.
  run([
    'python3',
    '-I',
    'vendor/nu9ve-core/scripts/nu9ve_dmg.py',
    app,
    disk,
    '--window',
    'installer/macos',
  ]);
  run(['hdiutil', 'verify', disk]);
  run(['hdiutil', 'attach', '-readonly', '-nobrowse', '-noautoopen', '-mountpoint', mount, disk]);
  try {
    const mounted = join(mount, 'curado.app');
    run(['bun', 'run', 'installer:mac:check', mounted]);
    run(['diff', '-qr', app, mounted]);
  } finally {
    run(['hdiutil', 'detach', mount]);
  }
  const manifest = {
    label,
    localOnly: true,
    notarized: false,
    diskSigned: false,
    version: config.version,
    identifier: config.identifier,
    architecture: 'arm64',
    builtAt: info.Nu9veBuildDate,
    macOS: read('sw_vers', '-productVersion'),
    buildCommit: info.Nu9veBuildID ?? null,
    baseCommit: read('git', 'rev-parse', 'HEAD'),
    core,
    locks: Object.fromEntries(
      ['bun.lock', 'Cargo.lock', 'agent/Cargo.lock'].map((file) => [file, sha256(file)]),
    ),
    executableSha256: sha256(player),
    disk: name,
    bytes: statSync(disk).size,
    sha256: sha256(disk),
  };
  writeFileSync(disk + '.sha256', manifest.sha256 + '  ' + name + '\n');
  writeFileSync(disk + '.json', JSON.stringify(manifest, null, 2) + '\n');
  for (const file of files) linkSync(join(stage, file), join(dir, file));
  rmSync(stage, { recursive: true });
  console.log('Verified local candidate: ' + join(dir, name));
}
