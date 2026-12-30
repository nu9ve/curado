import { describe, expect, test } from 'bun:test';
import { complete, notices, visualCpp, type Part } from './notices';
import { contrast } from '../src/lib/theme';
import layout from '../installer/macos/window.json';

const part = (over: Partial<Part>): Part => ({
  ...{ name: 'a', version: '1.0.0', license: 'MIT', source: 'https://example.com/a' },
  ...{ authors: [], texts: ['The text of a'] },
  ...over,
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
  test('icons and names stay out of the part Finder’s bars can hide', () => {
    for (const [, y] of [layout.app, layout.applications])
      expect(y + layout.icon / 2 + 3 + layout.text * 1.35).toBeLessThan(layout.size[1] - 64);
  });
});
