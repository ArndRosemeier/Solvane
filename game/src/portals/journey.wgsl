// Look into the passage from either side. Keep depth at the sill so the
// ground and the back of the gatehouse stay outside.
fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    let right = vec3<f32>(m.normal.z,0.,-m.normal.x);
    let ray = vec3<f32>(-dot(right,m.view_dir), -m.view_dir.y*m.params[3].y,
                         abs(dot(m.normal,m.view_dir)));
    var o = base;
    o.color = vec4<f32>(0.,0.,0.,1.);
    o.emission = tunnel(m.uv,ray,m.time,m.params);
    return o;
}
