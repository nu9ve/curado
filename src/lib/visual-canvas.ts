import type { VisualSettings } from './visualizer';
import { getSnapshot } from './bridge';
import { rgb } from './theme';
import { currentPalette } from './theme-store';

// A reduced, scope-driven interpretation of the same scene list for hosts without Metal.
// This reads only the native snapshot. The browser preview has no audio source.
export function drawVisual(
  canvas: HTMLCanvasElement,
  time: number,
  v: VisualSettings,
  camera: number[],
  style: string,
  moving: boolean,
) {
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  const w = canvas.clientWidth,
    h = canvas.clientHeight;
  if (!w || !h) return;
  const dpr = Math.min(devicePixelRatio, 1.5, Math.sqrt(960000 / (w * h)));
  // Scale the drawing coordinates through a fixed backing store in flight.
  const width = moving ? 640 : Math.round(w * dpr),
    height = moving ? 400 : Math.round(h * dpr);
  if (canvas.width !== width) canvas.width = width;
  if (canvas.height !== height) canvas.height = height;
  ctx.setTransform(width / w, 0, 0, height / h, 0, 0);

  const colors = currentPalette();
  const tint = rgb(colors.accent);
  const color = [tint, [tint[2], 0.72, 0.98], [1, 0.58, 0.17], [0.76, 0.3, 1]][v.palette];
  const alt =
    style === 'minimal'
      ? tint
      : style === 'gothic'
        ? [0.54, 0.24, 0.8]
        : style === 'y2k'
          ? [0.25, 0.88, 1]
          : [color[1], color[2], color[0]];
  ctx.fillStyle = '#080911';
  ctx.fillRect(0, 0, w, h);
  const audio = getSnapshot().audio;
  const energy = Math.min(1, (audio?.rms ?? 0) * v.sensitivity * 3);
  const wave = audio?.waveform ?? [];
  const scale = Math.min(w, h) * 0.48;
  ctx.translate(w * 0.5 + camera[0] * scale * 0.2, h * 0.5 + camera[1] * scale * 0.2);
  ctx.globalCompositeOperation = 'lighter';
  const scene = v.scene;
  const rows = w < 160 ? 12 : 32;
  for (let i = 0; i < rows; i++) {
    const f = i / rows,
      phase = f * Math.PI * 2;
    const mix = 0.5 + 0.5 * Math.cos(time * 0.48 + phase);
    const c = color.map((x, j) => Math.round(255 * (x * (1 - mix) + alt[j] * mix)));
    ctx.strokeStyle = 'rgba(' + c.join(',') + ',' + (0.12 + 0.22 * v.glow) + ')';
    ctx.lineWidth = scene === 9 ? scale * 0.032 : style === 'pixel' ? 2 : 1;
    ctx.beginPath();
    for (let j = 0; j <= 128; j++) {
      const a = (j * Math.PI) / 64,
        z = j / 64 - 1;
      const sample = (wave[Math.floor(j / 2) % 64] ?? 0) * v.sensitivity;
      let r = 0.25 + 0.55 * f + 0.1 * energy,
        x = r * Math.cos(a),
        y = r * Math.sin(a);
      if (scene === 0 || scene === 3 || scene === 9) {
        x = ((z * w) / Math.max(h, 1)) * 1.4;
        y =
          (f - 0.5) * (scene === 0 ? 1.6 : 0.75) +
          Math.sin(x * (scene === 9 ? 2 : 4) + phase + time) * (0.16 + 0.28 * energy) +
          0.18 * sample;
        if (scene === 0) {
          x *= 0.55 + f;
          y += 0.25;
        }
        if (scene === 9) y += 0.17 * Math.sin(3 * x + y + time * 0.6);
      } else if (scene === 6) {
        x = z * 1.65;
        y = 0.6 - 0.8 * f - (j % 4 < 2 ? 0.08 + Math.abs(sample) + energy * 0.25 : 0);
      } else if (scene === 2 || scene === 4) {
        r = 0.06 + ((f + time * 0.09) % 1) * 1.5 + energy * 0.12;
        const b = scene === 4 ? (Math.round((a * 4) / Math.PI) * Math.PI) / 4 : a;
        x = r * Math.cos(b + time * 0.22 + f);
        y = r * Math.sin(b + time * 0.22 + f);
      } else if (scene === 8) {
        r = 0.51 + 0.19 * Math.cos(a * 3 + time) + 0.12 * Math.sin(phase) + sample * 0.08;
        x = r * Math.cos(2 * a + time * 0.23);
        y = r * Math.sin(2 * a + time * 0.23) + 0.1 * Math.cos(phase);
      } else if (scene === 1) {
        y *= Math.sin(phase + time * 0.55);
        y += x * 0.28;
      } else {
        r +=
          scene === 5
            ? sample * 0.32
            : Math.sin(7 * a + phase + time) * (0.11 + energy * 0.13) + 0.03 * sample;
        x = r * Math.cos(a);
        y = r * Math.sin(a);
      }
      if (j === 0) ctx.moveTo(x * scale, y * scale);
      else ctx.lineTo(x * scale, y * scale);
    }
    ctx.stroke();
  }
  ctx.globalCompositeOperation = 'source-over';
}
