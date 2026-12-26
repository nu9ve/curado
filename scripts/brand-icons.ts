// Generates curado's suite icons (nu9ve-icon-v1) from the pinned generator into target/,
// outside git, and writes a Tauri config overlay that uses the Bender icon.
// `bun run desktop:build` and `bun run windows:release` run it before `tauri build`.
// The committed src-tauri/icons stay as the fallback for `tauri dev` and tests. The generator needs
// rsvg-convert, magick, iconutil, Pillow and fontTools on macOS, and Python with Pillow, fontTools and
// resvg-py on Windows, where it also makes the MSIX logos.
import { existsSync } from 'node:fs';
import { join } from 'node:path';

const root = join(import.meta.dir, '..');
const out = join(root, 'target/brand-icons');
const generator = join(root, 'vendor/nu9ve-core/brand/scripts/make-icons.py');
const key = 'curado';

const windows = process.platform === 'win32';
const script = join(root, 'vendor/nu9ve-core/scripts/windows/make-icons.ps1');
const make = windows
  ? [
      ...'powershell -NoProfile -ExecutionPolicy Bypass -File'.split(' '),
      script,
      '-App',
      key,
      '-Out',
      out,
    ]
  : ['python3', '-I', generator, key, '--out', out];
const run = Bun.spawnSync(make, { cwd: root, stdout: 'inherit', stderr: 'inherit' });
if (run.exitCode !== 0) throw new Error(`make-icons.py failed with exit code ${run.exitCode}`);

const bender = join(out, key, 'bender');
for (const name of windows ? ['app.ico'] : ['icon-1024.png', 'AppIcon.icns', 'app.ico']) {
  if (!existsSync(join(bender, name))) throw new Error(`missing generated icon ${name}`);
}

// On Windows the window, the tray and the program all take the .ico, which has every size.
const icons = windows ? ['app.ico'] : ['icon-512.png', 'AppIcon.icns', 'app.ico'];
if (!windows) {
  // tauri-build embeds the first PNG decoded to RGBA as the default window icon, which the tray
  // also uses: 1024 px would add 4 MiB to the binary, so it gets 512 px like src-tauri/icons/icon.png.
  const resize = Bun.spawnSync(
    ['magick', join(bender, 'icon-1024.png'), '-resize', '512x512', join(bender, 'icon-512.png')],
    { stdout: 'inherit', stderr: 'inherit' },
  );
  if (resize.exitCode !== 0) throw new Error(`magick failed with exit code ${resize.exitCode}`);
}

// Paths in a Tauri config are relative to src-tauri/; arrays replace the base config's.
const overlay = {
  bundle: { icon: icons.map((name) => `../target/brand-icons/${key}/bender/${name}`) },
};
await Bun.write(join(out, 'tauri.json'), `${JSON.stringify(overlay, null, 2)}\n`);
console.log(`Bender icon ready: ${join(out, 'tauri.json')}`);
