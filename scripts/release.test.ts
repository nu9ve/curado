import { describe, expect, test } from 'bun:test';
import { existsSync } from 'node:fs';
import { checkBuildMetadata } from './sign-local';
import { candidateLabel } from './candidate-mac';
import config from '../src-tauri/tauri.conf.json';
import { carried } from './build-installer';
import { macFlags } from './build-mac';
import { checkPaths } from './check-mac-installer';
import { complete, notices, visualCpp, type Part } from './notices';
import { contrast } from '../src/lib/theme';
import layout from '../installer/macos/window.json';

const part = (over: Partial<Part>): Part => ({
  ...{ name: 'a', version: '1.0.0', license: 'MIT', source: 'https://example.com/a' },
  ...{ authors: [], texts: ['The text of a'] },
  ...over,
});

describe('candidate identity', () => {
  test('the app version is numeric and matches both package managers and the lock', async () => {
    const source = (file: string) => Bun.file(new URL('../' + file, import.meta.url)).text();
    expect(config.version).toMatch(/^\d+\.\d+\.\d+$/);
    expect(JSON.parse(await source('package.json')).version).toBe(config.version);
    for (const file of ['src-tauri/Cargo.toml', 'Cargo.lock']) {
      expect((await source(file)).match(/^name = "curado"\r?\nversion = "([^"]+)"/m)?.[1]).toBe(
        config.version,
      );
    }
  });
  test('a marked bundle cannot be promoted or reused by the signing step', () => {
    const local = { CuradoCandidate: '0.3.0-rc.1' };
    expect(() => checkBuildMetadata(local, true)).toThrow('local candidate');
    expect(() => checkBuildMetadata({}, true, '1')).toThrow('local candidate');
    expect(() => checkBuildMetadata(local, false)).toThrow('Stale');
    expect(() => checkBuildMetadata({ Nu9veBuildID: 'old' }, false)).toThrow('Stale');
    expect(() => checkBuildMetadata({}, false, '1')).not.toThrow();
    expect(() => checkBuildMetadata({ Nu9veBuildID: 'current' }, true)).not.toThrow();
  });
  test('the local RC label cannot become a path or a platform version', () => {
    expect(candidateLabel('0.3.0', '1')).toBe('0.3.0-rc.1');
    expect(() => candidateLabel('0.3.0-rc.1', '2')).toThrow();
    for (const invalid of ['', '0', '01', '../2', 'release', '-1', '1.2'])
      expect(() => candidateLabel('0.3.0', invalid)).toThrow();
  });
});

describe('third-party notices', () => {
  test('a part without its text takes its repository’s, or its declared license', () => {
    const [, sibling, mpl, mit] = complete([
      part({ texts: ['Mozilla Public License Version 2.0'], license: 'MPL-2.0' }),
      part({ name: 'b', texts: [] }),
      part({ name: 'c', texts: [], license: 'MPL-2.0', source: 'https://example.com/c' }),
      part({
        name: 'd',
        texts: [],
        authors: ['Ana <a@example.com>'],
        source: 'https://example.com/d',
      }),
    ]);
    expect(sibling.texts).toEqual(['Mozilla Public License Version 2.0']);
    expect(mpl.texts).toEqual(['Mozilla Public License Version 2.0']);
    expect(mit.texts[0]).toContain('Copyright (c) Ana\n');
  });
  test('an unknown license stops the build', () => {
    for (const license of ['', 'GPL-3.0', 'MIT AND BSD-3-Clause'])
      expect(() => complete([part({ license, texts: [] })])).toThrow('no license text');
  });
  test('MPL parts say where their source is, and equal texts appear once', () => {
    const text = notices([
      part({}),
      part({ name: 'b' }),
      part({}),
      part({ name: 'm', version: '0.5.5', license: 'MPL-2.0', texts: ['MPL'] }),
    ]);
    expect(text).toContain('https://static.crates.io/crates/m/m-0.5.5.crate');
    expect(text.split('The text of a')).toHaveLength(2);
    expect(text).toContain('a 1.0.0, b 1.0.0');
  });
  test('the Visual C++ runtime goes with the terms that Microsoft asks for', async () => {
    const [runtime] = complete([visualCpp()]);
    expect(runtime.texts[0]).toStartWith('Microsoft Visual C++ Runtime. Copyright (c) Microsoft');
    const setup = new URL('../installer/windows/Curado.Setup/CuradoSetup.cs', import.meta.url);
    const page = runtime.texts[0].match(/https:\/\/(\S+?)\/?$/)![1];
    expect((await Bun.file(setup).text()).split(page)).toHaveLength(2);
  });
});

describe('the disk image window', () => {
  test('its picture is twice the size window.json says', async () => {
    const bytes = await Bun.file(
      new URL(`../installer/macos/${layout.background}`, import.meta.url),
    ).bytes();
    const view = new DataView(bytes.buffer, bytes.byteOffset);
    expect([view.getUint32(16), view.getUint32(20)]).toEqual(layout.size.map((v) => v * 2));
  });
  test('Finder’s names read on the plate in black and in white', () => {
    expect(contrast('#d6336f', '#ffffff')).toBeGreaterThan(4.5);
    expect(contrast('#d6336f', '#000000')).toBeGreaterThan(4.5);
  });
  test('the icon and its name stay out of the part Finder’s bars can hide', () => {
    const y = layout.app[1];
    expect(y + layout.icon / 2 + 3 + layout.text * 1.35).toBeLessThan(layout.size[1] - 64);
  });
  test('only the app is there: a double click opens its installer', () => {
    expect(layout).not.toHaveProperty('applications');
  });
});

describe('Mac distribution paths', () => {
  const home = '/Users/Example Person';
  const checkout = home + '/code/curado';
  test('Rust flags keep spaces and map the more specific checkout last', () => {
    const flags = macFlags({ RUSTFLAGS: '-C opt-level=3' }, home, checkout).split('\x1f');
    expect(flags).toEqual([
      '-C',
      'opt-level=3',
      `--remap-path-prefix=${home}=home`,
      `--remap-path-prefix=${checkout}=curado`,
      '-Clink-arg=-Wl,-S',
    ]);
    const encoded = '-L/extra path\x1f-Copt-level=2';
    expect(
      macFlags({ CARGO_ENCODED_RUSTFLAGS: encoded, RUSTFLAGS: '-Dwarnings' }, home, checkout),
    ).toStartWith(encoded + '\x1f--remap');
  });
  test('a home or external checkout path in a binary stops distribution', () => {
    for (const encoding of ['utf8', 'utf16le'] as const)
      for (const folder of [home, '/Volumes/Build']) {
        const bytes = Buffer.from('\0' + folder + '/src/main.rs\0', encoding);
        expect(() => checkPaths(bytes, 'curado', home, '/Volumes/Build')).toThrow(
          'Local build path',
        );
      }
    checkPaths(Buffer.from('curado/src/main.rs'), 'curado', home, checkout);
  });
});

describe('the Mac installer', () => {
  const source = (path: string) => Bun.file(new URL(`../${path}`, import.meta.url)).text();
  test('it carries only files of this repository and the generated icons', () => {
    for (const path of Object.values(carried))
      expect(
        path.startsWith('target/brand-icons/') ||
          existsSync(new URL(`../${path}`, import.meta.url)),
      ).toBe(true);
    for (const style of ['curado', 'sonidero'])
      for (const name of ['calma.m4a', 'lleno.m4a', 'efectos.m4a', 'AppIcon.icns'])
        expect(carried).toHaveProperty([`${style}/${name}`]);
  });
  test('it never closes curado, which may be playing', async () => {
    const words = await source('installer/macos/Installer/CuradoInstaller.swift');
    expect(words).toContain('install.running() == nil ? nil : open(say)');
    expect(words).not.toMatch(/terminate|kill\(/);
  });
  test('the two search name lists agree and keep curado as the display name', async () => {
    const plist = await source('src-tauri/Info.plist');
    const group = plist.match(
      /<key>CFBundleAlternateNames<\/key>\s*<array>([\s\S]*?)<\/array>/,
    )![1];
    const names = [...group.matchAll(/<string>(.*?)<\/string>/g)].map((match) => match[1]);
    expect(names).toEqual(['BeatBender', 'Beat Bender', 'BendBeat', 'Bend Beat']);
    expect(plist.match(/<key>MDItemKeywords<\/key>\s*<string>(.*?)<\/string>/)?.[1]).toBe(
      names.join(', '),
    );
  });
  test('it speaks the languages curado declares, and each text has both', async () => {
    const plist = await source('src-tauri/Info.plist');
    expect(plist).toMatch(
      /CFBundleLocalizations<\/key>\s*<array>\s*<string>es<\/string>\s*<string>en</,
    );
    const words = await source('installer/macos/Installer/CuradoInstaller.swift');
    expect(words).toContain('language: say');
    expect(words.match(/StageFact\("(?!Internet")/)).toBeNull();
  });
  test('curado and its installer agree on how to open without installing', async () => {
    const rust = await source('src-tauri/src/self_install.rs');
    const swift = await source('installer/macos/Installer/CuradoInstaller.swift');
    for (const text of ['--no-install', 'CURADO_INSTALLER'])
      for (const code of [rust, swift]) expect(code).toContain(`"${text}"`);
    expect(rust).toContain('"curado-installer"');
    const shared = await source('vendor/nu9ve-core/swift/Sources/Nu9veStage/SelfInstall.swift');
    expect(shared).toContain('how.createsNewApplicationInstance = true');
    expect(shared).toContain('how.arguments = ["--no-install"]');
    expect(shared).toContain('openApplication(at: target, configuration: how)');
  });
});
