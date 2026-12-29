// The way into a picture, over the whole screen: the same relief and the same
// strokes as on the canvas (oil.wgsl), from the camera that came up to it.
// p[0] eye (metres from the canvas's middle, x right, y up, z into it) and
// clock, p[1..3] the camera's right, up and forward with the lens in them,
// p[1].w how much of the canvas's shares of the screen is covered, p[2].w how
// many of the strokes are gone again.
fn texel(uv: vec2<f32>) -> vec4<f32> { return picture(uv); }

fn shade(uv: vec2<f32>, p: array<vec4<f32>,8>) -> vec4<f32> {
    let ray = normalize(p[3].xyz + (2.0 * uv.x - 1.0) * p[1].xyz + (1.0 - 2.0 * uv.y) * p[2].xyz);
    let spot = relief(p[0].xyz, vec3<f32>(ray.xy, max(ray.z, 0.05)), 1.0);
    let paint = brush(spot, STROKE_M, p[0].w, 0.5);
    let gone = smoothstep(paint.id - 0.08, paint.id, p[2].w * 1.08);
    return vec4<f32>(wet(paint), p[1].w * (1.0 - gone));
}
