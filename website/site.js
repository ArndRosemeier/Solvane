"use strict";
const $ = selector => document.querySelector(selector);
const all = selector => [...document.querySelectorAll(selector)];
const reduced = matchMedia("(prefers-reduced-motion: reduce)");

const menu = $(".menu");
function toggleMenu(show) {
  $("nav").classList.toggle("open", show);
  menu.setAttribute("aria-expanded", show);
}
menu.onclick = () => toggleMenu(!$(".open"));
document.addEventListener("click", e => {
  if (!menu.contains(e.target)) toggleMenu(false);
});
document.addEventListener("keydown", e => {
  if (e.key === "Escape" && $(".open")) {
    toggleMenu(false);
    menu.focus();
  }
});
const links = all('nav a[href^="#"]');
function trackSection() {
  const section = links.filter(a => $(a.hash).getBoundingClientRect().top <= innerHeight * .42).pop();
  links.forEach(a => a === section ? a.setAttribute("aria-current", "location") : a.removeAttribute("aria-current"));
}
addEventListener("scroll", trackSection, {passive:true});
trackSection();

for (const d of all("dialog")) {
  d.querySelector(".close").onclick = () => d.close();
  d.onclick = e => {
    if (e.target !== d) return;
    d.close();
  };
}

const sound = $("#sound");
const music = $("header audio");
music.volume = .4;
function showSound() {
  sound.lastElementChild.textContent = music.paused ? "Music off" : "Music on";
  sound.setAttribute("aria-pressed", !music.paused);
}
music.onplaying = music.onpause = showSound;
sound.onclick = async () => {
  if (!music.paused) return music.pause();
  try { await music.play(); }
  catch { sound.lastElementChild.textContent = "Audio unavailable"; }
};

// All carousels use the same buttons, wraparound and keyboard controls.
function carousel(root, count, render) {
  let index = 0;
  function show(i) {
    index = (i + count) % count;
    render(index);
  }
  root.querySelector(".prev").onclick = () => show(index - 1);
  root.querySelector(".next").onclick = () => show(index + 1);
  root.onkeydown = e => {
    if (e.key === "ArrowLeft") show(index - 1);
    if (e.key === "ArrowRight") show(index + 1);
  };
  return show;
}

const thumbs = all("[data-art]");
let latest;
const changeArt = carousel($(".slides"), thumbs.length, i => {
  const choice = latest = thumbs[i];
  const art = $(".art");
  const path = "media/" + choice.dataset.art + ".webp";
  const activate = img => {
    if (choice !== latest) return;
    if (!img.parentNode) art.append(img);
    art.classList.toggle("alternate", i !== 0);
    thumbs.forEach(b => b.setAttribute("aria-pressed", b === choice));
    // Keep the previous picture until the new one has decoded.
    void art.offsetWidth;
    for (const other of art.children) other.classList.toggle("active", other === img);
  };
  const existing = [...art.children].find(img => img.getAttribute("src") === path);
  if (existing) return activate(existing);
  const img = new Image();
  img.alt = "Concept art — " + choice.firstChild.alt;
  img.onload = () => activate(img);
  img.src = path;
});
thumbs.forEach((b,i) => b.onclick = () => changeArt(i));

// The same photos power the opening strip and the three gallery collections.
const viewer = $("#viewer");
const theme = $("#theme");
const listen = $("#listen");
const filters = $(".filters");
let pictures = [], current = 0, resumeTitle = false;
function selectCollection(id) {
  for (const button of filters.children) {
    const selected = button.getAttribute("aria-controls") === id;
    button.setAttribute("aria-pressed", selected);
    document.getElementById(button.getAttribute("aria-controls")).hidden = !selected;
  }
}
filters.hidden = false;
for (const button of filters.children) {
  button.onclick = () => selectCollection(button.getAttribute("aria-controls"));
}
const linkedPhoto = document.getElementById(location.hash.slice(1));
selectCollection(linkedPhoto?.closest(".collection")?.id || "game-shots");

function showTrack() {
  listen.setAttribute("aria-pressed", !theme.paused);
  listen.lastElementChild.textContent = theme.paused ? "Play city theme" : "Pause city theme";
}
theme.volume = .45;
theme.onplay = theme.onpause = showTrack;
async function playTheme() {
  try { await theme.play(); }
  catch (error) {
    if (error.name !== "AbortError") listen.lastElementChild.textContent = "Audio unavailable";
  }
}
listen.onclick = () => {
  if (!theme.paused) return theme.pause();
  resumeTitle ||= !music.paused;
  music.pause();
  playTheme();
};
function stopTheme() {
  theme.pause();
  if (resumeTitle) music.play().catch(showSound);
  resumeTitle = false;
}
viewer.onclose = stopTheme;

function showPhoto(index) {
  current = (index + pictures.length) % pictures.length;
  const photo = pictures[current];
  const {place, track, scene} = photo.dataset;
  const kind = photo.closest(".collection").dataset.kind;
  const caption = scene || photo.querySelector("span").textContent;
  const image = $("#viewer img");
  image.alt = photo.querySelector("img").alt;
  image.src = photo.href;
  $("#full-view").href = photo.href;
  $("#viewer small").textContent = kind + "  ·  " + (current + 1) + " / " + pictures.length;
  $("#viewer strong").textContent = place ? place + " · " + caption : caption;
  $("#viewer figcaption span").textContent = place ? image.alt : "";
  listen.hidden = !track;
  if (!track) return stopTheme();
  if (theme.dataset.track !== track) {
    const playing = !theme.paused;
    theme.dataset.track = track;
    theme.src = "media/" + track + ".ogg";
    showTrack();
    if (playing) playTheme();
  }
}
function openPhoto(photo) {
  pictures = [...photo.parentElement.querySelectorAll("a")];
  showPhoto(pictures.indexOf(photo));
  viewer.showModal();
}
for (const link of all(".grid a, [data-city]")) {
  link.onclick = event => {
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    openPhoto(link.dataset.city ? document.getElementById(link.dataset.city) : link);
  };
}
$("#viewer .prev").onclick = () => showPhoto(current - 1);
$("#viewer .next").onclick = () => showPhoto(current + 1);
viewer.onkeydown = e => {
  if (e.key === "ArrowLeft") showPhoto(current - 1);
  if (e.key === "ArrowRight") showPhoto(current + 1);
};
let touch;
viewer.ontouchstart = e => { touch = e.touches.length === 1 ? e.touches[0] : null; };
viewer.ontouchcancel = () => { touch = null; };
viewer.ontouchend = e => {
  if (!touch || !e.changedTouches.length) return;
  const dx = touch.clientX - e.changedTouches[0].clientX;
  const dy = touch.clientY - e.changedTouches[0].clientY;
  if (Math.abs(dx) > Math.max(50, Math.abs(dy) * 2)) showPhoto(current + Math.sign(dx));
  touch = null;
};

// Plan views from Solvane's Warren::hollows_flat, relative to each entrance yard.
// The two mines come first so visitors can compare the same recipe with two seeds.
const hollows = [
  {"name":"Saltwick Cut","seed":920,"town":"Valenport","rooms":[[47,32,8.8],[65,7,9.6],[82,-16,9.4],[112,-3,8.3],[136,15,8.2]],"path":"M2,2 7,4 36,24 47,32M47,32 54,22 65,7M65,7 72,-1 82,-16M82,-16 96,-9 112,-3M112,-3 125,8 136,15"},
  {"name":"The Copper Lode","seed":916,"town":"Brambleford","rooms":[[54,-26,8.2],[78,-41,8.3],[65,1,9.3],[94,-11,8.6],[121,-24,9.5]],"path":"M3,-1 7,-4 39,-19 54,-26M54,-26 68,-36 78,-41M78,-41 87,-24 94,-11M94,-11 110,-18 121,-24M94,-11 81,-5 65,1M54,-26 63,-7 65,1M78,-41 101,-40 121,-24"},
  {"name":"Bellkeeper's Rest","seed":475,"town":"Valenport","rooms":[[42,42,9.9],[22,63,9.5],[63,21,9.9],[85,-2,8.7]],"path":"M2,2 6,6 30,30 42,42M42,42 33,52 22,63M42,42 50,33 63,21M63,21 74,11 85,-2"},
  {"name":"Briarjaw Hollow","seed":917,"town":"Brambleford","rooms":[[-58,11,9.0],[-50,40,8.6],[-45,75,8.1],[-74,81,8.8]],"path":"M-3,1 -8,2 -42,8 -58,11M-58,11 -54,28 -50,40M-50,40 -50,61 -45,75M-45,75 -57,76 -74,81M-50,40 -68,56 -74,81"},
  {"name":"Silkroot Grotto","seed":149,"town":"Oakhaven","rooms":[[-15,-56,9.9],[-20,-86,10.1],[4,-95,9.5],[-29,-116,9.4]],"path":"M-1,-3 -2,-8 -11,-42 -15,-56M-15,-56 -20,-68 -20,-86M-20,-86 -8,-88 4,-95M-20,-86 -26,-103 -29,-116M-15,-56 -1,-72 4,-95M4,-95 -10,-112 -29,-116"},
  {"name":"Greybough Deep","seed":736,"town":"Oakhaven","rooms":[[-21,53,9.2],[-51,41,7.9],[-35,80,8.3],[-81,31,8.0]],"path":"M-1,3 -3,7 -16,40 -21,53M-21,53 -35,47 -51,41M-51,41 -67,36 -81,31M-21,53 -29,68 -35,80"},
  {"name":"The Ash Vault","seed":815,"town":"Grom-Vash","rooms":[[53,22,9.3],[83,35,9.1],[112,46,9.3],[139,59,10.0],[149,32,10.4]],"path":"M3,1 7,3 40,17 53,22M53,22 67,30 83,35M83,35 99,43 112,46M112,46 123,52 139,59M139,59 141,48 149,32"},
  {"name":"Emberweb Rift","seed":781,"town":"Grom-Vash","rooms":[[-58,10,9.0],[-64,-20,8.3],[-89,13,9.0]],"path":"M-3,1 -8,1 -42,7 -58,10M-58,10 -60,-2 -64,-20M-58,10 -79,15 -89,13M-64,-20 -82,-8 -89,13"},
];
const plans = $("#plans");
plans.hidden = false;
const changePlan = carousel(plans, hollows.length, i => {
  const {name, seed, town, rooms, path} = hollows[i];
  const passages = $("#passages");
  passages.setAttribute("d", path);
  $("#rooms").replaceChildren(...rooms.map(([x, y, radius]) => {
    const room = document.createElementNS("http://www.w3.org/2000/svg", "circle");
    room.setAttribute("cx", x);
    room.setAttribute("cy", y);
    room.setAttribute("r", radius);
    return room;
  }));
  const start = passages.getPointAtLength(0);
  $("#entrance").setAttribute("transform", "translate(" + start.x + " " + start.y + ")");
  const bounds = $("#drawing").getBBox();
  const scale = Math.min(290 / bounds.width, 200 / bounds.height);
  const x = bounds.x + bounds.width / 2, y = bounds.y + bounds.height / 2;
  $("#drawing").setAttribute("transform", `translate(180 130) scale(${scale}) translate(${-x} ${-y})`);
  $("#plan-desc").textContent = `${name}, ${rooms.length} chambers. The star marks the entrance.`;
  $("#plans strong").textContent = name;
  $("#plans span").textContent = `${town} · Seed ${seed} · ${i+1} / ${hollows.length}`;
});
changePlan(0);

const stages = all(".study-tabs button");
for (const stage of stages) {
  stage.onclick = () => {
    for (const button of stages) {
      button.setAttribute("aria-pressed", button === stage);
      document.getElementById(button.getAttribute("aria-controls")).hidden = button !== stage;
    }
  };
}

for (const compare of all(".split-view input")) {
  function reveal() {
    const {left, right} = compare.dataset;
    compare.parentElement.style.setProperty("--split", compare.value + "%");
    compare.setAttribute("aria-valuetext", compare.value + "% " + left + ", " + (100 - compare.value) + "% " + right);
  }
  compare.oninput = reveal;
  reveal();
}

for (const [name, description] of Object.entries(CALLINGS)) {
  const button = document.createElement("button");
  const img = new Image();
  img.loading = "lazy";
  img.alt = button.title = name;
  img.src = "media/sigil_" + name.toLowerCase() + ".webp";
  button.append(img);
  button.setAttribute("aria-pressed", name === "Enchanter");
  button.onclick = () => {
    for (const other of $("#sigils").children) other.setAttribute("aria-pressed", other === button);
    $("#crest").src = img.src;
    $("h3").textContent = name;
    $(".detail p").textContent = description;
    $("#class-guide").href = "manual.html#classes/" + name.toLowerCase();
    if (!reduced.matches) $(".detail").animate([{opacity:.3,transform:"translateY(6px)"},{opacity:1,transform:"none"}],{duration:350});
  };
  $("#sigils").append(button);
}

// Animate visible scenes only. Frame limits keep the idle cost low on high refresh displays.
function animate(canvas, fps, draw) {
  let last = 0, visible = false, frame;
  function tick(now) {
    if (now - last >= 1000 / fps - .5 || !last) {
      draw(Math.min(.1, (now - last) / 1000), now / 1000);
      last = now;
    }
    frame = requestAnimationFrame(tick);
  }
  function refresh() {
    cancelAnimationFrame(frame);
    if (!visible || document.hidden) return;
    if (reduced.matches) draw(0,0);
    else frame = requestAnimationFrame(tick);
  }
  new IntersectionObserver(([entry]) => { visible = entry.isIntersecting; refresh(); }).observe(canvas);
  document.addEventListener("visibilitychange",refresh);
  reduced.addEventListener("change",refresh);
}

// Follow the moon in the cover's own coordinates, including its mobile crop.
function flightOverCastle() {
  const cover = $(".art img");
  const frames = new Image();
  frames.fetchPriority = "low";
  let elapsed = 0, moonX, moonY, scale;
  function align() {
    const rect = cover.getBoundingClientRect();
    const art = $(".art");
    scale = Math.max(rect.height, rect.width * 941/1672);
    const width = scale * 1672/941;
    const anchor = parseFloat(getComputedStyle(cover).objectPosition) / 100;
    moonX = art.offsetLeft + cover.offsetLeft + (rect.width-width)*anchor + width*.746;
    moonY = art.offsetTop + scale*.133;
  }
  new ResizeObserver(align).observe(cover);
  addEventListener("resize", align);
  return (ctx, dt) => {
    if (reduced.matches || !cover.classList.contains("active")) {
      elapsed = 0;
      return;
    }
    if (!frames.src) frames.src = "media/griffin.webp";
    if (!frames.complete || !frames.naturalWidth || !scale) return;
    elapsed = (elapsed + dt) % 22;
    const t = elapsed - .7;
    if (t < 0 || t >= 6) return;
    // Cross the moon in a glide, then climb past the camera on the downstroke.
    const size = scale * (.098 + .028*t + .31*(t/6)**5);
    const x = moonX + scale * (.34 - .106*t);
    const y = moonY + scale * (.044*(3.2-t) + .025*Math.sin(t*1.35-4.32)
                              - .074*Math.max(t-4.2,0)**3);
    const i = Math.floor(t * 24);
    ctx.globalAlpha = Math.min(1,t/1.35);
    ctx.drawImage(frames, i%12*224, Math.floor(i/12)*224, 224,224, x-size/2,y-size/2,size,size);
    ctx.globalAlpha = 1;
  };
}

function nightSky(canvas) {
  const flight = flightOverCastle();
  const ctx = canvas.getContext("2d");
  const stars = Array.from({length:95}, () => [Math.random(), Math.random()*.54, Math.random()*6]);
  const sparks = Array.from({length:82}, () => ({
    x:Math.random(), y:Math.random(), depth:.35+Math.random(), spin:Math.random()*6
  }));
  function draw(dt,t) {
    const w = canvas.clientWidth, h = canvas.clientHeight;
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }
    ctx.clearRect(0,0,w,h);
    ctx.fillStyle = "#d3ebff";
    for (const [x,y,a] of stars) {
      ctx.globalAlpha = .35 + .34*Math.sin(a+t*1.1);
      const r = a>.9 ? 1 : 2;
      ctx.fillRect(x*w, y*h,r,r);
      if (a<.45) {
        ctx.fillRect(x*w-3,y*h+.5,8,1);
        ctx.fillRect(x*w+.5,y*h-3,1,8);
      }
    }
    flight(ctx, dt);
    ctx.fillStyle = "#ffd181";
    ctx.shadowColor = "#ff7319";
    ctx.shadowBlur = 6;
    for (const p of sparks) {
      p.y = (p.y + dt*p.depth*.077) % 1;
      p.x = (p.x + dt*.012*p.depth + 1) % 1;
      ctx.globalAlpha = Math.sin(p.y*Math.PI)*(.54+.3*Math.sin(p.spin+t*3));
      const x = p.x*w + 12*Math.sin(p.spin+t*.64);
      const y = h*(1-p.y*.49);
      ctx.beginPath();
      ctx.ellipse(x,y,p.depth*.85,p.depth*2,.7+.3*Math.cos(t+p.spin),0,Math.PI*2);
      ctx.fill();
    }
    ctx.shadowBlur = 0;
  }
  animate(canvas,30,draw);
  addEventListener("resize",() => { if (reduced.matches) draw(0,0); });
}
nightSky($("#sky"));

// Orthographic projection of the title atlas. Cache the spherical UVs and lighting,
// so spinning the globe only shifts longitude. Local file previews can block pixel reads.
function orrery(canvas) {
  const ctx = canvas.getContext("2d");
  const map = new Image();
  const tau = Math.PI * 2;
  let degrees = 0, drag = null, sphere;
  const disk = document.createElement("canvas");
  const size = disk.height = disk.width = 380;
  const dc = disk.getContext("2d");
  function project() {
    const source = document.createElement("canvas");
    source.width = 1024;
    source.height = 512;
    const sc = source.getContext("2d");
    sc.drawImage(map,0,0,1024,512);
    let tex;
    try { tex = sc.getImageData(0,0,1024,512).data; }
    catch { return; }
    const pixels = dc.createImageData(size,size);
    const uv = new Int32Array(size*size);
    const shade = new Float32Array(size*size);
    for (let i=0; i<uv.length; i++) {
      const x = (i%size+.5)*2/size-1, y = (Math.floor(i/size)+.5)*2/size-1;
      if (x*x+y*y>1) continue;
      const z = Math.sqrt(1-x*x-y*y);
      const u = Math.floor(512+1024*Math.atan2(x,z)/tau);
      const v = Math.floor(256+1024*Math.asin(y)/tau);
      uv[i] = v*1024+u;
      shade[i] = .2 + Math.max(0,.84*z-.45*x-.52*y);
      pixels.data[4*i+3] = 255;
    }
    sphere = offset => {
      for (let i=0; i<uv.length; i++) {
        const light = shade[i];
        if (!light) continue;
        const j = ((uv[i]&~1023) + ((uv[i]+offset)&1023))*4;
        pixels.data[4*i] = tex[j]*light;
        pixels.data[4*i+1] = tex[j+1]*light;
        pixels.data[4*i+2] = tex[j+2]*light+8;
      }
      dc.putImageData(pixels,0,0);
    };
  }
  ctx.translate(420,420);
  function circle(r,color,width=1) {
    ctx.strokeStyle = color;
    ctx.lineWidth = width;
    ctx.beginPath();
    ctx.arc(0,0,r,0,tau);
    ctx.stroke();
  }
  function ring(angle,r,front) {
    ctx.save();
    ctx.rotate(angle);
    ctx.strokeStyle = front ? "#f5d399" : "#b79052";
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.ellipse(0,0,r,114,0,front ? 0 : Math.PI,front ? Math.PI : tau);
    ctx.stroke();
    const a = degrees * tau/90 + angle;
    if ((Math.sin(a)>0) === front) {
      ctx.translate(Math.cos(a)*r,Math.sin(a)*114);
      ctx.shadowColor = "#fff4ca";
      ctx.shadowBlur = 20;
      ctx.fillStyle = "#ffda8a";
      ctx.beginPath();
      ctx.arc(0,0,9,0,tau);
      ctx.fill();
    }
    ctx.restore();
  }
  function draw(dt) {
    if (!map.naturalWidth) return;
    if (!drag) degrees = (degrees+dt*4)%360;
    const value = Math.floor(degrees);
    if (+canvas.getAttribute("aria-valuenow") !== value) canvas.setAttribute("aria-valuenow",value);
    ctx.clearRect(-420,-420,840,840);
    circle(346,"#ac8854");
    circle(352,"#927341",2);
    ctx.save();
    ctx.setLineDash([1,8.5]);
    circle(336,"#d1a96c",10);
    ctx.restore();
    for (const front of [false,true]) {
      if (front) {
        ctx.save();
        ctx.beginPath();
        ctx.arc(0,0,260,0,tau);
        ctx.clip();
        if (sphere) {
          sphere(Math.floor(degrees*1024/360));
          ctx.drawImage(disk,-260,-260,520,520);
        } else {
          const left = -260-degrees*1040/360;
          ctx.drawImage(map,left,-260,1040,520);
          ctx.drawImage(map,left+1040,-260,1040,520);
        }
        ctx.restore();
        circle(260,"#e4bc7b",3);
      }
      ring(-.39,408,front);
      ring(1.02,375,front);
    }
  }
  canvas.onpointerdown = e => {
    canvas.setPointerCapture(e.pointerId);
    drag = {x:e.clientX, start:degrees};
  };
  canvas.onpointermove = e => {
    if (!drag) return;
    degrees = ((drag.start - 240*(e.clientX-drag.x)/canvas.clientWidth)%360+360)%360;
    draw(0);
  };
  canvas.onlostpointercapture = () => drag = null;
  canvas.onkeydown = e => {
    if (!["ArrowLeft","ArrowRight"].includes(e.key)) return;
    e.preventDefault();
    degrees = (degrees+(e.key==="ArrowLeft"?345:15))%360;
    draw(0);
  };
  map.onload = () => { project(); animate(canvas,24,draw); };
  map.src = "media/globe.webp";
}
orrery($("#atlas"));
