// Writes the AVIF copies of a landing picture next to its JPEG, at each width of `avifWidths`
// (src/avifWidths.ts), with avifenc of libavif. Set AVIFENC to its path when it is not on PATH,
// for example from `nix shell nixpkgs#libavif`.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { crc32, deflateSync } from 'node:zlib';
import { avifWidths } from '../src/avifWidths.ts';

const AVIFENC = process.env.AVIFENC || 'avifenc';

/**
 * The pixels of `picture` reduced to `width`, each output pixel the mean of the area that it
 * covers, as the browser shows a larger image smaller.
 */
export function resize({ width, height, rgba }, to) {
  if (to === width) return { width, height, rgba };
  const toHeight = Math.round((height * to) / width);
  /** For each output index, the source indices and their shares of the output pixel. */
  const spans = (from, count) =>
    Array.from({ length: count }, (_, index) => {
      const start = (index * from) / count;
      const end = ((index + 1) * from) / count;
      const weights = [];
      for (let source = Math.floor(start); source < Math.ceil(end); source++) {
        weights.push([source, (Math.min(end, source + 1) - Math.max(start, source)) / (end - start)]);
      }
      return weights;
    });
  const columns = spans(width, to);
  const rows = spans(height, toHeight);
  const across = new Float32Array(to * height * 3);
  for (let y = 0; y < height; y++)
    columns.forEach((weights, x) => {
      for (const [source, share] of weights)
        for (let c = 0; c < 3; c++) across[(y * to + x) * 3 + c] += rgba[(y * width + source) * 4 + c] * share;
    });
  const out = new Uint8Array(to * toHeight * 4);
  rows.forEach((weights, y) => {
    for (let x = 0; x < to; x++) {
      const sum = [0, 0, 0];
      for (const [source, share] of weights) for (let c = 0; c < 3; c++) sum[c] += across[(source * to + x) * 3 + c] * share;
      for (let c = 0; c < 3; c++) out[(y * to + x) * 4 + c] = Math.round(sum[c]);
      out[(y * to + x) * 4 + 3] = 255;
    }
  });
  return { width: to, height: toHeight, rgba: out };
}

/** An RGB PNG of the pixels, the lossless input of avifenc. */
function png({ width, height, rgba }) {
  const chunk = (type, data) => {
    const length = Buffer.alloc(4);
    length.writeUInt32BE(data.length);
    const body = Buffer.concat([Buffer.from(type, 'ascii'), data]);
    const crc = Buffer.alloc(4);
    crc.writeUInt32BE(crc32(body));
    return Buffer.concat([length, body, crc]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header.set([8, 2, 0, 0, 0], 8);
  const lines = Buffer.alloc((width * 3 + 1) * height);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++)
      for (let c = 0; c < 3; c++) lines[y * (width * 3 + 1) + 1 + x * 3 + c] = rgba[(y * width + x) * 4 + c];
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(lines)),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

/**
 * Writes `<jpeg without .jpg>-<width>w.avif` for each width of `avifWidths(picture.width,
 * resize)`. The Grain pictures keep their grain only at a higher quality.
 */
export function writeAvif(jpeg, picture, { resize: smaller = true, quality = 62 } = {}) {
  const work = mkdtempSync(join(tmpdir(), 'grkit-avif-'));
  try {
    for (const width of avifWidths(picture.width, smaller)) {
      const input = join(work, `${width}.png`);
      writeFileSync(input, png(resize(picture, width)));
      const output = jpeg.replace(/\.jpg$/, `-${width}w.avif`);
      execFileSync(AVIFENC, ['-q', String(quality), '-s', '4', '-y', '420', '-j', 'all', input, output], {
        stdio: ['ignore', 'ignore', 'inherit'],
      });
    }
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}
