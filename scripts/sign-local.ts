import { resolve } from 'node:path';
/**
 * Signs the macOS bundle with the suite's nu9ve_sign.py (nu9ve/core practices §2.1, ADR-041):
 * hardened runtime, the camera entitlement and a designated requirement by team, so macOS keeps
 * the camera grant from one build to the next. The identity is CURADO_SIGNING_IDENTITY, then
 * APPLE_SIGNING_IDENTITY or Tauri's signingIdentity, then NU9VE_SIGN_IDENTITY, then the only
 * «Apple Development» identity in the keychain; without one it falls back to ad hoc and says so.
 */
if (process.platform === 'darwin') {
  const root = resolve(import.meta.dir, '..');
  const bundle = resolve(process.argv[2] ?? 'target/release/bundle/macos/curado.app');
  const base = await Bun.file(resolve(root, 'src-tauri/tauri.conf.json')).json();
  const mac = await Bun.file(resolve(root, 'src-tauri/tauri.macos.conf.json')).json();
  const identity =
    process.env.CURADO_SIGNING_IDENTITY ??
    process.env.APPLE_SIGNING_IDENTITY ??
    mac.bundle?.macOS?.signingIdentity ??
    base.bundle?.macOS?.signingIdentity;
  const command = [
    'python3',
    '-I',
    resolve(root, 'vendor/nu9ve-core/scripts/nu9ve_sign.py'),
    'sign',
    bundle,
    '--entitlements',
    resolve(root, 'src-tauri/curado.entitlements'),
    '--team-requirement',
    '.',
  ];
  if (identity && identity !== '-') command.push('--identity', identity);
  const sign = Bun.spawnSync(command, { stdout: 'inherit', stderr: 'inherit' });
  if (sign.exitCode !== 0) process.exit(sign.exitCode ?? 1);
  console.log(
    'macOS bundle signed and verified. A development signature does not imply notarization.',
  );
}
