fn drift(key: f32, time: f32) -> vec3<f32> {
    let phase = key * 2.71 + time * 0.62;
    return vec3<f32>(cos(phase)*0.3, sin(phase)*1.15, sin(phase*0.5)*0.48);
}

fn vertex_offset(p: vec3<f32>, n: vec3<f32>, uv: vec2<f32>, color: vec4<f32>, time: f32) -> vec3<f32> {
    if uv.x > 8.0 {
        return drift(uv.x, time);
    }
    let sky = uv.x > 2.0;
    let a = uv.y * 1.12 - 3.4*time;
    let r = sin(a+uv.x*9.0) + 0.42*sin(a*2.3-uv.x*15.0);
    if sky {
        return vec3<f32>(sin(uv.y*0.21+time)*1.3,0.0,cos(uv.y*0.46-time*0.8)*1.25+r*0.52);
    }
    return vec3<f32>(r*0.071, r*0.089, 0.083*sin(a));
}

fn fang_hash(q: vec2<f32>)->f32{
    return fract(sin(dot(q,vec2<f32>(57.63,81.29)))*19721.23);
}

fn fang_noise(q: vec2<f32>)->f32{
    let cell=floor(q);
    let s=smoothstep(vec2<f32>(0.0),vec2<f32>(1.0),fract(q));
    return mix(mix(fang_hash(cell),fang_hash(cell+vec2<f32>(1.0,0.0)),s.x),
        mix(fang_hash(cell+vec2<f32>(0.0,1.0)),fang_hash(cell+vec2<f32>(1.0)),s.x),s.y);
}

fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    var o = base;
    let u = m.uv.x;
    if u>8.0 {
        let rim=pow(1.0-clamp(abs(dot(m.normal,m.view_dir)),0.0,1.0),4.0);
        // Remove the rigid drift so mineral seams stay on the broken masonry.
        let p = m.object_pos - drift(u, m.time);
        let plane = p.xy + p.z * vec2<f32>(0.62, -0.37);
        let mottling = fang_noise(plane * 2.6);
        let grit = fang_noise(plane * 13.0);
        let fault = abs(fang_noise(plane * vec2<f32>(1.2, 3.1) + 0.19 * grit) - 0.5);
        let seam = smoothstep(0.0, 0.065, fault);
        let clay = mix(base.color.rgb, vec3<f32>(0.21, 0.09, 0.045), 0.72 * mottling);
        o.color = vec4<f32>(clay * (0.32 + 0.84 * grit + 0.41 * mottling) * (0.38 + 0.62 * seam), 1.0);
        o.roughness = 0.88;
        o.emission=vec3<f32>(0.05,0.58,0.27)*rim;
        return o;
    }
    let sky=u>2.0;
    let v=m.uv.y;
    let x=select(u,u-4.0,sky);
    let t=v-m.time*select(4.5,8.0,sky);
    let swell=fang_noise(vec2<f32>(x*6.0,t*0.52));
    let strands=fang_noise(vec2<f32>(x*38.0+swell*2.8,t*0.37));
    let foam=fang_noise(vec2<f32>(x*21.0,t*2.63));
    let crest=smoothstep(0.61,0.89,strands*0.53+swell*0.32+foam*0.31);
    let edge=abs(x)+(swell-0.5)*0.53+0.14*(strands-0.5);
    let veil=1.0-smoothstep(0.63,1.0,edge);
    let tint=vec3<f32>(0.03,0.54,0.33);
    if sky {
        let cut=abs(x+(foam-0.5)*0.083+(swell-0.5)*0.16);
        let flash=1.0-smoothstep(0.01,0.11,cut);
        let end=1.0-smoothstep(35.0,64.0,v);
        o.color=vec4<f32>(tint,veil*end*(0.1+flash*0.65+0.23*crest));
        o.emission=vec3<f32>(0.045,1.0,0.37)*(0.65+2.7*crest+flash*6.0)+vec3<f32>(flash);
    }else{
        o.color=vec4<f32>(mix(tint,vec3<f32>(1.0),crest),veil*(0.25+swell*0.3+crest*0.45));
        o.emission=tint*(0.14+swell*0.38)+vec3<f32>(crest*1.35);
    }
    return o;
}
