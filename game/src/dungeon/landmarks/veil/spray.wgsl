// What tears off a stream of gold: strands that open and close, and drops that
// fly up past it, each column at a pace of its own. It lies just over the
// solid stream. The mesh's uv is metres across and metres up; its colour is how
// far from the stream's middle it lies (green, 0..1, 1 at the sheet's edge) and
// how much has come apart by there (blue, 0..1). Params: 0 = glow, metres a
// second.

fn spray_hash(c: vec2<f32>) -> vec2<f32> {
    let q = vec2<f32>(dot(c, vec2<f32>(127.1, 311.7)), dot(c, vec2<f32>(269.5, 183.3)));
    return fract(sin(q) * 43758.5453);
}

fn spray_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let s = f * f * (3.0 - 2.0 * f);
    let a = spray_hash(i).x;
    let b = spray_hash(i + vec2<f32>(1.0, 0.0)).x;
    let c = spray_hash(i + vec2<f32>(0.0, 1.0)).x;
    let d = spray_hash(i + vec2<f32>(1.0, 1.0)).x;
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

// How much of a drop lies at `p`: a round head with a tail under it, one in
// `share` of the cells, `size` metres wide.
fn spray_drops(p: vec2<f32>, up: f32, size: f32, share: f32, px: f32) -> f32 {
    let x = p.x / size;
    let own = spray_hash(vec2<f32>(floor(x), size * 91.0));
    let y = (p.y - up * (0.7 + 0.7 * own.x)) / (size * 3.4) + own.y * 13.0;
    let h = spray_hash(vec2<f32>(floor(x) + size * 37.0, floor(y)));
    let big = 0.5 + 0.5 * h.y;
    let q = vec2<f32>(fract(x) - 0.5 - (h.y - 0.5) * 0.4, fract(y) - 0.62);
    let tail = select(1.0, 1.0 + 0.9 * abs(q.y) * 2.6, q.y < 0.0);
    let d = length(vec2<f32>(q.x * tail, q.y * select(2.7, 0.95, q.y < 0.0)) / big);
    let soft = clamp(px / size, 0.04, 0.4);
    let one = (1.0 - smoothstep(0.32 - soft, 0.32 + soft * 0.5, d)) * step(h.x, share);
    return one * (1.0 - smoothstep(0.7, 1.4, px / size));
}

fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let edge = base.color.g;
    let torn = base.color.b;
    let up = m.time * m.params[0].y;
    let px = max(length(fwidth(m.uv)), 1e-4);
    // It sways as it goes.
    let p = m.uv + vec2<f32>((spray_noise(vec2<f32>(m.uv.x * 0.2, (m.uv.y - up) * 0.16)) - 0.5) * 1.3, 0.0);
    let broad = spray_noise(vec2<f32>(p.x * 0.62, (p.y - up) * 0.15));
    let fine = spray_noise(vec2<f32>(p.x * 2.3 + 7.0, (p.y - up * 1.25) * 0.42));
    let hair = spray_noise(vec2<f32>(p.x * 6.1 + 3.0, (p.y - up * 1.5) * 0.9));
    let much = 0.46 * broad + 0.34 * fine + 0.2 * hair;
    let bar = 0.47 + 0.30 * edge * edge + 0.10 * torn;
    let strand = smoothstep(bar, bar + 0.05, much) * (1.0 - smoothstep(0.6, 0.9, edge));
    let share = mix(0.34, 0.12, edge * edge) + 0.16 * torn;
    let drops = max(spray_drops(p, up * 1.2, 1.05, share * 0.5, px), max(spray_drops(p + 5.3, up * 1.45, 0.58, share, px), spray_drops(p + 9.1, up * 1.7, 0.31, share, px)));
    let hot = clamp(0.45 + 0.75 * hair * fine + 0.45 * drops, 0.0, 1.0);
    let gold = mix(vec3<f32>(0.95, 0.42, 0.05), mix(vec3<f32>(1.0, 0.66, 0.17), vec3<f32>(1.0, 0.87, 0.5), smoothstep(0.7, 1.0, hot)), smoothstep(0.3, 0.7, hot));
    o.color = vec4<f32>(0.004, 0.002, 0.001, clamp(max(strand * 0.92, drops) * (1.0 - smoothstep(0.93, 1.0, edge)), 0.0, 1.0));
    o.emission = gold * (m.params[0].x * (0.5 + 0.5 * hot * hot));
    o.roughness = 1.0;
    o.metallic = 0.0;
    return o;
}
