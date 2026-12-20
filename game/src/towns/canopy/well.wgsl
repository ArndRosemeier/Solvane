// The motion lives in the skin of the column. UVs are arc length and
// height in metres, so every well has the same apparent rate of ascent.
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let h = m.uv.y;
    let u = m.uv.x;
    let v = h - m.time * 2.3;
    let ribbon = sin(1.63*u - 0.21*v + 0.63*sin(0.35*h + 0.43*m.time));
    let rim = pow(1.0-clamp(abs(dot(m.normal,m.view_dir)),0.0,1.0),2.5);
    let wave = pow(max(0.0,ribbon),8.0);
    let pos = vec2<f32>(u * 1.4, v * 0.54);
    let jitter = fract(sin(dot(floor(pos),vec2<f32>(43.1,17.4)))*2374.68);
    let shard = abs(fract(pos)-vec2<f32>(0.28+0.44*jitter,0.5));
    let fleck = (1.0-smoothstep(0.038,0.072,shard.x+shard.y*0.42)) * smoothstep(0.45,0.85,jitter);
    let strength = 0.07 + 0.32*rim + 0.14*wave + 0.55*fleck;
    o.color = vec4<f32>(base.color.rgb, strength);
    o.emission = base.color.rgb * (0.86 + 1.9*rim + 1.1*wave + 4.0*fleck);
    // A separate UV strip marks the side current. Its closed state has
    // neither the rising pulse nor the moving flecks of a working well.
    if u > 90.0 && m.params[0].x < 1.5 {
        let amber = m.params[0].x > 0.5;
        let tint = select(vec3<f32>(0.12,0.28,0.42), vec3<f32>(1.0,0.49,0.09), amber);
        let band = pow(0.5+0.5*cos(h*1.6),16.0);
        o.color = vec4<f32>(tint,0.035+0.3*band);
        o.emission = tint * (0.25+band*select(0.6,2.4,amber));
    }
    return o;
}
