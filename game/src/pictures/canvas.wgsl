// A picture with depth: where the eye's ray meets the painted land behind the
// canvas. Used by the canvas in the hall (oil.wgsl) and by the way in
// (step_in.wgsl), which supply `texel(uv)`: the picture in the upper half,
// how near each spot of it is in the lower.
const CANVAS: vec2<f32> = vec2<f32>(6.76, 4.44);
// From here the picture looks as it was painted, however deep it is.
const VIEW_M: f32 = 4.2;
const FAR: f32 = 0.13;
// A step in the nearness across twice this far (m) is an edge.
const EDGE_M: f32 = 0.06;
const STEEP: f32 = 0.10;

fn mirrored(uv: vec2<f32>) -> vec2<f32> {
    return 1.0 - abs(1.0 - fract(uv * 0.5) * 2.0);
}
fn canvas_uv(p: vec2<f32>) -> vec2<f32> {
    return mirrored(vec2<f32>(p.x, -p.y) / CANVAS + 0.5);
}
fn brush_source(p: vec2<f32>) -> vec3<f32> {
    let uv = canvas_uv(p);
    return texel(vec2<f32>(uv.x, clamp(uv.y, 0.004, 0.996) * 0.5)).rgb;
}
fn nearness(p: vec2<f32>) -> f32 {
    let uv = canvas_uv(p);
    let near = texel(vec2<f32>(uv.x, 0.5 + clamp(uv.y, 0.004, 0.996) * 0.5)).r;
    // (Read as a colour: back to the even steps it was written in.)
    return pow(near, 1.0 / 2.2);
}

// Where a ray from `eye` meets the picture's relief. x right, y up, z into
// the wall, metres from the canvas's middle; `deep` 0 flat, 1 all its depth.
fn relief(eye: vec3<f32>, ray: vec3<f32>, deep: f32) -> vec2<f32> {
    let steps = 40;
    let first = VIEW_M / (VIEW_M + max(eye.z + 0.25, 0.0));
    let last = mix(1.0, FAR, deep);
    var s = first;
    var before = first;
    var inside = true;
    var at = vec2<f32>(0.0);
    var near = 1.0;
    for (var i = 0; i <= steps; i++) {
        s = mix(first, last, f32(i) / f32(steps));
        let z = VIEW_M / s - VIEW_M;
        at = (eye.xy + ray.xy * ((z - eye.z) / ray.z)) * s;
        near = mix(1.0, mix(FAR, 1.0, nearness(at)), deep);
        if s <= near + 1e-4 {
            if !inside || i == 0 && eye.z < 0.0 { break; }
        } else { inside = false; }
        before = s;
    }
    var lo = before;
    var hi = s;
    for (var i = 0; i < 6; i++) {
        let m = 0.5 * (lo + hi);
        let z = VIEW_M / m - VIEW_M;
        at = (eye.xy + ray.xy * ((z - eye.z) / ray.z)) * m;
        near = mix(1.0, mix(FAR, 1.0, nearness(at)), deep);
        if m <= near { hi = m; } else { lo = m; }
    }
    return behind_the_edge(at, eye.xy - ray.xy / ray.z * (VIEW_M + eye.z), lo, deep);
}

// Beside something painted near, the eye sees land that was never painted:
// a ray ends on the near thing's edge there. It gets what lies next to it,
// mirrored, or one stroke's colour would be drawn out into a streak.
// `way`: how the ray's spot moves on the canvas as it goes less deep.
fn behind_the_edge(edge: vec2<f32>, way: vec2<f32>, s: f32, deep: f32) -> vec2<f32> {
    let pace = length(way);
    if pace < 0.05 { return edge; }
    let on = -way / pace;
    let clear = edge - on * EDGE_M;
    let far = mix(1.0, mix(FAR, 1.0, nearness(clear)), deep);
    let near = mix(1.0, mix(FAR, 1.0, nearness(edge + on * EDGE_M)), deep);
    if near - far < STEEP * deep { return edge; }
    return clear - on * max(s - far, 0.0) * pace;
}

// The light on wet paint, from the lamps over the pictures.
fn wet(paint: Paint) -> vec3<f32> {
    let shine = dot(paint.lean, vec2<f32>(-0.53, 0.848));
    return paint.color * (1.0 + 0.3 * shine) + 0.04 * pow(max(shine, 0.0), 3.0);
}
// A broad stroke in the pictures (metres of canvas).
const STROKE_M: f32 = 0.10;
