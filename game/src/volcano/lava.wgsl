// Lava: plates of black crust that ride on the melt and pull apart, with the
// glow in the cracks between them. The mesh's uv is metres across and down the
// flow (on a lake: from its middle); its colour is how hot it is (red), how
// near the bank it lies (green) and how fast it runs (blue, in 8 m/s).
// Params: 0 = glow, metres of a plate, 1 on a lake, how much more of the melt
// lies open than on a hillside; 1 = whether it is gold and not rock, and whether the
// gold runs clean, as a stream does (uv.y is then metres along it), and how
// far its threads are drawn out: less is longer, 0 is as on a chain; last,
// how much of it foams where it runs fast.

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

fn gold_colour(t: f32) -> vec3<f32> {
    let dark = vec3<f32>(0.22, 0.07, 0.008);
    let old = vec3<f32>(0.85, 0.34, 0.035);
    let gold = vec3<f32>(1.0, 0.60, 0.13);
    let white = vec3<f32>(1.0, 0.84, 0.42);
    return mix(mix(dark, old, smoothstep(0.0, 0.3, t)), mix(gold, white, smoothstep(0.7, 1.0, t)), smoothstep(0.25, 0.65, t));
}

// Gold runs clean, without a crust: skins of colder metal drawn out into
// threads and eddies over a melt that shines through. x: how hot, 0..1,
// y: height, for its relief.
fn gold_run(at: vec2<f32>, t: f32) -> vec2<f32> {
    var p = at;
    let slow = t * 0.05;
    for (var k = 1; k <= 3; k++) {
        let f = f32(k);
        p += vec2<f32>(lava_noise(p.yx * 0.7 * f + slow + f * 5.1), lava_noise(p * 0.7 * f - slow + f * 2.3)) * 1.7 / f - 0.85 / f;
    }
    let broad = lava_noise(p * 0.8);
    let ridge = 1.0 - abs(2.0 * lava_noise(p * vec2<f32>(1.6, 2.6) + 7.7) - 1.0);
    let hair = 1.0 - abs(2.0 * lava_noise(p * vec2<f32>(4.3, 6.9) + 1.9) - 1.0);
    let hot = 0.10 + 0.46 * broad * broad + 0.46 * pow(ridge, 6.0) + 0.18 * pow(hair, 6.0) * broad;
    return vec2<f32>(clamp(hot, 0.0, 1.0), broad + 0.4 * ridge);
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
    if (m.params[1].x > 0.5 && max(lake, m.params[1].y) > 0.5) {
        let threads = select(0.16, m.params[1].z, m.params[1].z > 0.0);
        let drawn = m.uv * vec2<f32>(1.0, threads) - vec2<f32>(0.0, m.time * speed * threads);
        let run = gold_run(mix(drawn, m.uv, lake) / plate, m.time);
        let rush = m.uv - vec2<f32>(0.0, m.time * speed);
        let foam = lava_noise(rush * vec2<f32>(1.3, 0.34)) * 0.5 + lava_noise(rush * vec2<f32>(4.1, 1.1) + 3.7) * 0.32 + lava_noise(rush * vec2<f32>(11.0, 3.1) + 8.2) * 0.18;
        let foams = m.params[1].w * smoothstep(0.7, 1.0, base.color.b);
        let smooth_hot = run.x * (0.85 + 0.3 * lava_noise(m.uv * 0.02 + m.time * 0.03));
        let hot = mix(smooth_hot, clamp(smooth_hot * 0.45 + smoothstep(0.34, 0.78, foam) * 0.85, 0.0, 1.0), foams);
        o.emission = gold_colour(hot) * (pow(hot, 1.8) * m.params[0].x);
        o.color = vec4<f32>(0.004, 0.002, 0.001, 1.0);
        o.roughness = 1.0;
        o.metallic = 0.0;
        return o;
    }
    // Too far away to see plates, their mean is what is left.
    let px = max(length(fwidth(p)), 1e-4);
    let far = smoothstep(0.2, 0.7, px);
    let glow = mix(skin.x, 0.16 + 0.75 * open, far);
    let breath = 0.75 + 0.5 * lava_noise(m.world_pos.xz * 0.06 + m.time * 0.11);
    // Where much lies open it has cooled: orange, with darker skins on it.
    let gold = m.params[1].x;
    let tame = m.params[0].w * (1.0 - gold);
    let skins = mix(1.0, 0.42 + 0.62 * lava_noise((p - run * m.time) * 4.3), min(tame * 1.4, 1.0));
    let hot = clamp(glow * (0.34 + 0.4 * heat + 0.34 * open) * breath * skins, 0.0, 1.0);
    // The crust over the melt still shines dully.
    let warm = (0.05 + 0.01 * tame) * heat * open;
    o.emission = mix(lava_colour(hot), gold_colour(hot), gold) * vec3<f32>(1.0, 1.0 - 0.42 * tame, 1.0) * (pow(hot, 1.5) * m.params[0].x) + mix(vec3<f32>(1.0, 0.06, 0.0), vec3<f32>(1.0, 0.42, 0.05), gold) * warm;
    let ash = lava_noise(m.world_pos.xz * 0.9);
    o.color = vec4<f32>(mix(vec3<f32>(0.010, 0.009, 0.010), vec3<f32>(0.040, 0.036, 0.036), ash * skin.y) * mix(vec3<f32>(1.0), vec3<f32>(5.0, 3.0, 1.2), gold), 1.0);
    o.roughness = mix(0.68, 0.96, ash);
    o.metallic = 0.0;
    // The relief of the crust, for as long as its edges are wider than pixels.
    let slope = vec2<f32>(dpdx(skin.y), dpdy(skin.y));
    let dx = dpdx(m.seen_pos);
    let dy = dpdy(m.seen_pos);
    let n = m.normal;
    let r1 = cross(dy, n);
    let r2 = cross(n, dx);
    let det = dot(dx, r1);
    let tilt = sign(det) * (slope.x * r1 + slope.y * r2) * 0.05 * plate * (1.0 - smoothstep(0.004, 0.03, px));
    o.normal = normalize(max(abs(det), 1e-6) * n - tilt);
    return o;
}
