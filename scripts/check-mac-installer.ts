/** Check a built or mounted curado.app without opening it. Use the same checkout and generated assets as the build. */
import { accessSync, constants, lstatSync, readFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import config from '../src-tauri/tauri.conf.json';
import { carried, program, resources } from './build-installer';

const root = resolve(import.meta.dir, '..');

function run(args: string[]) {
  const result = Bun.spawnSync(args);
  if (result.exitCode !== 0) throw new Error(`${args.join(' ')}: ${result.stderr.toString()}`);
  return result;
}

export function checkPaths(bytes: Buffer, file: string, home: string, checkout: string) {
  for (const folder of [home, checkout]) {
    const path = folder + '/';
    if (bytes.includes(path) || bytes.includes(Buffer.from(path, 'utf16le')))
      throw new Error('Local build path in ' + file);
  }
}

function checkFiles(bundle: string) {
  const compare = (path: string, source: string) => {
    const file = join(bundle, path);
    if (!lstatSync(file).isFile() || !readFileSync(file).equals(readFileSync(join(root, source))))
      throw new Error(`Packaged file differs from ${source}: ${file}`);
  };
  for (const [name, source] of Object.entries(carried)) compare(join(resources, name), source);
  for (const name of ['LICENSE-MIT', 'LICENSE-APACHE', 'THIRD-PARTY.txt'])
    compare(
      join('Contents/Resources/licenses', name),
      name === 'THIRD-PARTY.txt' ? 'target/notices/' + name : name,
    );
  for (const name of new Bun.Glob('**/*').scanSync({
    cwd: join(root, 'licenses'),
    onlyFiles: true,
  }))
    compare(join('Contents/Resources/licenses', name), join('licenses', name));
}

if (import.meta.main) {
  if (process.platform !== 'darwin' || process.argv.length > 3)
    throw new Error('Usage on macOS: bun run installer:mac:check [path/to/curado.app]');
  const app = resolve(root, process.argv[2] ?? 'target/release/bundle/macos/curado.app');
  const plist = join(app, 'Contents/Info.plist');
  for (const [key, expected] of Object.entries({
    CFBundleExecutable: config.productName,
    CFBundleIdentifier: config.identifier,
    CFBundleShortVersionString: config.version,
    CFBundleVersion: config.version,
  })) {
    const value = run(['/usr/bin/plutil', '-extract', key, 'raw', '-o', '-', plist])
      .stdout.toString()
      .trim();
    if (value !== expected) throw new Error(`${key}: expected ${expected}, got ${value}`);
  }
  const aliases = JSON.parse(
    run([
      '/usr/bin/plutil',
      '-extract',
      'CFBundleAlternateNames',
      'json',
      '-o',
      '-',
      plist,
    ]).stdout.toString(),
  );
  const keywords = run(['/usr/bin/plutil', '-extract', 'MDItemKeywords', 'raw', '-o', '-', plist])
    .stdout.toString()
    .trim();
  if (
    aliases.join(', ') !== keywords ||
    keywords !== 'BeatBender, Beat Bender, BendBeat, Bend Beat'
  )
    throw new Error('The signed app must carry matching search names');
  const sign = '/usr/bin/codesign';
  run([sign, '--verify', '--deep', '--strict', app]);
  const team = (path: string) => {
    const details = run([sign, '-dv', '--verbose=2', path]).stderr.toString();
    const id = details.match(/^TeamIdentifier=(.+)$/m)?.[1];
    if (!id) throw new Error(`Missing signing information: ${path}`);
    return id;
  };
  const signer = team(app);
  const architectures = run(['/usr/bin/lipo', '-archs', join(app, 'Contents/MacOS/curado')])
    .stdout.toString()
    .trim();
  for (const name of new Bun.Glob('**/*').scanSync({
    cwd: app,
    dot: true,
    onlyFiles: true,
    followSymlinks: false,
  })) {
    const path = join(app, name);
    if (lstatSync(path).isFile()) checkPaths(readFileSync(path), name, homedir(), root);
  }
  for (const name of ['Contents/MacOS/curado', program, 'Contents/Helpers/nu9ve']) {
    const path = join(app, name);
    if (!lstatSync(path).isFile()) throw new Error(`Expected a regular file: ${path}`);
    accessSync(path, constants.X_OK);
    if (
      name !== 'Contents/MacOS/curado' &&
      run(['/usr/bin/lipo', '-archs', path]).stdout.toString().trim() !== architectures
    )
      throw new Error('Architecture mismatch: ' + name);
    run([sign, '--verify', '--strict', path]);
    if (team(path) !== signer) throw new Error(`Different signing team: ${path}`);
  }
  checkFiles(app);
  console.log(
    `Verified curado ${config.version}, installer, agent, assets and licenses. TeamIdentifier=${signer}. Notarization was not checked.`,
  );
}
