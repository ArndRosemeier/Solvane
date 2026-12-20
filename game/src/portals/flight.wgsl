// The first ray goes through the same spot in the doorway as the world
// camera. Pull the camera through the opening, then let the exit iris grow.
fn shade(uv: vec2<f32>, p: array<vec4<f32>,8>) -> vec4<f32> {
    let exit = p[6].w;
    let enter = smoothstep(0.,0.48,p[5].w + 0.48*exit);
    let xy = vec2<f32>(2.*uv.x-1.,1.-2.*uv.y);
    let aspect = length(p[5].xyz)/max(1e-5,length(p[6].xyz));
    let plane = xy * vec2<f32>(aspect,1.);
    let r = length(plane);
    let iris = exit*exit*length(vec2<f32>(aspect,1.))*1.12;
    let alpha = (1.-smoothstep(0.82,1.,exit))*smoothstep(-0.09,0.,r-iris);
    let through = p[7].xyz + xy.x*p[5].xyz + xy.y*p[6].xyz;
    // Keep the handedness of the entry face through the entire flight.
    let axial = vec3<f32>(plane*vec2<f32>(sign(p[5].x),1.)*0.52*max(0.,1.-iris/max(1e-5,r)),1.);
    let ray = mix(through,axial,enter);
    let eye = p[4].xyz*(1.-enter);
    let scale = vec2<f32>(1.,mix(p[3].y,1.,enter));
    let mouth = (eye.xy - ray.xy*eye.z/max(ray.z,0.05))*scale;
    let dir = vec3<f32>(ray.xy*scale,max(ray.z,0.05));
    let colour = tunnel(mouth,dir,p[4].w,array<vec4<f32>,4>(p[0],p[1],p[2],p[3]));
    return vec4<f32>(colour,alpha*smoothstep(0.,1.,p[7].w));
}
