import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
/**
 * Builds the suite's agent (`nu9ve`, nu9ve-agent-v1 §3.2) from the pinned core, with the core's own
 * compiler and agent/Cargo.lock. `desktop:build` runs it; sign-local.ts puts the binary in the bundle.
 */
export const root = resolve(import.meta.dir, '..');
export const agentBinary = join(root, 'agent/target/release/nu9ve');

if (import.meta.main) {
  if (process.platform !== 'darwin') throw new Error('The agent is bundled only on macOS.');
  const pinned = await Bun.file(join(root, 'vendor/nu9ve-core/rust/rust-toolchain.toml')).text();
  const channel = pinned.match(/^channel = "([^"]+)"/m)?.[1];
  if (!channel) throw new Error('No channel in the pinned rust-toolchain.toml');
  const arch = process.arch === 'arm64' ? 'aarch64' : 'x86_64';
  // By path: `cargo +<version>` can pick up Homebrew's tools.
  const bin = join(homedir(), '.rustup/toolchains', `${channel}-${arch}-apple-darwin`, 'bin');
  if (!(await Bun.file(join(bin, 'cargo')).exists()))
    throw new Error(`Missing the core's Rust compiler: rustup toolchain install ${channel}`);
  const build = Bun.spawnSync(
    [
      join(bin, 'cargo'),
      ...['build', '--release', '--locked', '--manifest-path', 'agent/Cargo.toml'],
      ...['-p', 'nu9ve-mcp', '--bin', 'nu9ve'],
    ],
    {
      cwd: root,
      // The app's oldest macOS, and a target of its own whatever the caller uses.
      env: {
        ...process.env,
        PATH: `${bin}:${process.env.PATH}`,
        MACOSX_DEPLOYMENT_TARGET: '12.0',
        CARGO_TARGET_DIR: join(root, 'agent/target'),
      },
      stdout: 'inherit',
      stderr: 'inherit',
    },
  );
  if (build.exitCode !== 0) process.exit(build.exitCode ?? 1);
  const version = Bun.spawnSync([agentBinary, '--version']).stdout.toString().trim();
  console.log(`Suite agent built: ${version}`);
}
