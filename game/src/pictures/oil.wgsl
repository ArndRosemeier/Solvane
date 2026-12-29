// A canvas of the Grand Athenaeum. params[0]: the chest of who may walk into
// the pictures, and 1 (0: nobody, and it is only paint).
// How much light a waking picture gives of its own.
const GLOW: f32 = 0.55;
// A step in the nearness across twice this far (m) is an edge.
const EDGE_M: f32 = 0.06;
const STEEP: f32 = 0.10;

fn texel(uv: vec2<f32>, panel: f32) -> vec4<f32> {
    return textureSampleLevel(albedo_tex, albedo_sampler, vec2<f32>(uv.x, (uv.y + panel) * 0.5), 0.0);
}

fn relief(eye: vec3<f32>, ray: vec3<f32>, deep: f32) -> vec2<f32> {
    let hit = meets(eye, ray, deep, 40, 0.0);
    return behind_the_edge(hit.xy, drift(eye, ray), hit.z, deep);
}

// Beside something painted near, the eye sees land that was never painted:
// a ray ends on the near thing's edge there. It gets what lies next to it,
// mirrored, or one stroke's colour would be drawn out into a streak.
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
