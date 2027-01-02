import { chmod, copyFile, mkdir } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { agentBinary } from './build-agent';
import { carry, program } from './build-installer';
import { candidateLabel } from './candidate-mac';

/** A new source file can affect the build even before it is staged. */
export function cleanCommit(root: string): string | null {
  const git = (...args: string[]) => Bun.spawnSync(['git', ...args], { cwd: root });
  const status = git('status', '--porcelain', '--untracked-files=normal');
  if (status.exitCode !== 0 || status.stdout.toString().trim()) return null;
  const head = git('rev-parse', '--verify', 'HEAD');
  return head.exitCode === 0 ? head.stdout.toString().trim() || null : null;
}

export function checkBuildMetadata(
  fields: Record<string, unknown>,
  release: boolean,
  sequence?: string,
) {
  if (release && (sequence !== undefined || 'CuradoCandidate' in fields))
    throw new Error('Rebuild without the local candidate marker for distribution.');
  if (!release && ('CuradoCandidate' in fields || 'Nu9veBuildID' in fields))
    throw new Error('Stale build metadata. Rebuild the bundle before signing.');
}

/**
 * Signs the macOS bundle with the suite's nu9ve_sign.py (nu9ve/core practices §2.1, ADR-041):
 * hardened runtime, the camera entitlement and a designated requirement by team, so macOS keeps
 * the camera grant from one build to the next. The identity is CURADO_SIGNING_IDENTITY, then
 * APPLE_SIGNING_IDENTITY or Tauri's signingIdentity, then NU9VE_SIGN_IDENTITY, then the only
 * «Apple Development» identity in the keychain; without one it falls back to ad hoc and says so.
 *
 * Before signing it finishes the bundle: the suite's agent in Contents/Helpers (ADR-057) and the installer
 * beside curado (ADR-061), signed inside out by the same team, and the build date and commit a release needs in Info.plist. A checkout with
 * changes stamps no commit, and a release refuses it: nobody could build that one again.
 *
 * `--release` (`bun run desktop:release`) then signs that bundle with Developer ID, notarizes it and
 * leaves the .dmg, with the window of installer/macos, its sha256 and the manifest in releases/ (practices
 * §2.2). It publishes nothing, and
 * nu9ve_sign.py refuses it without a «Developer ID Application» certificate. The notary profile is
 * CURADO_NOTARY_PROFILE, or `nu9ve-notary`.
 */
if (import.meta.main && process.platform === 'darwin') {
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
  const plist = resolve(bundle, 'Contents/Info.plist');
  const sequence = process.env.CURADO_LOCAL_RC;
  const metadata = Bun.spawnSync(['/usr/bin/plutil', '-convert', 'json', '-o', '-', plist]);
  if (metadata.exitCode !== 0) throw new Error('Cannot read Info.plist');
  checkBuildMetadata(JSON.parse(metadata.stdout.toString()), release, sequence);
  if (!release) {
    await mkdir(dirname(resolve(bundle, agent)), { recursive: true });
    await copyFile(agentBinary, resolve(bundle, agent));
    await chmod(resolve(bundle, agent), 0o755);
    await carry(bundle);
    await chmod(resolve(bundle, program), 0o755);
    const stamps = [['Nu9veBuildDate', new Date().toISOString()]];
    if (sequence !== undefined)
      stamps.push(['CuradoCandidate', candidateLabel(base.version, sequence)]);
    const commit = cleanCommit(root);
    if (commit) stamps.push(['Nu9veBuildID', commit]);
    else console.warn('This checkout has changes: the build names no commit.');
    for (const [key, value] of stamps) {
      const stamp = Bun.spawnSync(
        [
          ...['/usr/bin/plutil', '-replace', key, '-string', value],
          resolve(bundle, 'Contents/Info.plist'),
        ],
        { stdout: 'inherit', stderr: 'inherit' },
      );
      if (stamp.exitCode !== 0) process.exit(stamp.exitCode ?? 1);
    }
  } else {
    const stamped = Bun.spawnSync([
      ...['/usr/bin/plutil', '-extract', 'Nu9veBuildID', 'raw', '-o', '-'],
      resolve(bundle, 'Contents/Info.plist'),
    ]);
    const commit = cleanCommit(root);
    if (!commit || stamped.stdout.toString().trim() !== commit) {
      console.error('A release is built from a commit without changes: commit, then build again.');
      process.exit(1);
    }
  }
  const command = [
    'python3',
    '-I',
    resolve(root, 'vendor/nu9ve-core/scripts/nu9ve_sign.py'),
    release ? 'release' : 'sign',
    bundle,
    '--inner',
    agent,
    '--inner',
    program,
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
      ...['--window', resolve(root, 'installer/macos')],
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
