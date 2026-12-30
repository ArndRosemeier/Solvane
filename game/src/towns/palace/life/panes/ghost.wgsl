// People who are only a picture, in the glass of the Palace of the Thirteenth
// Hour. Each is one flat sheet just before a pane, and `m.uv` is where on it a
// spot lies, in metres from under the figure's feet (y up). The drawings lie
// side by side in one texture (tools/palace/ghosts.py): red the lines, green
// how much of the body is there, blue how deep inside its outline, alpha the
// arm that swings and, below the half, bare skin. What moves is the drawing itself: it is bent before it is read, by
// the way walked, so that no foot slides.
//
// panes.rs puts STRIDE_WALK, STRIDE_RUN and STRIDE_MAN before this: the
// metres walked while one foot goes round.
//
// params[0]: drawing (100 more: mirrored), the next one, how far it has turned into that (0..1),
//            width: 1 as drawn, -1 mirrored, near 0 seen from the edge
// params[1]: steps (whole number: the near foot comes down), how much of the
//            walk shows, how much of the run, how much of the figure is there
// params[2]: the glass goes from x to y (metres on the sheet), daylight, who:
//            0 Ada and the grand lady, 1 the footman, 2 dancers, 3 cat, 4 frost
// params[3]: frost: how far it has grown, how much of it is left; z: how much
//            larger than life the figure is
const SHEET: vec2<f32> = vec2<f32>(3072.0, 4096.0);
const TAU: f32 = 6.2831853;
const HIP: f32 = 0.95;

struct Ink { line: f32, body: f32, deep: f32, arm: f32 };
struct Cell { at: vec2<f32>, size: vec2<f32>, foot: vec2<f32>, per_m: f32 };

// How the spot on the sheet changes from one pixel to the next.
var<private> right: vec2<f32>;
var<private> down: vec2<f32>;

fn cell(k: i32) -> Cell {
    // The order of ghosts.py: four drawings of people a row.
    if k < 5 {
        return Cell(vec2<f32>(f32(k % 4), f32(k / 4)) * vec2<f32>(768.0, 1024.0), vec2<f32>(768.0, 1024.0), vec2<f32>(430.0, 1000.0), 560.0);
    }
    if k < 10 {
        let x = select(384.0, 330.0, k == 5);
        return Cell(vec2<f32>(f32(k % 4), f32(k / 4)) * vec2<f32>(768.0, 1024.0), vec2<f32>(768.0, 1024.0), vec2<f32>(x, 1000.0), 540.0);
    }
    switch k {
        case 10: { return Cell(vec2<f32>(1536.0, 2048.0), vec2<f32>(768.0, 768.0), vec2<f32>(384.0, 384.0), 768.0); }
        case 11: { return Cell(vec2<f32>(2304.0, 2048.0), vec2<f32>(768.0, 1024.0), vec2<f32>(384.0, 680.0), 1650.0); }
        case 12: { return Cell(vec2<f32>(0.0, 3072.0), vec2<f32>(256.0, 1024.0), vec2<f32>(128.0, 1000.0), 900.0); }
        case 13: { return Cell(vec2<f32>(256.0, 3072.0), vec2<f32>(512.0, 512.0), vec2<f32>(200.0, 480.0), 840.0); }
        case 14: { return Cell(vec2<f32>(768.0, 3072.0), vec2<f32>(768.0, 512.0), vec2<f32>(384.0, 430.0), 1650.0); }
        default: { return Cell(vec2<f32>(1536.0, 3072.0), vec2<f32>(768.0, 768.0), vec2<f32>(384.0, 730.0), 1300.0); }
    }
}

fn ink(k: i32, p: vec2<f32>) -> Ink {
    let c = cell(k);
    let q = c.foot + vec2<f32>(p.x, -p.y) * c.per_m;
    let step = max(length(right), length(down)) * c.per_m;
    let edge = min(min(q.x, q.y), min(c.size.x - q.x, c.size.y - q.y));
    let there = smoothstep(2.0, 3.0 + step, edge);
    if there <= 0.0 { return Ink(0.0, 0.0, 0.0, 0.0); }
    let flat = vec2<f32>(1.0, -1.0) * c.per_m / SHEET;
    let t = textureSampleGrad(albedo_tex, albedo_sampler, (c.at + q) / SHEET, right * flat, down * flat);
    // (Read as a colour: back to the even steps it was written in.)
    let even = pow(t.rgb, vec3<f32>(1.0 / 2.2));
    // A line thinner than a pixel would fade out with the distance.
    // (The file's own noise round a line is no line.)
    let drawn = max(even.r - 0.045, 0.0) / 0.955;
    let line = min(drawn * (1.0 + 0.30 * log2(max(step, 1.0))), 1.0);
    return Ink(line * there, smoothstep(0.25, 0.75, even.g) * there, even.b, (t.a * 255.0 - 128.0) / 127.0);
}

fn over(a: Ink, b: Ink) -> Ink {
    return Ink(max(a.line, b.line * (1.0 - a.body)), max(a.body, b.body), mix(b.deep, a.deep, a.body), a.arm);
}

fn turned(p: vec2<f32>, by: f32) -> vec2<f32> {
    let s = sin(by);
    let c = cos(by);
    return vec2<f32>(c * p.x - s * p.y, s * p.x + c * p.y);
}

// One foot at a part of its round: how far before the hip, how high, how far
// tipped (heel up is less than 0). For the share `down_for` it stands still
// on the ground while the body goes on over it.
struct Foot { x: f32, y: f32, tip: f32 };
fn foot(round: f32, stride: f32, down_for: f32, lift: f32) -> Foot {
    let u = fract(round);
    let reach = stride * down_for;
    if u < down_for {
        let k = u / down_for;
        return Foot(reach * (0.5 - k), 0.0, 0.26 * (1.0 - smoothstep(0.0, 0.18, k)) - 0.72 * smoothstep(0.62, 1.0, k));
    }
    let k = (u - down_for) / (1.0 - down_for);
    let up = sin(3.14159265 * k);
    return Foot(reach * (smoothstep(-0.12, 1.0, k) * 1.0427 - 0.5427), lift * up * up, mix(-0.72, 0.26, smoothstep(0.0, 0.85, k)) - 0.35 * lift * up);
}

// Where the shoe stands, and the drawing's spot for a spot of the sheet: it
// tips about its heel or its toes, whichever is on the floor.
fn shod(p: vec2<f32>, f: Foot, heel: f32, ball: f32) -> vec2<f32> {
    let pivot = vec2<f32>(select(heel, ball, f.tip < 0.0), 0.0);
    return turned(p - vec2<f32>(f.x, f.y) - pivot, -f.tip) + pivot;
}

fn dress(k: i32, sheet: vec2<f32>, steps: f32, walk: f32, run: f32, t: f32) -> Ink {
    let gait = max(walk, run);
    let stride = mix(STRIDE_WALK, STRIDE_RUN, run);
    let near = foot(steps, stride, mix(0.62, 0.40, run), mix(0.05, 0.24, run));
    let far = foot(steps + 0.5, stride, mix(0.62, 0.40, run), mix(0.05, 0.24, run));
    var p = sheet;
    let low = smoothstep(HIP + 0.1, 0.12, p.y);
    // She rises over each foot and comes down between them.
    p.y += gait * mix(0.011, 0.028, run) * cos(2.0 * TAU * steps + 0.6) * (1.0 - 0.75 * low);
    // The skirt goes with the foremost foot and is pushed by the knee...
    let lead = max(near.x, far.x) / (stride * 0.5 * mix(0.62, 0.40, run));
    let front = smoothstep(-0.12, 0.28, p.x) * low;
    p.x += gait * front * mix(0.09, 0.07, run) * (1.0 - clamp(lead, 0.0, 1.0));
    let knee = exp(-pow((p.y - 0.50) / 0.17, 2.0)) * smoothstep(0.0, 0.2, p.x);
    p.x -= gait * knee * 0.05 * (0.5 - 0.5 * cos(2.0 * TAU * steps + 1.2));
    // ...swings from the waist, and its train comes after in waves.
    p.x -= low * gait * 0.018 * sin(TAU * steps - p.y * 2.6);
    let back = smoothstep(0.06, -0.55, p.x) * low;
    let wave = 2.0 * TAU * steps + p.x * 7.0 + p.y * 3.0;
    p.x -= back * (gait * mix(0.024, 0.045, run) * sin(wave) + 0.004 * sin(t * 0.9 + p.x * 5.0));
    p.y -= back * gait * mix(0.012, 0.05, run) * sin(wave + 1.3) * smoothstep(0.02, 0.2, p.y + 0.1);
    // Who stands still breathes and moves the head a little.
    let still = 1.0 - gait;
    p.y -= still * 0.0035 * sin(t * 1.5) * smoothstep(0.9, 1.3, p.y);
    let neck = vec2<f32>(0.0, 1.44);
    let nod = 0.022 * sin(t * 0.43) * still + 0.014 * gait * sin(2.0 * TAU * steps);
    p = mix(p, neck + turned(p - neck, nod), smoothstep(1.40, 1.50, p.y) * smoothstep(-0.32, -0.2, p.x));
    var a = ink(k, p);
    if a.arm > 0.02 {
        let shoulder = vec2<f32>(-0.07, 1.35);
        let swing = 0.11 * gait * sin(TAU * steps + 0.4);
        a = ink(k, shoulder + turned(p - shoulder, swing * a.arm * smoothstep(1.35, 0.9, p.y)));
    }
    if gait <= 0.0 || k > 1 { return a; }
    // Her boots: with the skirt lifted one sees them fly.
    let under = sheet + vec2<f32>(mix(0.07, 0.0, run), 0.0);
    let mine = ink(13, shod(under, near, -0.05, 0.12));
    let other = ink(13, shod(under, far, -0.05, 0.12));
    let boots = over(mine, Ink(other.line * 0.7, other.body, other.deep, 0.0));
    // (What is above her ankles stays under the hem of a skirt let down.)
    let shows = gait * mix(smoothstep(0.17, 0.12, sheet.y), 1.0, run);
    return over(a, Ink(boots.line * shows, boots.body * shows, boots.deep, 0.0));
}

// The joints of the leg as it is drawn.
const HIP_0: vec2<f32> = vec2<f32>(-0.030, 0.950);
const KNEE_0: vec2<f32> = vec2<f32>(-0.030, 0.553);
const ANKLE_0: vec2<f32> = vec2<f32>(-0.050, 0.095);

// A straight drawn leg, bent at the knee and the ankle: each spot belongs to
// the bone on whose side of the joint it lies.
fn leg(p: vec2<f32>, hip: vec2<f32>, f: Foot) -> Ink {
    let pivot = vec2<f32>(select(-0.10, 0.09, f.tip < 0.0), 0.0);
    let ankle = vec2<f32>(f.x, f.y) + pivot + turned(ANKLE_0 - pivot, f.tip);
    let thigh = length(HIP_0 - KNEE_0);
    let shin = length(KNEE_0 - ANKLE_0);
    let way = ankle - hip;
    let far = min(length(way), thigh + shin - 0.001);
    let ahead = way / length(way);
    let along = (thigh * thigh - shin * shin + far * far) / (2.0 * far);
    let out = sqrt(max(thigh * thigh - along * along, 0.0));
    let knee = hip + ahead * along + vec2<f32>(-ahead.y, ahead.x) * out;
    let d1 = normalize(knee - hip);
    let d2 = normalize(ankle - knee);
    var q: vec2<f32>;
    if dot(p - knee, d1 + d2) < 0.0 {
        q = HIP_0 + onto(p - hip, d1, normalize(KNEE_0 - HIP_0));
    } else {
        let sole = turned(vec2<f32>(0.0, -1.0), f.tip);
        if dot(p - ankle, d2 + sole) < 0.0 {
            q = KNEE_0 + onto(p - knee, d2, normalize(ANKLE_0 - KNEE_0));
        } else {
            q = ANKLE_0 + turned(p - ankle, -f.tip);
        }
    }
    return ink(12, q);
}
// The spot as seen from a bone that points along `now`, for one drawn along `was`.
fn onto(p: vec2<f32>, now: vec2<f32>, was: vec2<f32>) -> vec2<f32> {
    let along = dot(p, now);
    let side = now.x * p.y - now.y * p.x;
    return was * along + vec2<f32>(-was.y, was.x) * side;
}

fn footman(sheet: vec2<f32>, steps: f32) -> Ink {
    let near = foot(steps, STRIDE_MAN, 0.60, 0.07);
    let far = foot(steps + 0.5, STRIDE_MAN, 0.60, 0.07);
    let bob = 0.016 * cos(2.0 * TAU * steps + 0.5);
    let hip = vec2<f32>(0.0, 0.925 - bob);
    let a = leg(sheet, hip + vec2<f32>(0.012, 0.0), near);
    let b = leg(sheet, hip, far);
    var p = sheet + vec2<f32>(0.0, bob + 0.012);
    // The tails of his coat swing after his legs. The tray stays level.
    let tails = smoothstep(1.0, 0.55, p.y);
    p.x -= tails * (0.03 * sin(2.0 * TAU * steps + 2.2) - 0.02);
    p.y -= 0.6 * bob * smoothstep(0.16, 0.3, p.x) * smoothstep(1.1, 1.25, p.y);
    return over(ink(5, p), over(a, Ink(b.line * 0.75, b.body, b.deep, 0.0)));
}

fn dancers(drawn: i32, sheet: vec2<f32>, steps: f32) -> Ink {
    let k = drawn % 100;
    var p = sheet;
    let low = smoothstep(1.0, 0.1, p.y);
    // One two three: they sink on the first and rise on the others.
    p.y += 0.022 * cos(TAU * steps) * (1.0 - 0.8 * low);
    p.x -= low * (0.05 * sin(TAU * steps * 0.5 - p.y * 2.0) + 0.02 * sin(TAU * steps + p.x * 6.0));
    p.y -= low * 0.016 * sin(TAU * steps + p.x * 5.0) * smoothstep(0.0, 0.25, p.y);
    p.x -= 0.02 * (p.y - 0.9) * sin(TAU * steps * 0.5);
    return ink(k, p * vec2<f32>(select(1.0, -1.0, drawn >= 100), 1.0));
}

fn cat(k: i32, sheet: vec2<f32>, t: f32) -> Ink {
    var p = sheet;
    if k == 14 {
        p.y -= 0.006 * sin(t * 1.15) * smoothstep(0.03, 0.16, p.y) * smoothstep(0.12, -0.05, p.x);
    } else if k == 11 {
        // The tail hangs over the ledge and thinks its own thoughts.
        let hung = smoothstep(0.01, -0.22, p.y);
        p.x -= hung * (0.035 * sin(t * 1.7 + p.y * 9.0) + 0.02 * sin(t * 0.6));
        p.y -= 0.003 * sin(t * 1.4) * smoothstep(0.05, 0.2, p.y);
    } else {
        p.x -= 0.02 * sin(t * 3.0) * smoothstep(0.28, 0.5, p.y);
    }
    return ink(k, p);
}

fn figure(who: i32, k: i32, m: MaterialIn, p: vec2<f32>) -> Ink {
    let g = m.params[1];
    let steps = g.x;
    switch who {
        case 0: {
            // Only the drawing of a walk walks, only that of a run runs.
            let walks = k == 0 || k == 6;
            return dress(k, p, steps, select(0.0, g.y, walks), select(0.0, g.z, k == 1), m.time);
        }
        case 1: { return footman(p, steps); }
        case 2: { return dancers(k, p, steps); }
        case 3: { return cat(k, p, m.time); }
        default: { return ink(k, p); }
    }
}

// The glass round who moves: how near they are, from a blurred picture of
// their body, and rings of light that run out from them.
fn ripple(k: i32, p: vec2<f32>, t: f32) -> f32 {
    let c = cell(k % 100);
    let q = c.foot + vec2<f32>(select(p.x, -p.x, k >= 100), -p.y) * c.per_m;
    let edge = min(min(q.x, q.y), min(c.size.x - q.x, c.size.y - q.y));
    var near = 0.0;
    for (var i = 0; i < 4; i++) {
        // (Four looks, or one sees the squares of the small picture.)
        let aside = vec2<f32>(f32(i % 2) - 0.5, f32(i / 2) - 0.5) * 44.0;
        near += textureSampleGrad(albedo_tex, albedo_sampler, (c.at + q + aside) / SHEET, vec2<f32>(56.0 / SHEET.x, 0.0), vec2<f32>(0.0, 56.0 / SHEET.y)).g * 0.25;
    }
    near = pow(near, 1.0 / 2.2);
    let ring = 0.5 + 0.5 * sin(near * 26.0 + t * 2.4);
    return ring * ring * ring * smoothstep(0.02, 0.35, near) * smoothstep(4.0, 60.0, edge)
        * smoothstep(0.35, 0.8, cloudy(p * 3.0 + vec2<f32>(0.0, t * 0.5)));
}

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.547);
}
fn cloudy(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let w = f * f * (3.0 - 2.0 * f);
    let a = mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), w.x);
    let b = mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), w.x);
    return mix(a, b, w.y);
}

const BLUE: vec3<f32> = vec3<f32>(0.42, 0.68, 1.0);
const PALE: vec3<f32> = vec3<f32>(0.70, 0.87, 1.0);
const GOLD: vec3<f32> = vec3<f32>(1.0, 0.72, 0.34);

fn frost(m: MaterialIn, sheet: vec2<f32>, line: f32) -> vec2<f32> {
    // From the hand outwards, one frond before the other.
    let angle = atan2(sheet.y, sheet.x);
    let r = (length(sheet) - 0.08) / 0.40;
    let ahead = 0.16 * sin(angle * 3.0 + 1.0) + 0.10 * sin(angle * 7.0) + 0.22 * (cloudy(sheet * 26.0) - 0.5) + 0.12 * (line - 1.0);
    let front = m.params[3].x * 1.35 - r + ahead * m.params[3].x;
    let left = smoothstep(0.0, 0.25, m.params[3].y * 1.3 - cloudy(sheet * 30.0 + 7.0) * 1.7 * (1.0 - m.params[3].y) - 0.02);
    // (Her palm keeps the glass clear.)
    let there = smoothstep(0.0, 0.10, front) * left * smoothstep(0.10, 0.19, length(sheet * vec2<f32>(1.0, 0.8)));
    // (The tip that grows is bright.)
    return vec2<f32>(there, there * (1.0 - smoothstep(0.05, 0.3, front)));
}

fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let who = i32(m.params[2].w + 0.5);
    let wide = m.params[0].w;
    let narrow = select(-1.0, 1.0, wide >= 0.0) * max(abs(wide), 0.02);
    let size = vec2<f32>(narrow, 1.0) * m.params[3].z;
    right = dpdx(m.uv) / size;
    down = dpdy(m.uv) / size;
    let sheet = m.uv / size;
    let day = m.params[2].z;
    let glass = smoothstep(-0.004, 0.004, m.uv.x - m.params[2].x) * smoothstep(-0.004, 0.004, m.params[2].y - m.uv.x);
    let there = mix(m.params[1].w, sqrt(m.params[1].w), day) * glass;
    if there <= 0.0 { discard; }
    var a: Ink;
    var tip = 0.0;
    if who == 4 {
        a = ink(10, sheet * 1.5);
        // (The stem of a frond comes before its leaves.)
        let grown = frost(m, sheet * 1.5, a.line);
        tip = 0.35 * grown.y;
        a = Ink(a.line * grown.x * 0.55, a.body * grown.x * 0.2, 1.0, 0.0);
    } else {
        a = figure(who, i32(m.params[0].x + 0.5), m, sheet);
        let over_to = m.params[0].z;
        if over_to > 0.0 {
            // One drawing is wiped off line by line while the next is drawn.
            let b = figure(who, i32(m.params[0].y + 0.5), m, sheet);
            let n = cloudy(sheet * 9.0) * 0.55 + cloudy(sheet * 31.0) * 0.15;
            let drawn = smoothstep(0.0, 0.3, over_to * 1.32 - n - 0.02);
            let old = 1.0 - smoothstep(0.0, 0.3, over_to * 1.32 - (0.7 - n) + 0.1);
            tip = 0.7 * drawn * (1.0 - drawn) * 4.0 * max(a.line, b.line);
            a = Ink(max(a.line * old, b.line * drawn), mix(a.body, b.body, smoothstep(0.1, 0.9, over_to)), mix(a.deep, b.deep, over_to), mix(a.arm, b.arm, over_to));
        }
    }
    // The glass stirs a little where somebody goes by in it.
    var stir = 0.0;
    let goes = select(m.params[1].y, 1.0, who == 2);
    if who < 3 && goes > 0.0 {
        stir = 0.16 * goes * (1.0 - a.body) * ripple(i32(m.params[0].x + 0.5), sheet, m.time);
    }
    // Seen from the edge there is only one bright line of them left.
    let edge_on = 1.0 - smoothstep(0.05, 0.35, abs(wide));
    let rim = a.body * pow(1.0 - a.deep, 2.0);
    // Light wanders through the lines.
    let wander = cloudy(vec2<f32>(sheet.x * 2.5, sheet.y * 2.5 - m.time * 0.55));
    let warm = smoothstep(0.62, 0.95, cloudy(sheet * 1.7 + vec2<f32>(m.time * 0.11, 3.0))) * mix(0.75, 0.2, day);
    // (By day only the strongest are white; many side by side would be mist.)
    let line = max(pow(a.line, mix(1.0, 1.5, day)), stir);
    let tint = mix(mix(BLUE, PALE, line), GOLD, warm * (1.0 - 0.4 * line));
    let gain = mix(0.72, 1.9, day) * (0.72 + 0.56 * wander + tip + edge_on);
    // By day there is white mist behind the glass, where light alone is not
    // seen: the body is blue glass then, for the lines to stand on.
    let skin = a.body * max(-a.arm, 0.0);
    let veil = a.body * mix(0.20, 0.72, day) + skin * mix(0.16, 0.0, day) + rim * mix(0.22, 0.12, day);
    let cover = clamp(max(line, veil), 0.0, 1.0);
    let ink_share = line / max(line + veil * (1.0 - line), 1e-4);
    let depth = mix(vec3<f32>(0.035, 0.075, 0.15), vec3<f32>(0.03, 0.13, 0.36), day) + BLUE * rim * mix(0.32, 0.04, day)
        + PALE * skin * mix(0.30, 0.34, day);
    o.color = vec4<f32>(0.0, 0.0, 0.0, clamp(cover * there, 0.0, 0.97));
    o.emission = mix(depth, tint * gain, ink_share);
    o.roughness = 1.0;
    o.metallic = 0.0;
    return o;
}
