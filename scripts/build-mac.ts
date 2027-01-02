/** Build the player and the bundled agent with the same path policy as the Windows download. */
import { homedir } from 'node:os';
import { resolve } from 'node:path';

const root = resolve(import.meta.dir, '..');

export function macFlags(env: NodeJS.ProcessEnv, home: string, checkout: string) {
  const prior =
    env.CARGO_ENCODED_RUSTFLAGS ?? env.RUSTFLAGS?.split(/ +/).filter(Boolean).join('\x1f');
  // Rust uses the last matching prefix. Darwin's linker also records absolute object paths in debug maps.
  return [
    ...(prior ? [prior] : []),
    `--remap-path-prefix=${home}=home`,
    `--remap-path-prefix=${checkout}=curado`,
    '-Clink-arg=-Wl,-S',
  ].join('\x1f');
}

if (import.meta.main) {
  const env = { ...process.env };
  if (process.platform === 'darwin') env.CARGO_ENCODED_RUSTFLAGS = macFlags(env, homedir(), root);
  const result = Bun.spawnSync(['bun', 'run', 'desktop:bundle'], {
    cwd: root,
    env,
    stdio: ['inherit', 'inherit', 'inherit'],
  });
  process.exit(result.exitCode ?? 1);
}
