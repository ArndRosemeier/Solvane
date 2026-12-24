// The two moving looks under Thornwall. params[0].x picks one: 0 what lives
// in the briar (its veins and its heart), 1 light that falls through dust.
// params[1].xyz is the heart, in the world: every vein beats after it.
fn b_hash(q: vec2<f32>) -> f32 {
    return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.547);
}
fn b_noise(q: vec2<f32>) -> f32 {
    let c = floor(q);
    let s = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), fract(q));
    return mix(mix(b_hash(c), b_hash(c + vec2<f32>(1.0, 0.0)), s.x),
        mix(b_hash(c + vec2<f32>(0.0, 1.0)), b_hash(c + vec2<f32>(1.0)), s.x), s.y);
}
// Two strokes and a rest, once in three seconds.
fn b_beat(t: f32) -> f32 {
    let f = fract(t / 3.0);
    return exp(-pow((f - 0.10) * 13.0, 2.0)) + 0.62 * exp(-pow((f - 0.27) * 11.0, 2.0));
}
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let facing = clamp(abs(dot(m.normal, m.view_dir)), 0.0, 1.0);
    if m.params[0].x < 0.5 {
        let away = length(m.world_pos - m.params[1].xyz);
        let beat = b_beat(m.time - away * 0.035);
        let p = m.world_pos;
        let flesh = b_noise(vec2<f32>(p.x + p.z, p.y) * 2.3) * 0.6
            + b_noise(vec2<f32>(p.x - p.z, p.y * 1.3) * 7.1) * 0.4;
        let thread = pow(1.0 - abs(flesh * 2.0 - 1.0), 5.0);
        o.color = vec4<f32>(base.color.rgb * 0.12, 1.0);
        o.emission = base.color.rgb * (0.16 + 0.72 * thread + 0.3 * facing) * (0.42 + 1.75 * beat);
        o.roughness = 0.35;
        o.metallic = 0.0;
        return o;
    }
    // uv.x runs 0..1 across the light, uv.y from its source to its end.
    let across = 1.0 - abs(m.uv.x * 2.0 - 1.0);
    let edge = smoothstep(0.0, 0.55, across);
    let ends = smoothstep(0.0, 0.06, m.uv.y) * smoothstep(1.0, 0.55, m.uv.y);
    let streak = b_noise(vec2<f32>(m.uv.x * 9.0 + 0.05 * m.time, 0.4 * m.uv.y));
    let dust = b_noise(vec2<f32>(m.uv.x * 5.0 - 0.03 * m.time, m.uv.y * 4.0 + 0.05 * m.time));
    let k = edge * ends * (0.35 + 0.65 * streak) * (0.55 + 0.45 * dust) * base.color.a;
    o.color = vec4<f32>(base.color.rgb, k * 0.16);
    o.emission = base.color.rgb * k * 0.42;
    o.roughness = 1.0;
    return o;
}
