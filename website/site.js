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
const links = all('nav a[href^="#"]'), sections = all("main > section");
function trackSection() {
  // Only the section one is in: some have no link in the menu, and then none is lit.
  const here = sections.filter(s => s.getBoundingClientRect().top <= innerHeight * .42).pop();
  links.forEach(a => a.hash === "#" + here?.id ? a.setAttribute("aria-current", "location") : a.removeAttribute("aria-current"));
}
function onScroll() {
  $("header").classList.toggle("solid", scrollY > innerHeight * .6);
  trackSection();
}
addEventListener("scroll", onScroll, {passive:true});
onScroll();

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

// The gallery viewer.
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
for (const link of all(".grid a")) {
  link.onclick = event => {
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    openPhoto(link);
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

// Films. A screen shows a picture at once and lays the film over it when it can
// play, so a page without films (the copy inside the game) still has every scene.
const small = matchMedia("(max-width: 900px)");
let paused = reduced.matches || navigator.connection?.saveData === true;
const screens = [];
class Screen {
  constructor(root, ended) {
    Object.assign(this, {root, ended, seen: false, video: null});
    new IntersectionObserver(([entry]) => {
      this.seen = entry.isIntersecting;
      this.play();
    }, {threshold: .15}).observe(root);
    screens.push(this);
  }
  show(clip, folder = "scenes") {
    if (this.clip === clip) return;
    this.clip = clip;
    const old = [...this.root.children];
    if (!(old.length === 1 && !this.video && old[0].getAttribute("src") === `media/${folder}/${clip}.webp`)) {
      const still = new Image();
      still.alt = "";
      still.className = old.length ? "off" : "";
      still.onload = () => {
        still.classList.remove("off");
        setTimeout(() => old.forEach(e => e.remove()), reduced.matches ? 0 : 900);
      };
      still.src = `media/${folder}/${clip}.webp`;
      this.root.append(still);
    }
    this.video?.pause();
    this.video = null;
    this.play();
  }
  play() {
    if (paused || !this.seen || document.hidden) return this.video?.pause();
    if (!this.video && this.ended !== null) {
      const video = this.video = document.createElement("video");
      Object.assign(video, {muted: true, playsInline: true, loop: !this.ended, className: "off"});
      video.src = `video/${this.clip}${small.matches ? "-small" : ""}.mp4`;
      video.onplaying = () => video.classList.remove("off");
      video.onended = () => this.video === video && this.ended?.();
      video.onerror = () => video.remove();
      this.root.append(video);
    }
    this.video?.play().catch(() => {});
  }
}
new Screen($("#home .screen")).show("hero");

for (const stage of all(".stage")) {
  const clips = [...stage.querySelectorAll(".reel a")];
  let now = 0;
  const pick = i => {
    now = (i + clips.length) % clips.length;
    clips.forEach((a, k) => {
      if (k === now) a.setAttribute("aria-current", "true"); else a.removeAttribute("aria-current");
      a.style.setProperty("--at", 0);
    });
    screen.show(clips[now].dataset.clip);
  };
  const screen = new Screen(stage.querySelector(".screen"), () => pick(now + 1));
  clips.forEach((a, i) => a.onclick = event => {
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    pick(i);
  });
  setInterval(() => {
    const film = screen.seen && screen.video;
    if (film?.duration) clips[now].style.setProperty("--at", film.currentTime / film.duration);
  }, 200);
  pick(0);
}

const still = $("#still");
function showFilms() {
  still.setAttribute("aria-pressed", paused);
  still.textContent = paused ? "Play the films" : "Pause the films";
  screens.forEach(s => s.play());
}
still.onclick = () => { paused = !paused; showFilms(); };
document.addEventListener("visibilitychange", () => screens.forEach(s => s.play()));
showFilms();

const trailer = $("#trailer");
$("#watch").onclick = () => {
  resumeTitle ||= !music.paused;
  music.pause();
  screens.forEach(s => s.video?.pause());
  trailer.showModal();
  trailer.querySelector("video").play().catch(() => {});
};
trailer.onclose = () => {
  trailer.querySelector("video").pause();
  stopTheme();
  screens.forEach(s => s.play());
};

const hall = new Screen($("#classes .screen"), null);
for (const [name, description] of Object.entries(CALLINGS)) {
  const button = document.createElement("button");
  const id = name.toLowerCase();
  const img = new Image();
  img.loading = "lazy";
  img.alt = "";
  img.src = "media/sigil_" + id + ".webp";
  const label = document.createElement("span");
  label.textContent = button.title = name;
  button.append(img, label);
  button.onclick = () => {
    for (const other of $("#sigils").children) other.setAttribute("aria-pressed", other === button);
    $(".detail h2").textContent = name;
    $(".detail p").textContent = description;
    $("#class-guide").href = "manual.html#classes/" + id;
    hall.show(id, "classes");
    if (!reduced.matches) $(".detail").animate([{opacity:.2,transform:"translateY(8px)"},{opacity:1,transform:"none"}],{duration:450});
  };
  $("#sigils").append(button);
  if (name === "Enchanter") button.click();
}

const rising = new IntersectionObserver(entries => entries.forEach(entry => {
  if (!entry.isIntersecting) return;
  entry.target.classList.add("in");
  rising.unobserve(entry.target);
}), {threshold: .12});
for (const e of all(".copy, #facts > *, #story > *, .lore, .orrery, #gallery > h2, .spread > *, .process, .end > *")) {
  e.classList.add("rise");
  rising.observe(e);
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
