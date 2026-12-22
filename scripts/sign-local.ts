import { chmod, copyFile, mkdir } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { agentBinary } from './build-agent';
/**
 * Signs the macOS bundle with the suite's nu9ve_sign.py (nu9ve/core practices §2.1, ADR-041):
 * hardened runtime, the camera entitlement and a designated requirement by team, so macOS keeps
 * the camera grant from one build to the next. The identity is CURADO_SIGNING_IDENTITY, then
 * APPLE_SIGNING_IDENTITY or Tauri's signingIdentity, then NU9VE_SIGN_IDENTITY, then the only
 * «Apple Development» identity in the keychain; without one it falls back to ad hoc and says so.
 *
 * Before signing it finishes the bundle: the suite's agent in Contents/Helpers (ADR-057), signed inside
 * out by the same team, and the build date a release needs in Info.plist.
 *
 * `--release` (`bun run desktop:release`) then signs that bundle with Developer ID, notarizes it and
 * leaves the .dmg, its sha256 and the manifest in releases/ (practices §2.2). It publishes nothing, and
 * nu9ve_sign.py refuses it without a «Developer ID Application» certificate. The notary profile is
 * CURADO_NOTARY_PROFILE, or `nu9ve-notary`.
 */
if (process.platform === 'darwin') {
  const root = resolve(import.meta.dir, '..');
  const release = process.argv.includes('--release');
  const given = process.argv.slice(2).find((argument) => !argument.startsWith('--'));
  const bundle = resolve(root, given ?? 'target/release/bundle/macos/curado.app');
  const agent = 'Contents/Helpers/nu9ve';
  const base = await Bun.file(resolve(root, 'src-tauri/tauri.conf.json')).json();
  const mac = await Bun.file(resolve(root, 'src-tauri/tauri.macos.conf.json')).json();
  const identity =
    process.env.CURADO_SIGNING_IDENTITY ??
    process.env.APPLE_SIGNING_IDENTITY ??
    mac.bundle?.macOS?.signingIdentity ??
    base.bundle?.macOS?.signingIdentity;
  if (!release) {
    await mkdir(dirname(resolve(bundle, agent)), { recursive: true });
    await copyFile(agentBinary, resolve(bundle, agent));
    await chmod(resolve(bundle, agent), 0o755);
    const stamp = Bun.spawnSync(
      [
        ...['/usr/bin/plutil', '-replace', 'Nu9veBuildDate', '-string'],
        ...[new Date().toISOString(), resolve(bundle, 'Contents/Info.plist')],
      ],
      { stdout: 'inherit', stderr: 'inherit' },
    );
    if (stamp.exitCode !== 0) process.exit(stamp.exitCode ?? 1);
  }
  const command = [
    'python3',
    '-I',
    resolve(root, 'vendor/nu9ve-core/scripts/nu9ve_sign.py'),
    release ? 'release' : 'sign',
    bundle,
    '--inner',
    agent,
    '--team-requirement',
    agent,
    '--entitlements',
    resolve(root, 'src-tauri/curado.entitlements'),
    '--team-requirement',
    '.',
  ];
  if (release)
    command.push(
      ...['--product', 'curado', '--out', resolve(root, 'releases')],
      ...['--profile', process.env.CURADO_NOTARY_PROFILE ?? 'nu9ve-notary'],
    );
  if (identity && identity !== '-') command.push('--identity', identity);
  const sign = Bun.spawnSync(command, { stdout: 'inherit', stderr: 'inherit' });
  if (sign.exitCode !== 0) process.exit(sign.exitCode ?? 1);
  if (!release)
    console.log(
      'macOS bundle signed and verified. A development signature does not imply notarization.',
    );
}
