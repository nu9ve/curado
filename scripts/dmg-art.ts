/**
 * The picture of the macOS disk image: curado's turntable, the one its Windows setup draws
 * (installer/windows/Curado.Setup/RecordScene.cs), standing still, with only the app on the record's label.
 * A double click opens it, and curado installs itself (installer/macos/Installer).
 *
 *   bun scripts/dmg-art.ts           write installer/macos/window@2x.png
 *   bun scripts/dmg-art.ts --check   fail if the committed picture is out of date
 *
 * Where the icon goes is in installer/macos/window.json, which nu9ve_dmg.py reads too. Finder writes
 * its name in black or white, as the person's appearance asks, so it sits on `plate`: a flat tone
 * that reads with either. Whoever shows Finder's tab and status bars loses the last 64 points, so only the
 * signature is there. Needs ImageMagick for the words, as the icons do.
 */
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { bayer } from '../src/lib/dither';
import { Canvas, decodeGrayPng, png, stamp } from './installer-art';
import layout from '../installer/macos/window.json';

type RGB = [number, number, number];
const root = join(import.meta.dir, '..');
const OUT = join(root, 'installer/macos', layout.background);
const FONT = join(root, 'src-tauri/windows/Jersey15-Regular.ttf');

/** Points per dot, and pixels per dot in a picture made at twice the size. */
const DOT = 2;
const UNIT = DOT * 2;
const W = layout.size[0] / DOT;
const H = layout.size[1] / DOT;

const hex = (value: number): RGB => [value >> 16, (value >> 8) & 255, value & 255];
const color = {
  room: hex(0x140616),
  back: hex(0x1d0b1e),
  accent: hex(0xff5d93),
  high: hex(0xfff0f6),
  dark: hex(0x0c030d),
  base: hex(0x3a1440),
  block: hex(0x8f6bff),
  plate: hex(0xd6336f),
  plateEdge: hex(0xff8db2),
};

/** The letters of the name, as the Windows setup draws them. */
const GLYPHS: Record<string, string[]> = {
  c: '..#######.. .#########. ####...#### ###.....### ###........ ###........ ###........ ###........ ###.....### ####...#### .#########. ..#######..'.split(
    ' ',
  ),
  u: '###.....### ###.....### ###.....### ###.....### ###.....### ###.....### ###.....### ###.....### ###.....### ####...#### .########## ..#####.###'.split(
    ' ',
  ),
  r: '###..#####. ###.####### #######.### #####...### ####....... ###........ ###........ ###........ ###........ ###........ ###........ ###........'.split(
    ' ',
  ),
  a: '..#######.. .#########. ###.....### ........### ..######### .########## ####....### ###.....### ###.....### ####...#### .########## ..#####.###'.split(
    ' ',
  ),
  d: '........### ........### ........### ........### ........### ........### ..#####.### .########## ####...#### ###.....### ###.....### ###.....### ###.....### ###.....### ###.....### ####...#### .########## ..#####.###'.split(
    ' ',
  ),
  o: '..#######.. .#########. ####...#### ###.....### ###.....### ###.....### ###.....### ###.....### ###.....### ####...#### .#########. ..#######..'.split(
    ' ',
  ),
};

const hash = (a: number, b: number) => {
  const s = Math.sin(a * 127.1 + b * 311.7) * 43758.5453;
  return s - Math.floor(s);
};
const clamp = (v: number) => Math.max(0, Math.min(1, v));

// In dots from here on.
const disc = {
  x: layout.app[0] / DOT,
  y: layout.app[1] / DOT + 7,
  r: 101,
  label: 53,
};

function room(canvas: Canvas) {
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const glow = clamp(1 - Math.hypot(x - disc.x, y - disc.y) / 210) ** 2 * 0.5;
      canvas.block(x, y, UNIT, glow > bayer(x, y) ? color.back : color.room);
    }
}

/** The dust leaves the record. */
function dust(canvas: Canvas) {
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const away = Math.hypot(x - disc.x, y - disc.y) - disc.r;
      if (away <= 0 || away >= 26) continue;
      const lane = Math.floor((Math.atan2(y - disc.y, x - disc.x) / (Math.PI * 2) + 0.5) * 420);
      const odd = ((x ^ y) & 1) === 0 ? 1 : 0.35;
      if (hash(lane, Math.floor(away)) < 0.42 * Math.exp(-away / 7) * odd)
        canvas.block(x, y, UNIT, hash(x, y) > 0.86 ? color.high : color.accent);
    }
}

function record(canvas: Canvas) {
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const dx = x + 0.5 - disc.x;
      const dy = y + 0.5 - disc.y;
      const r = Math.hypot(dx, dy);
      if (r > disc.r) continue;
      const th = bayer(x, y);
      if (r < disc.label) {
        canvas.block(x, y, UNIT, r > disc.label - 2 ? color.plateEdge : color.plate);
        continue;
      }
      const angle = Math.atan2(dy, dx) / (Math.PI * 2) + 0.5;
      const ring = Math.floor((r - disc.label) / 1);
      const d = Math.abs((((((angle - 0.11) * 2) % 1) + 1.5) % 1) - 0.5);
      const shine = Math.max(0, 1 - d * 5.5);
      const grain = hash(ring >> 1, Math.floor(angle * 256) >> 1);
      const level =
        ring % 9 === 0
          ? 0.02
          : 0.06 + shine * shine * 0.74 + grain * grain * 0.34 + (r > disc.r - 2 ? 0.6 : 0);
      const lit = level > 0.72 && th < level - 0.62 ? color.high : color.accent;
      canvas.block(x, y, UNIT, level > th ? lit : color.dark);
    }
}

/** The arm rests outside: nothing plays until curado is installed. */
function arm(canvas: Canvas) {
  const line = (x0: number, y0: number, x1: number, y1: number, half: number, c: RGB) => {
    const length = Math.hypot(x1 - x0, y1 - y0);
    for (let y = 0; y < H; y++)
      for (let x = 0; x < W; x++) {
        const t = clamp(((x + 0.5 - x0) * (x1 - x0) + (y + 0.5 - y0) * (y1 - y0)) / length ** 2);
        if (Math.hypot(x + 0.5 - x0 - t * (x1 - x0), y + 0.5 - y0 - t * (y1 - y0)) <= half)
          canvas.block(x, y, UNIT, c);
      }
  };
  const metal = hex(0xd9d3ea);
  const shadow = hex(0x9088a8);
  const [px, py] = [W - 20, 26];
  const [ex, ey] = [W - 14, 150];
  const [hx, hy] = [W - 27, 184];
  for (const [half, c, off] of [
    [4, color.dark, 0],
    [2.5, shadow, 0],
    [1.5, metal, -0.5],
  ] as const) {
    line(px + off, py, ex + off, ey, half, c);
    line(ex + off, ey, hx + off, hy, half, c);
  }
  line(hx + 1, hy - 1, hx - 5, hy + 13, 5.5, color.dark);
  line(hx + 1, hy - 1, hx - 5, hy + 13, 3.8, color.accent);
  line(hx - 4, hy + 6, hx, hy + 8, 0.7, color.high);
  for (const [r, c] of [
    [13, color.dark],
    [11, color.base],
    [6.5, color.dark],
    [5, metal],
  ] as const)
    line(px, py, px, py + 0.01, r, c);
}

/** «curado» in letters with depth, lit from above. */
function name(canvas: Canvas, left: number, foot: number) {
  const solid = new Map<string, number>();
  [...'curado'].forEach((letter, j) =>
    GLYPHS[letter].forEach((row, a) =>
      [...row].forEach((cell, b) => {
        if (cell !== '#') return;
        for (let k = 0; k < 4; k++) {
          const y = foot + (a - GLYPHS[letter].length) * 2 + (k >> 1);
          solid.set(`${left + j * 24 + b * 2 + (k & 1)},${y}`, (y - foot) / 24 + 1);
        }
      }),
    ),
  );
  const cells = [...solid].map(([at, face]) => [...at.split(',').map(Number), face]);
  for (const [x, y] of cells)
    for (let d = 0; d <= 5; d++)
      for (let a = -2; a <= 2; a++)
        for (let b = -2; b <= 2; b++)
          if (a * a + b * b < 7) canvas.block(x + d + b, y + d + a, UNIT, color.dark);
  for (let d = 5; d >= 1; d--)
    for (const [x, y] of cells)
      canvas.block(
        x + d,
        y + d,
        UNIT,
        1 - (d / 5) * 0.62 > bayer(x + d, y + d) ? color.block : color.dark,
      );
  for (const [x, y, face] of cells)
    canvas.block(x, y, UNIT, face * 0.95 - 0.22 > bayer(x, y) ? color.accent : color.high);
}

/** A line in Jersey 15, whose own grid is 27 dots to the em, each dot `unit` pixels. */
function words(canvas: Canvas, text: string, left: number, top: number, unit: number, c: RGB) {
  const drawn = Bun.spawnSync([
    'magick',
    ...['-background', 'black', '-fill', 'white', '-font', FONT, '-pointsize', '27', '+antialias'],
    ...[
      `label:${text}`,
      '-colorspace',
      'Gray',
      '-depth',
      '8',
      '-define',
      'png:color-type=0',
      'png:-',
    ],
  ]);
  if (drawn.exitCode !== 0) throw new Error(`magick: ${drawn.stderr.toString()}`);
  const ink = decodeGrayPng(new Uint8Array(drawn.stdout));
  for (let y = 0; y < ink.h; y++)
    for (let x = 0; x < ink.w; x++)
      if (ink.data[y * ink.w + x] > 127)
        for (let dy = 0; dy < unit; dy++)
          for (let dx = 0; dx < unit; dx++)
            canvas.set(left * 2 + x * unit + dx, top * 2 + y * unit + dy, c);
}

export function picture(): Canvas {
  const canvas = new Canvas(W * UNIT, H * UNIT, color.room);
  room(canvas);
  dust(canvas);
  record(canvas);
  arm(canvas);
  name(canvas, 14, 76);
  // One picture for everyone, so it says it in both languages.
  words(canvas, 'Doble clic', 28, 186, 4, color.high);
  words(canvas, 'para instalar', 28, 230, 4, color.high);
  words(canvas, 'Double click to install', 28, 288, 2, color.plateEdge);
  const signature = decodeGrayPng(readFileSync(join(root, 'src-tauri/windows/nu9ve.png')));
  stamp(canvas, signature, 130, 838, hex(0x8c4478), 56);
  return canvas;
}

if (import.meta.main) {
  const made = png(picture());
  if (process.argv.includes('--check')) {
    const kept = Bun.file(OUT);
    if (!(await kept.exists()) || Buffer.compare(Buffer.from(await kept.bytes()), made) !== 0) {
      console.error('installer/macos is out of date: run `bun scripts/dmg-art.ts`');
      process.exit(1);
    }
    console.log('The disk image picture matches its generator.');
  } else {
    await Bun.write(OUT, made);
    console.log(`${OUT}: ${(made.length / 1024).toFixed(0)} KiB`);
  }
}
