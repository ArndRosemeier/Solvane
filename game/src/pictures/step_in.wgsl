// The way into a picture, over the whole screen: the same relief and the same
// strokes as on the canvas (oil.wgsl), from the camera that came up to it.
// The picture hangs again and again behind itself, every other one mirrored,
// so the flight never ends: the next one opens ahead, stroke by stroke.
// p[0] eye (metres from the canvas's middle, x right, y up, z into it) and
// clock, p[1..3] the camera's right, up and forward with the lens in them,
// p[1].w how much of the canvas's shares of the screen is covered, p[2].w how
// many of the strokes are gone again, p[3].w 1 or -1: this picture mirrored,
// p[4] the eye before the next picture and how far of the way there is gone.
// Four pictures above each other: as painted, its nearness, and the same two
// for the land behind its near things (behind.rs).
// A face the eye skims along so much is the side of something near, which
// was never painted: the land behind it shows.
const SKIMS: f32 = 2.5;
const BESIDE_M: f32 = 0.035;

fn texel(uv: vec2<f32>, panel: f32) -> vec4<f32> {
    return picture(vec2<f32>(uv.x, (uv.y + panel) * 0.25));
}

fn relief(eye: vec3<f32>, ray: vec3<f32>) -> vec2<f32> {
    let way = drift(eye, ray);
    let pace = length(way);
    // As many steps as the ray crosses canvas, so nothing thin is missed.
    let far = pace * (VIEW_M / (VIEW_M + max(eye.z, 0.0)) - FAR);
    let hit = meets(eye, ray, 1.0, i32(clamp(far / 0.03, 24.0, 160.0)), 0.0);
    if pace < 0.05 { return hit.xy; }
    // Where the ray came from, and where it goes on.
    let on = way / pace * BESIDE_M;
    let side = max(nearness(hit.xy), nearness(hit.xy - on)) - nearness(hit.xy + on);
    if (1.0 - FAR) * side * pace < 2.0 * BESIDE_M * SKIMS { return hit.xy; }
    return meets(eye, ray, 1.0, i32(clamp(far / 0.08, 24.0, 60.0)), BEHIND).xy;
}

fn lattice(p: vec2<f32>, k: f32) -> f32 {
    let c = floor(p);
    let f = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), p - c);
    let low = mix(brush_hash(c, k).x, brush_hash(c + vec2<f32>(1.0, 0.0), k).x, f.x);
    let high = mix(brush_hash(c + vec2<f32>(0.0, 1.0), k).x, brush_hash(c + 1.0, k).x, f.x);
    return mix(low, high, f.y);
}

// Whether the next picture has opened where the ray meets its canvas: from
// its middle outwards, with torn edges.
fn opened(eye: vec3<f32>, ray: vec3<f32>, gone: f32) -> bool {
    let at = eye.xy - ray.xy / ray.z * eye.z;
    let torn = 0.55 * lattice(at * 1.7, 3.0) + 0.3 * lattice(at * 5.0, 4.0) + 0.15 * lattice(at * 14.0, 5.0);
    let open = 0.75 * smoothstep(0.0, 0.45, gone) + 3.0 * smoothstep(0.55, 1.0, gone);
    return length(at / CANVAS * 2.0) * (0.6 + 0.8 * torn) < open;
}

fn shade(uv: vec2<f32>, p: array<vec4<f32>,8>) -> vec4<f32> {
    let look = normalize(p[3].xyz + (2.0 * uv.x - 1.0) * p[1].xyz + (1.0 - 2.0 * uv.y) * p[2].xyz);
    var ray = vec3<f32>(look.x * p[3].w, look.y, max(look.z, 0.05));
    var eye = p[0].xyz;
    let mirrored = ray * vec3<f32>(-1.0, 1.0, 1.0);
    if opened(p[4].xyz, mirrored, p[4].w) {
        eye = p[4].xyz;
        ray = mirrored;
    }
    let paint = brush(relief(eye, ray), STROKE_M, p[0].w, 0.5);
    let gone = smoothstep(paint.id - 0.08, paint.id, p[2].w * 1.08);
    return vec4<f32>(wet(paint), p[1].w * (1.0 - gone));
}
