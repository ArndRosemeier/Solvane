// Lava: plates of black crust that ride on the melt and pull apart, with the
// glow in the cracks between them. The mesh's uv is metres across and down the
// flow (on a lake: from its middle); its colour is how hot it is (red), how
// near the bank it lies (green) and how fast it runs (blue, in 8 m/s).
// Params: 0 = glow, metres of a plate, 1 on a lake, how much more of the melt
// lies open than on a hillside.

fn lava_hash(c: vec2<f32>) -> vec2<f32> {
    let q = vec2<f32>(dot(c, vec2<f32>(127.1, 311.7)), dot(c, vec2<f32>(269.5, 183.3)));
    return fract(sin(q) * 43758.5453);
}

fn lava_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let s = f * f * (3.0 - 2.0 * f);
    let a = lava_hash(i).x;
    let b = lava_hash(i + vec2<f32>(1.0, 0.0)).x;
    let c = lava_hash(i + vec2<f32>(0.0, 1.0)).x;
    let d = lava_hash(i + vec2<f32>(1.0, 1.0)).x;
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

// x: how far to the crack between two plates (in plates), y: a number of the
// plate's own.
fn lava_plates(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = p - i;
    var near = 9.0;
    var to = vec2<f32>(0.0);
    var own = vec2<f32>(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let g = vec2<f32>(f32(x), f32(y));
            let h = lava_hash(i + g);
            let r = g + h * 0.86 - f;
            let d = dot(r, r);
            if (d < near) { near = d; to = r; own = h; }
        }
    }
    var edge = 9.0;
    for (var y = -2; y <= 2; y++) {
        for (var x = -2; x <= 2; x++) {
            let g = vec2<f32>(f32(x), f32(y));
            let r = g + lava_hash(i + g) * 0.86 - f;
            let apart = r - to;
            if (dot(apart, apart) > 1e-4) {
                edge = min(edge, dot(0.5 * (to + r), normalize(apart)));
            }
        }
    }
    return vec2<f32>(edge, own.y);
}

// x: glow of the cracks 0..1, y: height of the crust, for its relief.
fn lava_skin(p: vec2<f32>, heat: f32, open: f32) -> vec2<f32> {
    let bend = vec2<f32>(lava_noise(p * 1.7), lava_noise(p * 1.7 + 9.3)) - 0.5;
    let q = p + bend * 0.55;
    let big = lava_plates(q);
    let small = lava_plates(q * 3.1 + 4.7);
    let wide = mix(0.012, 0.42, open * open) * (0.25 + 1.5 * lava_noise(p * 0.6 + 2.0));
    let gap = (1.0 - smoothstep(wide * 0.2, wide + 0.025, big.x)) * smoothstep(0.12, 0.5, lava_noise(p * 0.37 + 5.0) + open);
    // Young crust between the great plates has cracks of its own.
    let fine = (1.0 - smoothstep(0.01, 0.10 * (0.3 + open), small.x)) * (0.25 + 0.75 * smoothstep(0.35, 0.8, big.y));
    let glow = clamp(gap + 0.55 * fine * heat, 0.0, 1.0);
    let ropes = 0.5 + 0.5 * sin((q.x + q.y * 0.6 + bend.x * 2.0) * 17.0);
    let up = smoothstep(0.0, 0.16, big.x) * (0.75 + 0.25 * ropes) + 0.35 * smoothstep(0.0, 0.1, small.x);
    return vec2<f32>(glow, up);
}

// The colour of melt by how hot it is, 0..1.
fn lava_colour(t: f32) -> vec3<f32> {
    let dark = vec3<f32>(0.30, 0.012, 0.0);
    let red = vec3<f32>(1.0, 0.09, 0.004);
    let orange = vec3<f32>(1.0, 0.29, 0.02);
    let yellow = vec3<f32>(1.0, 0.62, 0.16);
    return mix(mix(dark, red, smoothstep(0.0, 0.35, t)), mix(orange, yellow, smoothstep(0.65, 1.0, t)), smoothstep(0.3, 0.7, t));
}

fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let plate = m.params[0].y;
    let lake = m.params[0].z;
    let heat = base.color.r;
    let bank = base.color.g;
    let speed = base.color.b * 8.0;
    // Down a flow the plates are drawn out long; on a lake they turn.
    let long = mix(0.62, 1.0, lake);
    let p = m.uv * vec2<f32>(1.0, long) / plate;
    let swirl = vec2<f32>(lava_noise(m.uv * 0.045 + 3.1), lava_noise(m.uv * 0.045 + 11.7)) - 0.5;
    let run = mix(vec2<f32>(0.0, speed * long), swirl * 1.7, lake) / plate;
    // Two copies of the skin that each run a while and start again unseen.
    let every = 9.0;
    let a = fract(m.time / every);
    let b = fract(m.time / every + 0.5);
    // Threads of open melt in the stream, where it runs fast and deep; the
    // rest is crust with hair cracks.
    let thread = lava_noise(vec2<f32>(m.uv.x * 0.34, m.uv.y * 0.06 - m.time * speed * 0.06) + lake * m.uv * 0.02);
    let open = clamp(heat * (1.0 - bank * bank) * (smoothstep(0.38, 0.85, thread) * 1.1 + speed * 0.07 + m.params[0].w), 0.0, 1.0) * mix(1.0, 0.45, lake);
    let sa = lava_skin(p - run * (a - 0.5) * every, heat, open);
    let sb = lava_skin(p - run * (b - 0.5) * every + 17.3, heat, open);
    let skin = mix(sa, sb, smoothstep(0.25, 0.75, abs(2.0 * a - 1.0)));
    // Too far away to see plates, their mean is what is left.
    let px = max(length(fwidth(p)), 1e-4);
    let far = smoothstep(0.2, 0.7, px);
    let glow = mix(skin.x, 0.16 + 0.75 * open, far);
    let breath = 0.75 + 0.5 * lava_noise(m.world_pos.xz * 0.06 + m.time * 0.11);
    // Where much lies open it has cooled: orange, with darker skins on it.
    let tame = m.params[0].w;
    let skins = mix(1.0, 0.42 + 0.62 * lava_noise((p - run * m.time) * 4.3), min(tame * 1.4, 1.0));
    let hot = clamp(glow * (0.34 + 0.4 * heat + 0.34 * open) * breath * skins, 0.0, 1.0);
    // The crust over the melt still shines dully.
    let warm = (0.05 + 0.01 * tame) * heat * open;
    o.emission = lava_colour(hot) * vec3<f32>(1.0, 1.0 - 0.42 * tame, 1.0) * (pow(hot, 1.5) * m.params[0].x) + vec3<f32>(1.0, 0.06, 0.0) * warm;
    let ash = lava_noise(m.world_pos.xz * 0.9);
    o.color = vec4<f32>(mix(vec3<f32>(0.010, 0.009, 0.010), vec3<f32>(0.040, 0.036, 0.036), ash * skin.y), 1.0);
    o.roughness = mix(0.68, 0.96, ash);
    o.metallic = 0.0;
    // The relief of the crust, for as long as its edges are wider than pixels.
    let slope = vec2<f32>(dpdx(skin.y), dpdy(skin.y));
    let dx = dpdx(m.world_pos);
    let dy = dpdy(m.world_pos);
    let n = m.normal;
    let r1 = cross(dy, n);
    let r2 = cross(n, dx);
    let det = dot(dx, r1);
    let tilt = sign(det) * (slope.x * r1 + slope.y * r2) * 0.05 * plate * (1.0 - smoothstep(0.004, 0.03, px));
    o.normal = normalize(max(abs(det), 1e-6) * n - tilt);
    return o;
}
