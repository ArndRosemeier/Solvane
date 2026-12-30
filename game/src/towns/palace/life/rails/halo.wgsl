// The soft light round one of the small lights: a ball that is thickest where
// one looks through its middle and nothing at its rim.
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let deep = clamp(dot(normalize(m.normal), m.view_dir), 0.0, 1.0);
    let heart = pow(deep, 14.0);
    o.color = vec4<f32>(0.0, 0.0, 0.0, 0.26 * pow(deep, 5.0) + 0.45 * heart);
    o.emission = mix(vec3<f32>(1.7, 0.72, 0.16), vec3<f32>(4.6, 2.7, 1.0), heart);
    o.roughness = 1.0;
    o.metallic = 0.0;
    return o;
}
