// Generates curado's suite icons (nu9ve-icon-v1) from the pinned generator into target/,
// outside git, and writes a Tauri config overlay that bundles the Bender icon.
// `bun run desktop:build` runs it before `tauri build --config target/brand-icons/tauri.json`.
// The committed src-tauri/icons stay as the fallback for `tauri dev`, tests and Windows,
// because the generator needs macOS (rsvg-convert, magick, iconutil, Pillow, fontTools).
import { existsSync } from 'node:fs';
import { join } from 'node:path';

const root = join(import.meta.dir, '..');
const out = join(root, 'target/brand-icons');
const generator = join(root, 'vendor/nu9ve-core/brand/scripts/make-icons.py');
const key = 'curado';

const run = Bun.spawnSync(['python3', '-I', generator, key, '--out', out], {
  cwd: root,
  stdout: 'inherit',
  stderr: 'inherit',
});
if (run.exitCode !== 0) throw new Error(`make-icons.py failed with exit code ${run.exitCode}`);

const bender = join(out, key, 'bender');
for (const name of ['icon-1024.png', 'AppIcon.icns', 'app.ico']) {
  if (!existsSync(join(bender, name))) throw new Error(`missing generated icon ${name}`);
}

// tauri-build embeds the first PNG decoded to RGBA as the default window icon, which the tray
// also uses: 1024 px would add 4 MiB to the binary, so it gets 512 px like src-tauri/icons/icon.png.
const resize = Bun.spawnSync(
  ['magick', join(bender, 'icon-1024.png'), '-resize', '512x512', join(bender, 'icon-512.png')],
  { stdout: 'inherit', stderr: 'inherit' },
);
if (resize.exitCode !== 0) throw new Error(`magick failed with exit code ${resize.exitCode}`);
const icons = ['icon-512.png', 'AppIcon.icns', 'app.ico'];

// Paths in a Tauri config are relative to src-tauri/; arrays replace the base config's.
const overlay = {
  bundle: { icon: icons.map((name) => `../target/brand-icons/${key}/bender/${name}`) },
};
await Bun.write(join(out, 'tauri.json'), `${JSON.stringify(overlay, null, 2)}\n`);
console.log(`Bender icon ready: ${join(out, 'tauri.json')}`);
