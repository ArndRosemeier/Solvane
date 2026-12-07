{
  const WINDOW = 9; // seconds of music on the loom
  const $ = (id) => document.getElementById(id);
  const state = { on: new Set(), combat: false, held: -1, vol: -4 };
  let info = null; // what the music data says: songs, instruments, moods
  let wasm = null;
  let ctx = null;
  let node = null;
  let offset = 0;
  let featured = null;
  let lanes = [];
  const notes = {};
  const bars = [];
  const laneEls = {};
  const worker = new Worker('piece-worker.js');

  function fail(msg) {
    const e = $('err');
    e.textContent = `Something went wrong: ${msg}`;
    e.style.display = 'block';
  }

  const heldName = () => (state.held < 0 ? null : info.held[state.held].name.toLowerCase());

  // ---- the loom, built from the game's data
  function build() {
    const songs = info.songs.slice().sort((a, b) => a.level - b.level);
    info.songs = songs;
    lanes = [...songs.map((s) => s.style), 'held'];
    const loom = $('loom');
    for (const l of lanes) {
      notes[l] = [];
      const s = songs.find((x) => x.style === l);
      const row = document.createElement('div');
      row.className = 'lane';
      row.style.setProperty('--c', `var(--c-${l})`);
      const lab = document.createElement('div');
      lab.className = 'lab';
      if (s) {
        const b = document.createElement('button');
        b.setAttribute('aria-pressed', 'false');
        b.textContent = s.name;
        b.addEventListener('click', () => toggle(s));
        const star = document.createElement('div');
        star.className = 'star';
        const sm = document.createElement('small');
        sm.textContent = `${s.style_name}: ${s.text}`;
        lab.append(b, star, sm);
        laneEls[l] = { button: b, star };
      } else {
        const t = document.createElement('div');
        t.className = 'heldname';
        t.id = 'heldname';
        const sm = document.createElement('small');
        sm.textContent = 'Plays the melody of the song in the spotlight, and your abilities.';
        lab.append(t, sm);
        laneEls[l] = {};
      }
      const strip = document.createElement('div');
      strip.className = 'strip';
      const cv = document.createElement('canvas');
      strip.append(cv);
      row.append(lab, strip);
      loom.append(row);
      laneEls[l].canvas = cv;
    }
    // the bard's own instrument: the items a bard can wear, or empty hands
    const group = $('held');
    const add = (index, name) => {
      const b = document.createElement('button');
      b.dataset.held = String(index);
      b.textContent = name;
      b.addEventListener('click', () => setHeld(index));
      group.append(b);
    };
    info.held.forEach((h, i) => !h.prop && add(i, h.name));
    add(-1, 'Empty hands');
    setHeld(info.held.findIndex((h) => h.item === 'lute'));
    for (const s of songs.filter((x) => x.style === 'reel' || x.style === 'chorale')) toggle(s);

    // town musicians
    const players = $('players');
    info.held.forEach((h, i) => {
      const b = document.createElement('button');
      b.dataset.player = String(i);
      b.setAttribute('aria-pressed', String(h.item === 'lute'));
      b.textContent = h.name;
      b.addEventListener('click', () => {
        const on = b.getAttribute('aria-pressed') !== 'true';
        if (on && players.querySelectorAll('[aria-pressed=true]').length >= 4) return;
        b.setAttribute('aria-pressed', String(on));
      });
      players.append(b);
    });
    const moods = $('moods');
    info.moods.forEach((m, i) => {
      const b = document.createElement('button');
      b.dataset.mood = m.id;
      b.setAttribute('aria-pressed', String(i === info.moods.length - 1));
      b.textContent = m.name;
      b.addEventListener('click', () => {
        for (const o of moods.querySelectorAll('button')) o.setAttribute('aria-pressed', String(o === b));
      });
      moods.append(b);
    });
    $('start').disabled = false;
    $('piece').disabled = false;
  }

  function send(msg) {
    if (node) node.port.postMessage(msg);
  }

  function toggle(s) {
    const i = s.style_index;
    if (state.on.has(i)) state.on.delete(i);
    else state.on.add(i);
    laneEls[s.style].button.setAttribute('aria-pressed', String(state.on.has(i)));
    send({ type: 'song', style: i, on: state.on.has(i) });
  }

  function setCombat(on) {
    state.combat = on;
    $('combat').setAttribute('aria-pressed', String(on));
    send({ type: 'combat', on });
  }

  function setHeld(index) {
    state.held = index;
    for (const b of document.querySelectorAll('[data-held]')) b.setAttribute('aria-pressed', String(Number(b.dataset.held) === index));
    $('heldname').textContent = index < 0 ? 'Empty hands' : `Your ${heldName()}`;
    send({ type: 'held', index });
  }

  async function stopWeave() {
    if (!ctx) return;
    const c = ctx;
    ctx = null;
    node = null;
    const btn = $('start');
    btn.textContent = 'Start playing';
    btn.setAttribute('aria-pressed', 'false');
    $('thrust').disabled = $('vex').disabled = true;
    await c.close();
  }

  async function start() {
    const btn = $('start');
    if (ctx) return stopWeave();
    stopPiece('');
    btn.disabled = true;
    try {
      const c = new AudioContext({ latencyHint: 'playback' });
      const resumed = c.resume();
      await c.audioWorklet.addModule('processor.js');
      await resumed;
      const seed = crypto.getRandomValues(new Uint32Array(1))[0] % 2147483647 || 1;
      node = new AudioWorkletNode(c, 'bard-weaver', {
        numberOfInputs: 0,
        outputChannelCount: [2],
        processorOptions: { wasm, seed, songs: [...state.on], held: state.held },
      });
      node.port.onmessage = (ev) => receive(ev.data);
      node.onprocessorerror = () => fail('the audio engine crashed');
      node.connect(c.destination);
      ctx = c;
      offset = 0;
      send({ type: 'combat', on: state.combat });
      send({ type: 'volume', db: state.vol });
      btn.textContent = 'Stop';
      btn.setAttribute('aria-pressed', 'true');
      $('thrust').disabled = $('vex').disabled = false;
      for (const l of lanes) notes[l].length = 0;
      bars.length = 0;
    } catch (err) {
      fail(err && err.message ? err.message : String(err));
    } finally {
      btn.disabled = false;
    }
  }

  function receive(m) {
    if (m.type === 'error') return fail(m.bytes ? new TextDecoder().decode(m.bytes) : m.message);
    if (m.type !== 'events' || !ctx) return;
    // map engine time onto the audio clock (the batch's time is "now" in engine time)
    const target = ctx.currentTime - m.time;
    offset = offset === 0 ? target : offset + (target - offset) * 0.1;
    for (const e of JSON.parse(new TextDecoder().decode(m.bytes))) {
      const t = e.time + offset;
      if (e.type === 'note') {
        const lane = e.row === 'stab' ? 'held' : e.row;
        if (notes[lane]) notes[lane].push({ t, p: e.pitch, v: e.vel, stab: e.row === 'stab' });
      } else if (e.type === 'bar') {
        bars.push({ t, e });
      }
    }
  }

  // ---- town musicians: a piece is composed and rendered, played once, then they rest
  let pieceCtx = null;
  let pieceSource = null;
  let pieceId = 0;
  let pieceEnds = 0;
  let pieceLength = 0;

  function stopPiece(note) {
    pieceId++;
    if (pieceSource) {
      pieceSource.onended = null;
      pieceSource.stop();
      pieceSource = null;
    }
    if (pieceCtx) {
      pieceCtx.close();
      pieceCtx = null;
    }
    const btn = $('piece');
    btn.textContent = 'Play a piece';
    btn.setAttribute('aria-pressed', 'false');
    btn.disabled = !info;
    $('bar').style.width = '0%';
    if (note !== undefined) $('piecenote').textContent = note;
  }

  function playPiece() {
    if (pieceCtx) return stopPiece('The players rest.');
    const players = [...$('players').querySelectorAll('[aria-pressed=true]')].map((b) => info.held[Number(b.dataset.player)].item);
    const mood = $('moods').querySelector('[aria-pressed=true]').dataset.mood;
    if (!players.length) {
      $('piecenote').textContent = 'Pick at least one player.';
      return;
    }
    stopWeave();
    // the context is made in the click, so the browser lets it sound when the piece is ready
    pieceCtx = new AudioContext();
    pieceCtx.resume();
    const id = ++pieceId;
    const btn = $('piece');
    btn.textContent = 'Stop';
    btn.setAttribute('aria-pressed', 'true');
    $('piecenote').textContent = 'The players tune up (composing the piece)…';
    const seed = crypto.getRandomValues(new Uint32Array(1))[0];
    worker.postMessage({ type: 'piece', id, players, mood, seed, sampleRate: pieceCtx.sampleRate });
  }

  worker.onmessage = (ev) => {
    const m = ev.data;
    if (m.type === 'ready') {
      info = m.info;
      build();
    } else if (m.type === 'error') {
      if (m.id === undefined || m.id === pieceId) {
        stopPiece('');
        fail(m.message);
      }
    } else if (m.type === 'piece' && m.id === pieceId && pieceCtx) {
      const buffer = pieceCtx.createBuffer(2, m.l.length, pieceCtx.sampleRate);
      buffer.copyToChannel(m.l, 0);
      buffer.copyToChannel(m.r, 1);
      const gain = pieceCtx.createGain();
      gain.gain.value = 10 ** ((state.vol + 8) / 20);
      pieceSource = pieceCtx.createBufferSource();
      pieceSource.buffer = buffer;
      pieceSource.connect(gain).connect(pieceCtx.destination);
      pieceSource.onended = () => stopPiece('The piece is over. The players rest.');
      pieceSource.start();
      pieceLength = buffer.duration;
      pieceEnds = pieceCtx.currentTime + pieceLength;
      const who = m.info.parts.map((p) => info.held.find((h) => h.item === p.item).name.toLowerCase()).join(', ');
      $('piecenote').textContent = `A piece in ${m.info.key} for ${who}: ${m.info.bars} bars at ${m.info.bpm} beats a minute, ${Math.round(m.info.seconds)} seconds.`;
    }
  };

  // ---- drawing
  // CSS colours (light-dark() included) resolved to something a canvas understands
  const probe = document.createElement('i');
  probe.style.display = 'none';
  document.body.append(probe);
  const cache = new Map();
  let cacheScheme = '';
  function resolver() {
    const scheme = (document.documentElement.dataset.theme || '') + matchMedia('(prefers-color-scheme: dark)').matches;
    if (scheme !== cacheScheme) {
      cache.clear();
      cacheScheme = scheme;
    }
    return (v) => {
      if (!cache.has(v)) {
        probe.style.color = `var(${v})`;
        cache.set(v, getComputedStyle(probe).color);
      }
      return cache.get(v);
    };
  }
  let lastBar = null;
  function frame() {
    requestAnimationFrame(frame);
    if (pieceCtx && pieceSource) $('bar').style.width = `${Math.min(100, Math.max(0, (1 - (pieceEnds - pieceCtx.currentTime) / pieceLength) * 100))}%`;
    if (!info) return;
    const now = ctx ? ctx.currentTime - (ctx.outputLatency || ctx.baseLatency || 0) : 0;
    // status from the latest bar that has sounded
    while (bars.length && bars[0].t <= now) lastBar = bars.shift();
    if (lastBar) {
      const e = lastBar.e;
      $('key').textContent = e.key;
      $('chord').textContent = e.chord;
      featured = e.featured;
      const lead = info.songs.find((s) => s.style === featured);
      $('feat').textContent = lead ? lead.name : 'nobody, the weave breathes';
      $('int').textContent = e.intensity > 0.75 ? 'fight' : e.intensity < 0.45 ? 'travel' : 'rising';
      $('pulse').classList.toggle('on', now - lastBar.t < 0.25);
      const held = state.held < 0 ? null : info.held[state.held];
      const how = !held ? 'In the spotlight' : held.drum ? 'In the spotlight (a drum plays no tune)' : `In the spotlight: your ${heldName()} leads`;
      for (const s of info.songs) laneEls[s.style].star.textContent = featured === s.style ? how : '';
    }
    const colour = resolver();
    for (const l of lanes) {
      const cv = laneEls[l].canvas;
      const w = cv.clientWidth;
      const h = cv.clientHeight;
      const dpr = window.devicePixelRatio || 1;
      if (cv.width !== Math.round(w * dpr)) cv.width = Math.round(w * dpr);
      if (cv.height !== Math.round(h * dpr)) cv.height = Math.round(h * dpr);
      const g = cv.getContext('2d');
      g.setTransform(dpr, 0, 0, dpr, 0, 0);
      g.clearRect(0, 0, w, h);
      const col = colour(`--c-${l}`);
      const x = (t) => w - 24 - ((now - t) / WINDOW) * (w - 24);
      // bar lines: the pulse
      g.strokeStyle = colour('--line');
      g.lineWidth = 1;
      if (lastBar) for (let t = lastBar.t; t > now - WINDOW; t -= info.bar_seconds) {
        g.beginPath();
        g.moveTo(x(t), 0);
        g.lineTo(x(t), h);
        g.stroke();
      }
      const list = notes[l];
      while (list.length && list[0].t < now - WINDOW - 1) list.shift();
      const lit = l === featured || (l === 'held' && featured);
      for (const n of list) {
        if (n.t > now) continue;
        const px = x(n.t);
        const py = h - 8 - ((Math.min(96, Math.max(30, n.p)) - 30) / 66) * (h - 16);
        const age = (now - n.t) / WINDOW;
        g.globalAlpha = Math.max(0, (1 - age) * (0.45 + 0.55 * n.v)) * (lit || l === 'fire_dance' || l === 'held' ? 1 : 0.75);
        g.fillStyle = n.stab ? '#ff3b3b' : col;
        const r = 2 + n.v * 4;
        g.beginPath();
        g.ellipse(px, py, r * (n.stab ? 2.4 : 1.6), r, 0, 0, Math.PI * 2);
        g.fill();
        if (now - n.t < 0.18) {
          g.globalAlpha = 0.5;
          g.beginPath();
          g.arc(px, py, r * 3, 0, Math.PI * 2);
          g.fill();
        }
      }
      g.globalAlpha = 1;
    }
  }
  requestAnimationFrame(frame);

  // ---- controls
  $('start').addEventListener('click', start);
  $('piece').addEventListener('click', playPiece);
  $('combat').addEventListener('click', () => setCombat(!state.combat));
  $('thrust').addEventListener('click', () => send({ type: 'thrust' }));
  $('vex').addEventListener('click', () => send({ type: 'vex' }));
  $('vol').addEventListener('input', (e) => {
    state.vol = Number(e.target.value);
    send({ type: 'volume', db: state.vol });
  });
  document.addEventListener('keydown', (e) => {
    if (!info || (e.target.closest && e.target.closest('input'))) return;
    const s = info.songs[Number(e.key) - 1];
    if (s) toggle(s);
    else if (e.key === 'c' || e.key === 'C') setCombat(!state.combat);
    else if ((e.key === 't' || e.key === 'T') && node) send({ type: 'thrust' });
    else if ((e.key === 'v' || e.key === 'V') && node) send({ type: 'vex' });
    else if (e.key === ' ' && e.target === document.body) {
      e.preventDefault();
      start();
    }
  });

  // ---- load the music: one WebAssembly module, built from the game's song crate
  fetch('song.wasm')
    .then((r) => {
      if (!r.ok) throw new Error(`song.wasm: ${r.status}`);
      return r.arrayBuffer();
    })
    .then((bytes) => {
      wasm = bytes;
      worker.onerror = (e) => fail(e.message || 'the composer could not start');
      worker.postMessage({ type: 'init', wasm: bytes });
    })
    .catch((err) => fail(err && err.message ? err.message : String(err)));
}
