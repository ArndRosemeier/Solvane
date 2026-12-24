// The four moving faces of the drowned academy. params[0].x picks the look:
// 0 the sea behind panes, 1 a standing sheet of water, 2 arcs and beams,
// 3 mirrors. params[0].y = 1 makes the sheet plain river water. params[1..3].xyz are the middles of the rooms under the sea.
fn t_hash(q: vec2<f32>) -> f32 {
    return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.547);
}
fn t_noise(q: vec2<f32>) -> f32 {
    let c = floor(q);
    let s = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), fract(q));
    return mix(mix(t_hash(c), t_hash(c + vec2<f32>(1.0, 0.0)), s.x),
        mix(t_hash(c + vec2<f32>(0.0, 1.0)), t_hash(c + vec2<f32>(1.0)), s.x), s.y);
}
fn t_fbm(q: vec2<f32>) -> f32 {
    return 0.55 * t_noise(q) + 0.28 * t_noise(q * 2.13 + 7.1) + 0.17 * t_noise(q * 4.41 + 3.7);
}
// Light bent by the waves far above: bright threads between dark cells.
fn t_web(q: vec2<f32>, t: f32) -> f32 {
    let a = t_noise(q + vec2<f32>(t * 0.21, t * 0.13));
    let b = t_noise(q * 1.37 - vec2<f32>(t * 0.17, -t * 0.19) + 9.0);
    return pow(1.0 - abs(a - b), 9.0);
}
fn t_wrap(a: f32) -> f32 {
    return a - 6.2831853 * floor(a / 6.2831853 + 0.5);
}
// How dark a long beast is at (u along it, v over its line): a body that
// swells and tapers, a tail that beats, fins and a ragged crest.
fn t_beast(u0: f32, v0: f32, t: f32, size: f32) -> f32 {
    let u = u0 / size;
    let along = u * 0.5 + 0.5;
    let v = v0 / size - sin(u * 3.1 - t * 0.7) * 0.055 * (1.35 - along);
    let body = 0.15 * pow(max(along, 0.0), 0.62) * pow(max(1.0 - along, 0.0), 0.34) * 1.75;
    let jaw = 0.018 * smoothstep(0.78, 0.96, along);
    var d = abs(v + jaw) - body;
    let tail = abs(v) - 0.17 * smoothstep(-0.8, -1.02, u) * step(-1.06, u);
    d = min(d, select(1.0, tail, u < -0.8));
    let fin = (u - 0.28) * 0.9 + v;
    let stroke = 0.27 + 0.05 * sin(t * 0.7);
    if u > -0.12 && u < 0.32 && v < 0.0 {
        d = min(d, max(abs(fin) - 0.055 * (1.0 + v / stroke), -v - stroke));
    }
    if v > 0.0 && u > -0.62 && u < 0.5 {
        let crest = 0.045 * (0.6 + 0.4 * sin(u * 61.0));
        d = min(d, v - body - crest);
    }
    let inside = 1.0 - smoothstep(-0.006, 0.02, d);
    return inside * step(abs(u), 1.07);
}
fn t_ring(p: vec3<f32>, d: vec3<f32>, r: f32) -> vec3<f32> {
    // Where the ray leaves the upright cylinder of radius r round the origin.
    let a = max(dot(d.xz, d.xz), 1e-4);
    let b = dot(p.xz, d.xz);
    let c = dot(p.xz, p.xz) - r * r;
    let k = (-b + sqrt(max(b * b - a * c, 0.0))) / a;
    return p + d * k;
}
// From the middle of the nearest of those rooms to the point being drawn.
fn t_from_heart(m: MaterialIn) -> vec3<f32> {
    var best = m.world_pos - m.params[1].xyz;
    for (var i = 2; i < 4; i = i + 1) {
        let p = m.world_pos - m.params[i].xyz;
        best = select(best, p, dot(p, p) < dot(best, best));
    }
    return best;
}
fn t_sea(m: MaterialIn, d: vec3<f32>) -> vec3<f32> {
    let t = m.time;
    let p = t_from_heart(m);
    let up = clamp(d.y * 0.5 + 0.5, 0.0, 1.0);
    var c = mix(vec3<f32>(0.002, 0.012, 0.022), vec3<f32>(0.007, 0.056, 0.080), pow(up, 2.4));
    c += vec3<f32>(0.02, 0.17, 0.18) * pow(up, 7.0);
    // Silt that hangs in the water, and shafts of light that lean with the swell.
    let turn = atan2(d.x, d.z);
    let shaft = pow(t_fbm(vec2<f32>(turn * 7.0 + d.y * 1.3 + t * 0.012, t * 0.045)), 3.0);
    c += vec3<f32>(0.05, 0.25, 0.27) * shaft * smoothstep(0.0, 0.8, d.y);
    if d.y > 0.12 {
        // The underside of the waves: broad slow glints, brightest overhead.
        let q = p.xz + d.xz * (48.0 / d.y);
        let swell = t_fbm(q * 0.021 + vec2<f32>(t * 0.02, 0.0));
        c += vec3<f32>(0.03, 0.17, 0.18) * t_web(q * 0.05 + swell * 1.6, t) * swell * smoothstep(0.25, 0.95, d.y);
    }
    // Moon light through it all: a violet shimmer straight above.
    c += vec3<f32>(0.10, 0.07, 0.19) * pow(max(d.y, 0.0), 10.0);
    // Shoals: small bright flecks that turn together.
    let near = t_ring(p, d, 46.0);
    let na = atan2(near.x, near.z);
    let cell = vec2<f32>(na * 26.0 - t * 0.23, near.y * 0.8 + sin(na * 5.0 + t * 0.2) * 1.4);
    let row = floor(cell.y);
    let id = vec2<f32>(floor(cell.x + 0.5 * row + t_hash(vec2<f32>(row, 1.0)) * 3.0), row);
    let spot = vec2<f32>(fract(cell.x + 0.5 * row + t_hash(vec2<f32>(row, 1.0)) * 3.0), fract(cell.y)) - 0.5;
    let f = spot - 0.62 * (vec2<f32>(t_hash(id), t_hash(id + 5.0)) - 0.5);
    let shoal = smoothstep(0.56, 0.74, t_noise(vec2<f32>(na * 2.3 - t * 0.016, near.y * 0.07 + 3.0)));
    // A body that tapers to a forked tail, and one in three missing.
    let slim = abs(f.y) - 0.052 * (1.0 - pow(abs(f.x * 5.2), 2.0)) - 0.03 * smoothstep(0.1, 0.24, f.x) * step(f.x, 0.24);
    let fish = (1.0 - smoothstep(0.0, 0.03, slim)) * step(abs(f.x), 0.24) * step(0.34, t_hash(id + 11.0));
    c += vec3<f32>(0.07, 0.22, 0.24) * fish * shoal * (0.35 + 0.65 * max(sin(t * 1.7 + t_hash(id) * 9.0), 0.0));
    // The beasts: one far off and vast, one nearer and faster.
    let far = t_ring(p, d, 84.0);
    let fa = atan2(far.x, far.z);
    let a1 = t_wrap(fa - 0.021 * t + 1.35) * 84.0;
    let b1 = t_beast(a1, far.y - 47.0 - 3.0 * sin(t * 0.05), t, 34.0);
    c = mix(c, vec3<f32>(0.001, 0.006, 0.011) + c * 0.06, b1 * 0.96);
    let spots = smoothstep(0.93, 0.97, t_hash(floor(vec2<f32>(a1 * 0.8, far.y * 1.6))));
    c += vec3<f32>(0.05, 0.30, 0.34) * spots * b1 * (0.5 + 0.5 * sin(t * 0.8 + a1 * 0.3));
    let a2 = -t_wrap(near.y * 0.0 + na + 0.037 * t - 2.2) * 46.0;
    let b2 = t_beast(a2, near.y - 27.0 - 2.0 * sin(t * 0.11), t * 1.9, 11.0);
    c = mix(c, c * 0.2, b2 * 0.9);
    return c;
}
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let kind = m.params[0].x;
    let t = m.time;
    let facing = clamp(abs(dot(m.normal, m.view_dir)), 0.0, 1.0);
    if kind < 0.5 {
        let wob = 0.02 * (vec3<f32>(t_noise(m.world_pos.xy * 0.9), t_noise(m.world_pos.yz * 0.9), t_noise(m.world_pos.zx * 0.9)) - 0.5);
        var c = t_sea(m, normalize(-m.view_dir + wob));
        // Weed and salt creep in from the leads; old scratches catch light.
        let e = min(min(m.uv.x, 1.0 - m.uv.x), min(m.uv.y, 1.0 - m.uv.y));
        let grit = t_fbm(m.world_pos.xz * 1.9 + m.world_pos.y * 1.3);
        let weed = 1.0 - smoothstep(0.02, 0.17, e + (grit - 0.5) * 0.22);
        c = mix(c, vec3<f32>(0.006, 0.02, 0.016), weed * 0.86);
        let salt = smoothstep(0.62, 0.8, grit) * (1.0 - smoothstep(0.1, 0.42, e));
        o.color = vec4<f32>(mix(vec3<f32>(0.004, 0.012, 0.014), vec3<f32>(0.36, 0.42, 0.42), salt * 0.5), 1.0);
        o.emission = c * 1.25;
        o.roughness = mix(0.13, 0.8, max(weed, salt));
        o.metallic = 0.0;
        return o;
    }
    if kind < 1.5 {
        let q = vec2<f32>(m.uv.x, m.uv.y);
        let fall = q.y * 0.55 + t * 0.62;
        let ripple = t_fbm(vec2<f32>(q.x * 1.6 + 0.4 * sin(q.y * 0.7 + t * 0.5), fall));
        let fine = t_noise(vec2<f32>(q.x * 7.3 + ripple * 2.0, fall * 3.1));
        let web = t_web(q * 0.62 + ripple * 0.5, t * 2.4);
        let rim = pow(1.0 - facing, 2.0);
        let foam = smoothstep(0.58, 0.86, ripple * 0.62 + fine * 0.48) + smoothstep(0.55, 0.0, q.y) * 0.75 * fine;
        let plain = m.params[0].y;
        let tint = mix(vec3<f32>(0.03, 0.33, 0.38), vec3<f32>(0.13, 0.17, 0.15), plain);
        o.color = vec4<f32>(mix(tint * 0.5, vec3<f32>(0.75, 0.93, 0.95), foam * 0.6), clamp(0.60 + 0.22 * foam + 0.18 * rim, 0.0, 0.95));
        let glow = tint * (0.16 + 0.75 * web + 0.3 * ripple) + vec3<f32>(0.28, 0.42, 0.52) * foam * 0.32 + vec3<f32>(0.18, 0.12, 0.34) * rim * 0.5;
        o.emission = glow * (1.0 - 0.94 * plain);
        o.roughness = 0.12;
        return o;
    }
    if kind < 2.5 {
        // uv.x runs -1..1 across, uv.y in metres along; over 90 it is a beam.
        if m.uv.y > 90.0 {
            let h = m.uv.y - 90.0;
            let sway = t_fbm(vec2<f32>(m.uv.x * 2.0, h * 0.21 + t * 0.7));
            let core = pow(max(1.0 - abs(m.uv.x), 0.0), 2.2);
            let k = core * (0.24 + 0.5 * sway);
            o.color = vec4<f32>(base.color.rgb, k * 0.55);
            o.emission = base.color.rgb * k * 2.3;
            return o;
        }
        let beat = floor(t * 11.0);
        let key = floor(m.world_pos.y * 0.05) + beat;
        let live = step(0.42, t_hash(vec2<f32>(beat * 0.37, 3.0)));
        let jag = (t_noise(vec2<f32>(m.uv.y * 1.7, key * 3.1)) - 0.5) * 1.1 + (t_noise(vec2<f32>(m.uv.y * 6.0, key * 5.3)) - 0.5) * 0.42;
        let line = exp(-abs(m.uv.x - jag) * 17.0);
        let haze = exp(-abs(m.uv.x - jag) * 3.6);
        let k = line * (0.35 + 0.65 * live) + haze * 0.16;
        o.color = vec4<f32>(base.color.rgb, clamp(k, 0.0, 1.0));
        o.emission = base.color.rgb * (haze * 0.7 + line * 5.5) * (0.35 + 0.65 * live) + vec3<f32>(line * 1.8 * live);
        return o;
    }
    // A mirror: the hall behind the glass runs on longer than it should, and
    // one of its candles is always further off than the last time.
    let n = normalize(m.normal);
    let r = reflect(-m.view_dir, n);
    let depth = max(dot(r, n), 0.08);
    let side = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), n));
    let start = vec2<f32>(dot(m.world_pos, side), m.object_pos.y);
    var c = vec3<f32>(0.004, 0.006, 0.012);
    for (var i = 0; i < 5; i = i + 1) {
        let z = 4.0 + f32(i) * 6.5;
        let q = start + vec2<f32>(dot(r, side), r.y) * (z / depth);
        let fade = exp(-f32(i) * 0.42);
        let post = 1.0 - smoothstep(0.32, 0.5, abs(fract(q.x / 7.0 + 0.5) - 0.5) * 7.0);
        c = mix(c, vec3<f32>(0.03, 0.032, 0.05) * fade, post * step(0.0, q.y) * step(q.y, 11.0) * 0.8);
        let lamp = vec2<f32>((fract(q.x / 14.0 + 0.27 * f32(i)) - 0.5) * 14.0, q.y - 4.6 - sin(t * 0.3 + f32(i)) * 0.3);
        c += vec3<f32>(0.25, 0.19, 0.55) * fade * exp(-dot(lamp, lamp) * 1.4);
        c += vec3<f32>(0.03, 0.025, 0.07) * fade * exp(-dot(lamp, lamp) * 0.08);
    }
    let cloud = t_fbm(m.uv * vec2<f32>(3.0, 6.0) + 1.7);
    let e2 = min(min(m.uv.x, 1.0 - m.uv.x), min(m.uv.y, 1.0 - m.uv.y));
    let blind = smoothstep(0.16, 0.0, e2 + (cloud - 0.5) * 0.2);
    let sheen = pow(1.0 - facing, 3.0);
    c = c * (1.0 - blind * 0.9) + vec3<f32>(0.03, 0.035, 0.06) * sheen;
    o.color = vec4<f32>(mix(vec3<f32>(0.03, 0.034, 0.045), vec3<f32>(0.12, 0.115, 0.11), blind), 1.0);
    o.emission = c * 1.5 * base.color.rgb;
    o.metallic = 0.75 * (1.0 - blind);
    o.roughness = mix(0.16, 0.8, blind);
    return o;
}
