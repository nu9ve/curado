/**
 * The Mac installer inside curado.app: `Contents/MacOS/curado-installer`, which shows the turntable when curado is
 * opened from its disk image, and what it draws and plays with, in `Contents/Resources/Installer`. It is compiled from
 * installer/macos/Installer and the pinned Nu9veStage, for macOS 12 as curado is. The art and the music are the
 * Windows setup's; the icons, the ones scripts/brand-icons.ts just made. scripts/sign-local.ts puts it in the bundle.
 *
 *   bun scripts/build-installer.ts                       write target/installer
 *   bun scripts/build-installer.ts --pictures <folder>   and draw every page there, in both languages
 */
import { existsSync, readdirSync } from 'node:fs';
import { copyFile, mkdir, rm } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';

const root = resolve(import.meta.dir, '..');
export const built = join(root, 'target/installer');
export const program = 'Contents/MacOS/curado-installer';
export const resources = 'Contents/Resources/Installer';
const setup = 'installer/windows/Curado.Setup/Assets';

/** Where each file of `resources` comes from. */
export const carried: Record<string, string> = {
  'leyenda.png': `${setup}/leyenda.png`,
  'Jersey15-Regular.ttf': `${setup}/Jersey15-Regular.ttf`,
  ...Object.fromEntries(
    [
      ['curado', 'bender'],
      ['sonidero', 'original'],
    ].flatMap(([style, icon]) => [
      ...['calma.m4a', 'lleno.m4a', 'efectos.m4a'].map((name) => [
        `${style}/${name}`,
        `${setup}/${style}/${name}`,
      ]),
      [`${style}/AppIcon.icns`, `target/brand-icons/curado/${icon}/AppIcon.icns`],
    ]),
  ),
};

/** Copies the program and its files into a bundle that is not signed yet. */
export async function carry(bundle: string) {
  await rm(join(bundle, resources), { recursive: true, force: true });
  await mkdir(dirname(join(bundle, program)), { recursive: true });
  await copyFile(join(built, 'curado-installer'), join(bundle, program));
  for (const [name, from] of Object.entries(carried)) {
    const to = join(bundle, resources, name);
    await mkdir(dirname(to), { recursive: true });
    await copyFile(join(root, from), to);
  }
}

function run(command: string[], env: Record<string, string> = {}) {
  const done = Bun.spawnSync(command, {
    cwd: root,
    env: { ...process.env, ...env },
    stdout: 'inherit',
    stderr: 'inherit',
  });
  if (done.exitCode !== 0) throw new Error(`${command.slice(0, 2).join(' ')} failed`);
}

if (import.meta.main && process.platform === 'darwin') {
  const swift = (folder: string) =>
    readdirSync(join(root, folder))
      .filter((name) => name.endsWith('.swift'))
      .map((name) => join(folder, name));
  const missing = Object.values(carried).filter((path) => !existsSync(join(root, path)));
  if (missing.length) throw new Error(`Missing ${missing.join(', ')}: run bun run brand:icons`);
  await mkdir(built, { recursive: true });
  const base = await Bun.file(join(root, 'src-tauri/tauri.conf.json')).json();
  const arch = process.arch === 'arm64' ? 'arm64' : 'x86_64';
  run([
    ...['xcrun', 'swiftc', '-O', '-swift-version', '6', '-parse-as-library'],
    ...['-target', `${arch}-apple-macos${base.bundle.macOS.minimumSystemVersion}`],
    // No path of this Mac inside the program.
    ...['-file-prefix-map', `${root}=curado`],
    ...swift('vendor/nu9ve-core/swift/Sources/Nu9veStage'),
    ...swift('installer/macos/Installer'),
    ...['-o', join(built, 'curado-installer')],
  ]);
  console.log(`Installer ready: ${join(built, 'curado-installer')}`);
  const asked = process.argv.indexOf('--pictures');
  if (asked > 0) {
    const folder = resolve(process.argv[asked + 1]);
    const bundle = join(built, 'pictures/curado.app');
    await mkdir(folder, { recursive: true });
    await carry(bundle);
    await Bun.write(
      join(bundle, 'Contents/Info.plist'),
      `<plist version="1.0"><dict><key>CFBundleIdentifier</key><string>studio.curado.pictures</string><key>CFBundleShortVersionString</key><string>${base.version}</string></dict></plist>`,
    );
    run([join(bundle, program)], { CURADO_INSTALLER_PICTURES: folder });
  }
}
