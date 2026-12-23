// A texture's empty background filled with the colour of the nearest painted texel, so what
// a filtered or distant lookup picks up over the edge of a seam is coat, not black.
export function pad(pixels, width, height, channels, parts) {
  const inside = new Uint8Array(width * height);
  for (const part of parts) {
    const uv = part.getAttribute('TEXCOORD_0'), ix = part.getIndices().getArray();
    const at = (i) => { const [u, v] = uv.getElement(ix[i], []); return [u * width - 0.5, v * height - 0.5]; };
    for (let t = 0; t + 2 < ix.length; t += 3) cover(inside, width, height, at(t), at(t + 1), at(t + 2));
  }
  let edge = [];
  for (let i = 0; i < inside.length; i++) if (inside[i]) edge.push(i);
  while (edge.length) {
    const next = [];
    for (const i of edge) {
      const x = i % width, y = (i / width) | 0;
      for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
        const X = x + dx, Y = y + dy, j = Y * width + X;
        if (X < 0 || Y < 0 || X >= width || Y >= height || inside[j]) continue;
        inside[j] = 1;
        for (let c = 0; c < 3; c++) pixels[j * channels + c] = pixels[i * channels + c];
        next.push(j);
      }
    }
    edge = next;
  }
}

function cover(inside, width, height, a, b, c) {
  const area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
  if (Math.abs(area) < 1e-9) return;
  const x0 = Math.max(0, Math.ceil(Math.min(a[0], b[0], c[0]))), x1 = Math.min(width - 1, Math.floor(Math.max(a[0], b[0], c[0])));
  const y0 = Math.max(0, Math.ceil(Math.min(a[1], b[1], c[1]))), y1 = Math.min(height - 1, Math.floor(Math.max(a[1], b[1], c[1])));
  for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
    const u = ((b[0] - x) * (c[1] - y) - (b[1] - y) * (c[0] - x)) / area;
    const v = ((c[0] - x) * (a[1] - y) - (c[1] - y) * (a[0] - x)) / area;
    if (u >= 0 && v >= 0 && u + v <= 1) inside[y * width + x] = 1;
  }
}
