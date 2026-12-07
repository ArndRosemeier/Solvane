// Composes and renders town musicians' pieces off the main thread, with the same
// WebAssembly module as the weaver. Also answers what the page shows (songs, instruments, moods).
let x = null;

const text = () => new TextDecoder().decode(new Uint8Array(x.memory.buffer, x.song_text_ptr(), x.song_text_len()));

function put(s) {
  const bytes = new TextEncoder().encode(s);
  const ptr = x.song_alloc(bytes.length);
  new Uint8Array(x.memory.buffer, ptr, bytes.length).set(bytes);
  return [ptr, bytes.length];
}

onmessage = (ev) => {
  const m = ev.data;
  try {
    if (m.type === 'init') {
      x = new WebAssembly.Instance(new WebAssembly.Module(m.wasm), {}).exports;
      if (x.song_info()) throw new Error(text());
      postMessage({ type: 'ready', info: JSON.parse(text()) });
    } else if (m.type === 'piece') {
      const [pp, pl] = put(m.players.join(','));
      const [mp, ml] = put(m.mood);
      const code = x.piece_render(pp, pl, mp, ml, m.seed, m.sampleRate);
      x.song_free(pp, pl);
      x.song_free(mp, ml);
      if (code) throw new Error(text());
      const n = x.piece_frames();
      const l = new Float32Array(x.memory.buffer, x.piece_left(), n).slice();
      const r = new Float32Array(x.memory.buffer, x.piece_right(), n).slice();
      postMessage({ type: 'piece', id: m.id, info: JSON.parse(text()), l, r }, [l.buffer, r.buffer]);
    } else {
      throw new Error(`unknown message ${m.type}`);
    }
  } catch (err) {
    postMessage({ type: 'error', id: m.id, message: (err && err.message) || String(err) });
  }
};
