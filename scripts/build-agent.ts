import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
/**
 * Builds the suite's agent (`nu9ve`, nu9ve-agent-v1 §3.2) from the pinned core, with the core's own
 * compiler and agent/Cargo.lock. `desktop:build` runs it; sign-local.ts puts the binary in the bundle.
 */
export const root = resolve(import.meta.dir, '..');
export function agentTarget(platform: NodeJS.Platform, arch: string) {
  if (platform === 'win32' && arch === 'x64')
    return { triple: 'x86_64-pc-windows-msvc', cargo: 'cargo.exe', separator: ';' };
  if (platform === 'darwin' && (arch === 'arm64' || arch === 'x64'))
    return {
      triple: (arch === 'arm64' ? 'aarch64' : 'x86_64') + '-apple-darwin',
      cargo: 'cargo',
      separator: ':',
    };
  throw new Error('The bundled agent requires macOS or x64 Windows.');
}
export const agentBinary = join(
  root,
  'agent/target/release',
  process.platform === 'win32' ? 'nu9ve.exe' : 'nu9ve',
);

if (import.meta.main) {
  const target = agentTarget(process.platform, process.arch);
  const pinned = await Bun.file(join(root, 'vendor/nu9ve-core/rust/rust-toolchain.toml')).text();
  const channel = pinned.match(/^channel = "([^"]+)"/m)?.[1];
  if (!channel) throw new Error('No channel in the pinned rust-toolchain.toml');

  // By path: `cargo +<version>` can pick up Homebrew's tools.
  const bin = join(homedir(), '.rustup/toolchains', channel + '-' + target.triple, 'bin');
  if (!(await Bun.file(join(bin, target.cargo)).exists()))
    throw new Error(`Missing the core's Rust compiler: rustup toolchain install ${channel}`);
  const build = Bun.spawnSync(
    [
      join(bin, target.cargo),
      ...['build', '--release', '--locked', '--manifest-path', 'agent/Cargo.toml'],
      ...['-p', 'nu9ve-mcp', '--bin', 'nu9ve'],
    ],
    {
      cwd: root,
      // The app's oldest macOS, and a target of its own whatever the caller uses.
      env: {
        ...process.env,
        PATH: bin + target.separator + process.env.PATH,
        ...(process.platform === 'darwin' ? { MACOSX_DEPLOYMENT_TARGET: '12.0' } : {}),
        CARGO_TARGET_DIR: join(root, 'agent/target'),
      },
      stdout: 'inherit',
      stderr: 'inherit',
    },
  );
  if (build.exitCode !== 0) process.exit(build.exitCode ?? 1);
  const probe = Bun.spawnSync([agentBinary, '--version']);
  if (probe.exitCode !== 0) throw new Error('Could not run the built agent.');
  const version = probe.stdout.toString().trim();
  console.log(`Suite agent built: ${version}`);
}
