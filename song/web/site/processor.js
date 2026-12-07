// The song weaver in an AudioWorklet: the WebAssembly build of Solvane's song crate
// (song/web). Text from the module crosses to the page as bytes; the page decodes it.
class BardProcessor extends AudioWorkletProcessor {
  constructor(options) {
    super();
    this.x = null;
    this.since = 0;
    const o = options.processorOptions;
    try {
      this.x = new WebAssembly.Instance(new WebAssembly.Module(o.wasm), {}).exports;
      this.check(this.x.weaver_new(sampleRate, o.seed));
      this.check(this.x.weaver_held(o.held));
      for (const style of o.songs) this.check(this.x.weaver_song(style, 1));
      this.port.postMessage({ type: 'ready' });
    } catch (err) {
      this.fail(err);
    }
    this.port.onmessage = (ev) => this.receive(ev.data);
  }

  text() {
    const x = this.x;
    return new Uint8Array(x.memory.buffer, x.song_text_ptr(), x.song_text_len()).slice();
  }

  check(code) {
    if (code) throw { bytes: this.text() };
  }

  fail(err) {
    this.x = null;
    this.port.postMessage(err && err.bytes ? { type: 'error', bytes: err.bytes } : { type: 'error', message: String((err && err.message) || err) });
  }

  receive(m) {
    const x = this.x;
    if (!x) return;
    try {
      if (m.type === 'song') this.check(x.weaver_song(m.style, m.on ? 1 : 0));
      else if (m.type === 'combat') this.check(x.weaver_combat(m.on ? 1 : 0));
      else if (m.type === 'held') this.check(x.weaver_held(m.index));
      else if (m.type === 'thrust') this.check(x.weaver_thrust());
      else if (m.type === 'vex') this.check(x.weaver_vex());
      else if (m.type === 'volume') this.check(x.weaver_volume(m.db));
      else throw new Error(`unknown message ${m.type}`);
    } catch (err) {
      this.fail(err);
    }
  }

  process(_inputs, outputs) {
    const out = outputs[0];
    const x = this.x;
    if (!out || !x) return true;
    const n = out[0].length;
    try {
      this.check(x.weaver_process(n));
      out[0].set(new Float32Array(x.memory.buffer, x.weaver_left(), n));
      if (out[1]) out[1].set(new Float32Array(x.memory.buffer, x.weaver_right(), n));
      this.since += n;
      if (this.since >= 1024) {
        this.since = 0;
        if (x.weaver_events()) this.port.postMessage({ type: 'events', time: x.weaver_time(), bytes: this.text() });
      }
    } catch (err) {
      this.fail(err);
    }
    return true;
  }
}

registerProcessor('bard-weaver', BardProcessor);
