// A canvas of the Grand Athenaeum. params[0]: the chest of who may walk into
// the pictures, and 1 (0: nobody, and it is only paint).
// How much light a waking picture gives of its own.
const GLOW: f32 = 0.55;

fn texel(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(albedo_tex, albedo_sampler, uv, 0.0);
}

fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    // The axes of the picture's middle, though the wall is round.
    let lean = asin(clamp(m.object_pos.x / 16.62, -0.5, 0.5));
    let side = vec3<f32>(m.normal.z, 0.0, -m.normal.x);
    let out = m.normal * cos(lean) + side * sin(lean);
    let right = vec3<f32>(out.z, 0.0, -out.x);
    let middle = m.world_pos - right * m.object_pos.x - vec3<f32>(0.0, m.object_pos.y, 0.0) - out * m.object_pos.z;
    let here = m.params[0].xyz - middle;
    let awake = m.params[0].w * (1.0 - smoothstep(2.6, 8.5, length(here))) * step(abs(here.y), 3.5);
    if awake <= 0.0 { return o; }
    let ray = vec3<f32>(-dot(m.view_dir, right), -m.view_dir.y, max(dot(m.view_dir, out), 0.05));
    let eye = m.object_pos * vec3<f32>(1.0, 1.0, -1.0) - ray * length(m.seen_pos);
    // It gets its depth late, its strokes one by one before that.
    let spot = relief(eye, ray, smoothstep(0.25, 1.0, awake));
    let paint = brush(spot, STROKE_M, m.time, awake * 0.5);
    let lit = smoothstep(paint.id - 0.1, paint.id, awake * 1.6);
    let color = mix(brush_source(spot), wet(paint), lit);
    // Its own light: by the time one walks in it no longer needs the lamps,
    // and is no brighter than the paint that then covers the screen.
    o.color = vec4<f32>(color * (1.0 - 0.8 * awake), 1.0);
    o.normal = normalize(m.normal + (right * paint.lean.x + vec3<f32>(0.0, paint.lean.y, 0.0)) * 0.22 * lit);
    o.roughness = mix(o.roughness, 0.42, awake);
    o.emission = color * GLOW * awake;
    return o;
}
