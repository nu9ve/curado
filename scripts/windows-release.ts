/**
 * Builds CuradoSetup.exe, the only file a person downloads for Windows: curado's MSIX with its setup
 * around it. Writes its SHA-256 beside it and says who signed it. It publishes and installs nothing.
 *
 *   bun run windows:release            icons, notices, curado.exe, the package and the setup
 *   bun run windows:release --package  only the package and the setup, with the last curado.exe
 *
 * It signs with the suite's development certificate, which it creates for this person if there is none.
 * Run the setup yourself, from Explorer or your own terminal: an agent app packaged as MSIX redirects
 * what its child processes write under AppData (docs/WINDOWS.md).
 */
import { createHash } from 'node:crypto';
import { cpSync, createReadStream, existsSync, mkdirSync, rmSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import base from '../src-tauri/tauri.conf.json';

if (process.platform !== 'win32') {
  console.error('windows:release runs on Windows. See docs/PLATFORMS.md for other systems.');
  process.exit(1);
}
const root = resolve(import.meta.dir, '..');
const dist = join(root, 'target', 'windows');
const app = join(root, 'target', 'windows-app');
const icons = join(root, 'target', 'brand-icons');
const notices = join(root, 'target', 'notices', 'tauri.json');
const run = (command: string[]) => {
  const result = Bun.spawnSync(command, { cwd: root, stdio: ['inherit', 'inherit', 'inherit'] });
  if (result.exitCode !== 0) process.exit(result.exitCode ?? 1);
};

if (!process.argv.includes('--package')) {
  run(['bun', 'scripts/brand-icons.ts']);
  run(['bun', 'scripts/notices.ts']);
  const overlays = [join(icons, 'tauri.json'), notices].flatMap((path) => ['--config', path]);
  run(['bun', 'tauri', 'build', '--no-bundle', ...overlays]);
}

// What goes in the package and nothing else: the program and the resources its configuration names.
rmSync(app, { recursive: true, force: true });
mkdirSync(app, { recursive: true });
cpSync(join(root, 'target', 'release', 'curado.exe'), join(app, 'curado.exe'));
const overlay = await Bun.file(notices).json();
const resources: Record<string, string> = { ...base.bundle.resources, ...overlay.bundle.resources };
for (const [from, to] of Object.entries(resources)) {
  mkdirSync(dirname(join(app, to)), { recursive: true });
  cpSync(resolve(root, 'src-tauri', from), join(app, to), { recursive: true });
}

run([
  ...'powershell -NoProfile -ExecutionPolicy Bypass -File'.split(' '),
  join(root, 'vendor/nu9ve-core/scripts/windows/package-msix.ps1'),
  ...['-Name', base.productName, '-Executable', 'curado', '-Built', app, '-Dist', dist, '-Sign'],
  ...['-Manifest', 'installer/windows/Package/AppxManifest.template.xml'],
  ...['-Version', base.version, '-Identity', base.identifier],
  ...['-Assets', join(icons, 'curado', 'bender', 'msix')],
  ...['-SetupProject', 'installer/windows/Curado.Setup/Curado.Setup.csproj'],
]);

const name = 'CuradoSetup.exe';
const setup = join(dist, 'setup', name);
if (!existsSync(setup)) {
  console.error(`Expected ${setup}`);
  process.exit(1);
}
const hash = createHash('sha256');
for await (const part of createReadStream(setup)) hash.update(part);
const sha256 = hash.digest('hex');
await Bun.write(join(dist, 'SHA256SUMS.txt'), `${sha256}  ${name}\n`);
const signature = Bun.spawnSync([
  ...'powershell -NoProfile -Command'.split(' '),
  `$s = Get-AuthenticodeSignature -LiteralPath '${setup}'; "$($s.Status), $($s.SignerCertificate.Subject)"`,
]);

console.log(`
${name}
  size     ${(Bun.file(setup).size / 1048576).toFixed(0)} MiB
  sha256   ${sha256}
  signed   ${signature.stdout.toString().trim() || 'unknown'}
  file     ${setup}

A development certificate is not a public signature: SmartScreen warns, and Windows installs the package
only where that certificate is trusted, which the setup offers to do once. A public one is a release gate.

Install by hand from Explorer. Other ways to run it:
  --demo         walk every page, write nothing
  /quiet         no window; 0 installed, 1 failed, 2 arguments, 3 cancelled. It never closes curado
`);
