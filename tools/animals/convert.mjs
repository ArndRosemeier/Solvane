// WildMesh3D animal (meshopt + quantized + WebP) -> a plain glTF Engine reads:
// float geometry, PNG/JPEG textures, one skin with at most 128 joints, only
// the clips asked for. See README.md here.
//   node convert.mjs <PrivateAssets>/wildmesh3d ../../assets/wildmesh3d [id ...]
import { NodeIO } from '@gltf-transform/core';
import { ALL_EXTENSIONS } from '@gltf-transform/extensions';
import { dequantize, prune, dedup } from '@gltf-transform/functions';
import { MeshoptDecoder } from 'meshoptimizer';
import sharp from 'sharp';
import { pad } from './pad.mjs';
import { smooth } from './smooth.mjs';

const MAX_JOINTS = 128;
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const [srcDir, outDir, ...only] = process.argv.slice(2);
if (!srcDir || !outDir) {
  console.error('usage: node convert.mjs <PrivateAssets>/wildmesh3d <out dir> [id ...]');
  process.exit(2);
}
const here = path.dirname(fileURLToPath(import.meta.url));
const list = JSON.parse(fs.readFileSync(path.join(here, 'animals.json'), 'utf8'));
await MeshoptDecoder.ready;
const io = new NodeIO().registerExtensions(ALL_EXTENSIONS)
  .registerDependencies({ 'meshopt.decoder': MeshoptDecoder });
fs.mkdirSync(outDir, { recursive: true });
for (const [id, entry] of Object.entries(list.animals)) {
  if (only.length && !only.includes(id)) continue;
  const from = entry.from || id;
  await convert({ id, ...entry }, path.join(srcDir, from, `${from}.glb`), path.join(outDir, `${id}.glb`));
}

async function convert(cfg, inPath, outPath) {
const doc = await io.read(inPath);
const root = doc.getRoot();
const log = (...a) => console.log(`[${cfg.id}]`, ...a);

// 1. Drop parts (by material or node name).
const dropMat = (cfg.dropMaterials || []).map((s) => new RegExp(s));
const dropNode = (cfg.dropNodes || []).map((s) => new RegExp(s));
for (const node of root.listNodes()) {
  const mesh = node.getMesh();
  if (!mesh) continue;
  if (dropNode.some((r) => r.test(node.getName()))) { node.setMesh(null); log('drop node', node.getName()); continue; }
  for (const p of mesh.listPrimitives()) {
    const m = p.getMaterial()?.getName() || '';
    if (dropMat.some((r) => r.test(m))) { mesh.removePrimitive(p); log('drop part', m); }
  }
}

// 1b. Textures from another model with the same UV layout (cfg.textureFrom = its
// PrivateAssets folder): each material takes the colour texture (and normal map)
// of the donor material with the same name. Any mismatch is an error.
if (cfg.textureFrom) {
  const donor = (await io.read(path.join(srcDir, cfg.textureFrom, `${cfg.textureFrom}.glb`))).getRoot();
  const copy = (t) => doc.createTexture(t.getName()).setImage(t.getImage().slice()).setMimeType(t.getMimeType());
  for (const m of root.listMaterials()) {
    const d = donor.listMaterials().find((x) => x.getName() === m.getName());
    if (!d) throw new Error(`textureFrom ${cfg.textureFrom}: no material ${m.getName()}`);
    if (!d.getBaseColorTexture()) throw new Error(`textureFrom ${cfg.textureFrom}: ${m.getName()} has no colour texture`);
    m.setBaseColorTexture(copy(d.getBaseColorTexture()));
    if (d.getNormalTexture()) m.setNormalTexture(copy(d.getNormalTexture()));
    else if (m.getNormalTexture()) throw new Error(`textureFrom ${cfg.textureFrom}: ${m.getName()} has a normal map, the donor none`);
    log(`textures of ${m.getName()} from ${cfg.textureFrom}`);
  }
}

// 1c. Parts whose material came without its own texture (cfg.partTextures: the part's
// number in the file -> a picture in textures/): the brown bear's library file wraps
// the body's coat round its head and teeth.
if (cfg.partTextures) {
  const parts = root.listMeshes().flatMap((m) => m.listPrimitives());
  for (const [n, file] of Object.entries(cfg.partTextures)) {
    const part = parts[n];
    if (!part) throw new Error(`partTextures: no part ${n} (there are ${parts.length})`);
    const name = path.basename(file, path.extname(file));
    const picture = doc.createTexture(name).setImage(fs.readFileSync(path.join(here, 'textures', file))).setMimeType('image/jpeg');
    part.setMaterial(part.getMaterial().clone().setName(name).setBaseColorTexture(picture));
    log(`part ${n} wears ${file}`);
  }
}

// 2. One skin: remap meshes skinned to another skin onto the first.
const skins = root.listSkins();
const skin = skins[0];
let joints = skin.listJoints();
const jIndex = new Map(joints.map((n, i) => [n, i]));
for (const node of root.listNodes()) {
  const s = node.getSkin();
  if (!s || s === skin) continue;
  const map = s.listJoints().map((j) => {
    if (!jIndex.has(j)) throw new Error(`skin joint ${j.getName()} not in the first skin`);
    return jIndex.get(j);
  });
  remapJoints(node.getMesh(), (j) => map[j]);
  node.setSkin(skin);
  log('merged a second skin');
}

function eachJointAttr(mesh, f) {
  for (const p of mesh.listPrimitives()) for (let k = 0; ; k++) {
    const J = p.getAttribute(`JOINTS_${k}`), W = p.getAttribute(`WEIGHTS_${k}`);
    if (!J) break; f(J, W);
  }
}
function remapJoints(mesh, f) {
  eachJointAttr(mesh, (J) => {
    const a = J.getArray().slice();
    for (let i = 0; i < a.length; i++) a[i] = f(a[i]);
    J.setArray(a);
  });
}
// 2b. Rigid parts that hang on a joint node (a warthog's tusks): Engine draws a
// model's meshes through its one skin, so a mesh below a joint would stay put
// while the joint moves. Bind each to its nearest joint ancestor at full weight:
// mesh-space position = inverse(IBM[j]) * inverse(world(j)) * world(node) * v.
{
  const body = root.listNodes().find((n) => n.getSkin() === skin && n.getMesh());
  const ibmAcc = skin.getInverseBindMatrices();
  for (const node of root.listNodes()) {
    const mesh = node.getMesh();
    if (!mesh || node.getSkin()) continue;
    let jn = node.getParentNode(); while (jn && !jIndex.has(jn)) jn = jn.getParentNode();
    if (!jn) continue; // not on the skeleton: leave it as it is
    const j = jIndex.get(jn);
    const ibm = []; if (ibmAcc) ibmAcc.getElement(j, ibm); else ibm.push(...m4id());
    const m = m4mul(m4inv(ibm), m4mul(m4inv(jn.getWorldMatrix()), node.getWorldMatrix()));
    const nm = m4normal(m), flip = m4det3(m) < 0;
    for (const p of mesh.listPrimitives()) {
      const q = p.clone();
      const xf = (name, f, size) => {
        const a = p.getAttribute(name); if (!a) return;
        const out = new Float32Array(a.getCount() * size), el = [];
        for (let i = 0; i < a.getCount(); i++) { a.getElement(i, el); out.set(f(el), i * size); }
        q.setAttribute(name, doc.createAccessor().setType(a.getType()).setArray(out).setBuffer(a.getBuffer()));
      };
      xf('POSITION', (v) => m4point(m, v), 3);
      xf('NORMAL', (v) => norm3(m4dir(nm, v)), 3);
      xf('TANGENT', (v) => [...norm3(m4dir(m, v)), (v[3] ?? 1) * (flip ? -1 : 1)], 4);
      const n = p.getAttribute('POSITION').getCount();
      const J = new Uint16Array(n * 4), W = new Float32Array(n * 4);
      for (let i = 0; i < n; i++) { J[i * 4] = j; W[i * 4] = 1; }
      q.setAttribute('JOINTS_0', doc.createAccessor().setType('VEC4').setArray(J).setBuffer(ibmAcc?.getBuffer() ?? null));
      q.setAttribute('WEIGHTS_0', doc.createAccessor().setType('VEC4').setArray(W).setBuffer(ibmAcc?.getBuffer() ?? null));
      if (flip) {
        const ix = p.getIndices();
        if (ix) { const a = ix.getArray().slice(); for (let i = 0; i + 2 < a.length; i += 3) { const t = a[i + 1]; a[i + 1] = a[i + 2]; a[i + 2] = t; } q.setIndices(doc.createAccessor().setType('SCALAR').setArray(a).setBuffer(ix.getBuffer())); }
      }
      body.getMesh().addPrimitive(q);
    }
    node.setMesh(null);
    log(`bound rigid ${node.getName()} to joint ${jn.getName()}`);
  }
}
function m4id() { return [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]; }
function m4mul(a, b) { // column-major a*b
  const o = new Array(16).fill(0);
  for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) for (let k = 0; k < 4; k++) o[c * 4 + r] += a[k * 4 + r] * b[c * 4 + k];
  return o;
}
function m4inv(m) {
  const a = m, inv = new Array(16);
  inv[0] = a[5] * a[10] * a[15] - a[5] * a[11] * a[14] - a[9] * a[6] * a[15] + a[9] * a[7] * a[14] + a[13] * a[6] * a[11] - a[13] * a[7] * a[10];
  inv[4] = -a[4] * a[10] * a[15] + a[4] * a[11] * a[14] + a[8] * a[6] * a[15] - a[8] * a[7] * a[14] - a[12] * a[6] * a[11] + a[12] * a[7] * a[10];
  inv[8] = a[4] * a[9] * a[15] - a[4] * a[11] * a[13] - a[8] * a[5] * a[15] + a[8] * a[7] * a[13] + a[12] * a[5] * a[11] - a[12] * a[7] * a[9];
  inv[12] = -a[4] * a[9] * a[14] + a[4] * a[10] * a[13] + a[8] * a[5] * a[14] - a[8] * a[6] * a[13] - a[12] * a[5] * a[10] + a[12] * a[6] * a[9];
  inv[1] = -a[1] * a[10] * a[15] + a[1] * a[11] * a[14] + a[9] * a[2] * a[15] - a[9] * a[3] * a[14] - a[13] * a[2] * a[11] + a[13] * a[3] * a[10];
  inv[5] = a[0] * a[10] * a[15] - a[0] * a[11] * a[14] - a[8] * a[2] * a[15] + a[8] * a[3] * a[14] + a[12] * a[2] * a[11] - a[12] * a[3] * a[10];
  inv[9] = -a[0] * a[9] * a[15] + a[0] * a[11] * a[13] + a[8] * a[1] * a[15] - a[8] * a[3] * a[13] - a[12] * a[1] * a[11] + a[12] * a[3] * a[9];
  inv[13] = a[0] * a[9] * a[14] - a[0] * a[10] * a[13] - a[8] * a[1] * a[14] + a[8] * a[2] * a[13] + a[12] * a[1] * a[10] - a[12] * a[2] * a[9];
  inv[2] = a[1] * a[6] * a[15] - a[1] * a[7] * a[14] - a[5] * a[2] * a[15] + a[5] * a[3] * a[14] + a[13] * a[2] * a[7] - a[13] * a[3] * a[6];
  inv[6] = -a[0] * a[6] * a[15] + a[0] * a[7] * a[14] + a[4] * a[2] * a[15] - a[4] * a[3] * a[14] - a[12] * a[2] * a[7] + a[12] * a[3] * a[6];
  inv[10] = a[0] * a[5] * a[15] - a[0] * a[7] * a[13] - a[4] * a[1] * a[15] + a[4] * a[3] * a[13] + a[12] * a[1] * a[7] - a[12] * a[3] * a[5];
  inv[14] = -a[0] * a[5] * a[14] + a[0] * a[6] * a[13] + a[4] * a[1] * a[14] - a[4] * a[2] * a[13] - a[12] * a[1] * a[6] + a[12] * a[2] * a[5];
  inv[3] = -a[1] * a[6] * a[11] + a[1] * a[7] * a[10] + a[5] * a[2] * a[11] - a[5] * a[3] * a[10] - a[9] * a[2] * a[7] + a[9] * a[3] * a[6];
  inv[7] = a[0] * a[6] * a[11] - a[0] * a[7] * a[10] - a[4] * a[2] * a[11] + a[4] * a[3] * a[10] + a[8] * a[2] * a[7] - a[8] * a[3] * a[6];
  inv[11] = -a[0] * a[5] * a[11] + a[0] * a[7] * a[9] + a[4] * a[1] * a[11] - a[4] * a[3] * a[9] - a[8] * a[1] * a[7] + a[8] * a[3] * a[5];
  inv[15] = a[0] * a[5] * a[10] - a[0] * a[6] * a[9] - a[4] * a[1] * a[10] + a[4] * a[2] * a[9] + a[8] * a[1] * a[6] - a[8] * a[2] * a[5];
  const det = a[0] * inv[0] + a[1] * inv[4] + a[2] * inv[8] + a[3] * inv[12];
  return inv.map((x) => x / det);
}
function m4det3(m) { return m[0] * (m[5] * m[10] - m[9] * m[6]) - m[4] * (m[1] * m[10] - m[9] * m[2]) + m[8] * (m[1] * m[6] - m[5] * m[2]); }
function m4normal(m) { const i = m4inv(m); return [i[0], i[4], i[8], 0, i[1], i[5], i[9], 0, i[2], i[6], i[10], 0, 0, 0, 0, 1]; } // inverse transpose
function m4point(m, v) { return [0, 1, 2].map((r) => m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2] + m[12 + r]); }
function m4dir(m, v) { return [0, 1, 2].map((r) => m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2]); }
function norm3(v) { const l = Math.hypot(v[0], v[1], v[2]) || 1; return [v[0] / l, v[1] / l, v[2] / l]; }

const skinned = root.listNodes().filter((n) => n.getSkin() === skin && n.getMesh());

// 3. Joint weights; collapse to at most MAX_JOINTS: keep weighted joints and
// their parents, then fold the lightest leaves into their parents.
const weight = new Float64Array(joints.length);
for (const n of skinned) eachJointAttr(n.getMesh(), (J, W) => {
  const j = [], w = [];
  for (let i = 0; i < J.getCount(); i++) { J.getElement(i, j); W.getElement(i, w); for (let c = 0; c < 4; c++) weight[j[c]] += w[c]; }
});
const parentOf = joints.map((n) => { let p = n.getParentNode(); while (p && !jIndex.has(p)) p = p.getParentNode(); return p ? jIndex.get(p) : -1; });
// Rigid meshes hang on joints: keep those joints.
const pinned = new Set();
for (const node of root.listNodes()) {
  if (!node.getMesh() || node.getSkin()) continue;
  let p = node.getParentNode(); while (p && !jIndex.has(p)) p = p.getParentNode();
  if (p) pinned.add(jIndex.get(p));
}
const keep = new Set();
const keepUp = (j) => { while (j >= 0 && !keep.has(j)) { keep.add(j); j = parentOf[j]; } };
joints.forEach((_, j) => { if (weight[j] > 1e-4 || pinned.has(j)) keepUp(j); });
const into = joints.map((_, j) => j); // where a joint's weights go
const findInto = (j) => { while (into[j] !== j) j = into[j]; return j; };
while (keep.size > MAX_JOINTS) {
  let best = -1;
  for (const j of keep) {
    if (parentOf[j] < 0 || pinned.has(j)) continue;
    const leaf = ![...keep].some((k) => parentOf[k] === j);
    if (leaf && (best < 0 || weight[j] < weight[best])) best = j;
  }
  if (best < 0) throw new Error('cannot fold joints below the limit');
  keep.delete(best); into[best] = parentOf[best]; weight[parentOf[best]] += weight[best];
}
const kept = joints.map((_, j) => j).filter((j) => keep.has(j));
const newIndex = new Map(kept.map((j, i) => [j, i]));
for (let j = 0; j < joints.length; j++) if (!keep.has(j)) {
  let t = j; while (!keep.has(t)) t = into[t] !== t ? into[t] : parentOf[t];
  newIndex.set(j, newIndex.get(t));
}
for (const n of skinned) eachJointAttr(n.getMesh(), (J, W) => {
  // Remap, then merge duplicate joints in each vertex's four.
  const ja = J.getArray().slice(); const wa = new Float32Array(W.getCount() * 4);
  const w = [];
  for (let i = 0; i < J.getCount(); i++) {
    W.getElement(i, w);
    const acc = new Map();
    for (let c = 0; c < 4; c++) { const t = newIndex.get(ja[i * 4 + c]); acc.set(t, (acc.get(t) || 0) + w[c]); }
    const e = [...acc.entries()].sort((a, b) => b[1] - a[1]);
    for (let c = 0; c < 4; c++) { ja[i * 4 + c] = e[c] ? e[c][0] : 0; wa[i * 4 + c] = e[c] ? e[c][1] : 0; }
  }
  J.setArray(ja); W.setArray(wa).setType('VEC4').setNormalized(false);
});
const ibm = skin.getInverseBindMatrices();
if (ibm) {
  const a = new Float32Array(kept.length * 16); const m = [];
  kept.forEach((j, i) => { ibm.getElement(j, m); a.set(m, i * 16); });
  skin.setInverseBindMatrices(doc.createAccessor().setType('MAT4').setArray(a).setBuffer(ibm.getBuffer()));
}
const dropped = joints.filter((_, j) => !keep.has(j));
for (const j of joints) skin.removeJoint(j);
for (const j of kept) skin.addJoint(joints[j]);
log(`joints ${joints.length} -> ${kept.length}`);

// 4. Clips: only those asked for (renamed when cfg.clips maps old -> new).
const want = cfg.clips;
for (const anim of root.listAnimations()) {
  const name = anim.getName();
  if (want && !(name in want)) { anim.dispose(); continue; }
  if (want && want[name]) anim.setName(want[name]);
  const droppedSet = new Set(dropped);
  for (const ch of anim.listChannels()) {
    if (!ch.getTargetNode() || droppedSet.has(ch.getTargetNode())) { ch.getSampler()?.dispose(); ch.dispose(); continue; }
    const s = ch.getSampler();
    for (const acc of [s.getInput(), s.getOutput()]) {
      if (acc.getComponentType() === 5126) continue;
      const n = acc.getCount(), size = acc.getElementSize(), el = [];
      const a = new Float32Array(n * size);
      for (let i = 0; i < n; i++) { acc.getElement(i, el); a.set(el, i * size); }
      const copy = doc.createAccessor().setType(acc.getType()).setArray(a).setBuffer(acc.getBuffer());
      if (acc === s.getInput()) s.setInput(copy); else s.setOutput(copy);
    }
  }
}
// Clips the game wants quicker than they were filmed (cfg.faster: clip -> how many times).
for (const [name, times] of Object.entries(cfg.faster || {})) {
  const anim = root.listAnimations().find((a) => a.getName() === name);
  if (!anim) throw new Error(`faster: no clip ${name}`);
  const quicker = new Map();
  for (const s of anim.listSamplers()) {
    const t = s.getInput();
    if (!quicker.has(t)) quicker.set(t, doc.createAccessor().setType(t.getType()).setBuffer(t.getBuffer()).setArray(t.getArray().map((v) => v / times)));
    s.setInput(quicker.get(t));
  }
}
if (want) {
  const have = root.listAnimations().map((a) => a.getName());
  const missing = Object.entries(want).map(([o, n]) => n || o).filter((n) => !have.includes(n));
  if (missing.length) throw new Error(`clips missing: ${missing}`);
}
// Drop joint nodes no longer used (no mesh below them).
for (const j of dropped) {
  const hasMesh = (n) => n.getMesh() || n.listChildren().some(hasMesh);
  if (!hasMesh(j)) j.dispose();
}

// 5. Float geometry, textures as PNG (alpha) or JPEG, no compression extensions.
await doc.transform(dequantize({ pattern: /^((?!JOINTS_).)*$/ }));
// 5b. A coarse model rounded (cfg.smooth: see smooth.mjs).
if (cfg.smooth) for (const mesh of root.listMeshes()) log('smoothed, triangles', smooth(doc, mesh).join(' -> '));
const maxPx = cfg.texture || 1024;
for (const tex of root.listTextures()) {
  const img = sharp(Buffer.from(tex.getImage()));
  const meta = await img.metadata();
  const users = root.listMaterials().filter((m) => m.getBaseColorTexture() === tex);
  const cutout = users.some((m) => m.getAlphaMode() !== 'OPAQUE');
  let alpha = false;
  if (meta.hasAlpha && cutout) { const st = await sharp(Buffer.from(tex.getImage())).stats(); alpha = st.channels[3].min < 250; }
  const size = Math.min(maxPx, meta.width);
  let out = sharp(Buffer.from(tex.getImage())).resize(size, size, { fit: 'inside' });
  if (cfg.smooth || cfg.partTextures) {
    const { data, info } = await out.raw().toBuffer({ resolveWithObject: true });
    const worn = root.listMeshes().flatMap((m) => m.listPrimitives()).filter((p) => users.includes(p.getMaterial()));
    pad(data, info.width, info.height, info.channels, worn);
    out = sharp(data, { raw: { width: info.width, height: info.height, channels: info.channels } });
  }
  const bytes = alpha ? await out.png({ compressionLevel: 9 }).toBuffer() : await out.removeAlpha().jpeg({ quality: 88 }).toBuffer();
  tex.setImage(new Uint8Array(bytes)).setMimeType(alpha ? 'image/png' : 'image/jpeg');
  log(`texture ${tex.getName() || ''} ${meta.width}px -> ${size}px ${alpha ? 'png' : 'jpeg'} ${(bytes.length / 1024) | 0} KB`);
}
for (const ext of root.listExtensionsUsed()) {
  if (['EXT_meshopt_compression', 'EXT_texture_webp', 'KHR_mesh_quantization'].includes(ext.extensionName)) ext.dispose();
}
await doc.transform(prune(), dedup());
await io.write(outPath, doc);
log('clips', root.listAnimations().map((a) => a.getName()).join(', '));
}
