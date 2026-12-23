// Rounder animals: every triangle cut in four, each new point lifted onto the curve the
// two ends' normals describe (the middle of a PN triangle's edge), so the outline of a
// cow of 2,700 triangles stops showing its corners. Texture coordinates and skin weights
// are halfway between the ends'. Ends at one place share one normal here, whatever the
// texture's seams say, so both sides of a seam bend alike and no crack opens.
const SHARP = 0.3; // cosine: ends turned further apart than this are an edge, and stay straight

export function smooth(doc, mesh) {
  const key = (p) => p.map((v) => Math.round(v * 1e5)).join(',');
  const shared = new Map();
  for (const part of mesh.listPrimitives()) {
    const P = part.getAttribute('POSITION'), N = part.getAttribute('NORMAL');
    for (let i = 0; i < P.getCount(); i++) {
      const k = key(P.getElement(i, [])), n = N.getElement(i, []);
      const sum = shared.get(k);
      if (sum) for (let c = 0; c < 3; c++) sum[c] += n[c]; else shared.set(k, n);
    }
  }
  for (const [k, n] of shared) {
    const l = Math.hypot(...n);
    shared.set(k, l > 0.05 ? n.map((v) => v / l) : null); // two faces of one card: no side to lean to
  }
  let before = 0, after = 0;
  for (const part of mesh.listPrimitives()) {
    const cut = split(doc, part, (p) => shared.get(key(p)));
    before += cut / 4; after += cut;
  }
  return [before, after];
}

function split(doc, part, normalAt) {
  const ix = [...part.getIndices().getArray()];
  const attrs = part.listSemantics().map((s) => {
    const a = part.getAttribute(s), size = a.getElementSize(), rows = [];
    for (let i = 0; i < a.getCount(); i++) rows.push(a.getElement(i, []));
    return { s, a, size, rows };
  });
  const rows = Object.fromEntries(attrs.map((x) => [x.s, x.rows]));
  const middle = new Map();
  const mid = (i, j) => {
    const k = i < j ? `${i}_${j}` : `${j}_${i}`;
    if (middle.has(k)) return middle.get(k);
    const at = rows.POSITION.length;
    for (const { s, rows: r } of attrs) {
      if (/^(JOINTS|WEIGHTS)_/.test(s)) continue;
      const m = r[i].map((v, c) => (v + r[j][c]) / 2);
      if (s === 'POSITION') lift(m, r[i], r[j], normalAt(r[i]), normalAt(r[j]));
      if (s === 'NORMAL') unit(m, r[i]);
      if (s === 'TANGENT') { const t = m.slice(0, 3); unit(t, r[i]); m.splice(0, 4, ...t, r[i][3]); }
      r.push(m);
    }
    weigh(rows, i, j);
    middle.set(k, at);
    return at;
  };
  const out = [];
  for (let t = 0; t + 2 < ix.length; t += 3) {
    const [a, b, c] = [ix[t], ix[t + 1], ix[t + 2]];
    const ab = mid(a, b), bc = mid(b, c), ca = mid(c, a);
    out.push(a, ab, ca, ab, b, bc, ca, bc, c, ab, bc, ca);
  }
  for (const { s, a, size, rows: r } of attrs) {
    const Type = a.getArray().constructor;
    const flat = new Type(r.length * size);
    r.forEach((v, n) => flat.set(v, n * size));
    part.setAttribute(s, doc.createAccessor().setType(a.getType()).setArray(flat).setBuffer(a.getBuffer()));
  }
  const index = rows.POSITION.length > 65535 ? new Uint32Array(out) : new Uint16Array(out);
  part.setIndices(doc.createAccessor().setType('SCALAR').setArray(index).setBuffer(part.getIndices().getBuffer()));
  return out.length / 3;
}

function lift(m, p, q, n, o) {
  if (!n || !o || dot(n, o) < SHARP) return;
  const d = q.map((v, c) => v - p[c]);
  const a = dot(d, n), b = -dot(d, o);
  for (let c = 0; c < 3; c++) m[c] -= (a * n[c] + b * o[c]) / 8;
}

function weigh(rows, i, j) {
  const sum = new Map();
  let sets = 0;
  for (; rows[`JOINTS_${sets}`]; sets++) {
    for (const v of [i, j]) rows[`JOINTS_${sets}`][v].forEach((bone, c) => {
      const w = rows[`WEIGHTS_${sets}`][v][c] / 2;
      if (w > 0) sum.set(bone, (sum.get(bone) || 0) + w);
    });
  }
  if (!sets) return;
  const kept = [...sum].sort((x, y) => y[1] - x[1] || x[0] - y[0]).slice(0, sets * 4);
  const total = kept.reduce((t, [, w]) => t + w, 0);
  for (let s = 0; s < sets; s++) {
    const four = [0, 1, 2, 3].map((c) => kept[s * 4 + c] || [0, 0]);
    rows[`JOINTS_${s}`].push(four.map(([bone]) => bone));
    rows[`WEIGHTS_${s}`].push(four.map(([, w]) => w / total));
  }
}

const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
function unit(v, otherwise) {
  const l = Math.hypot(...v);
  for (let c = 0; c < v.length; c++) v[c] = l > 1e-4 ? v[c] / l : otherwise[c];
}
