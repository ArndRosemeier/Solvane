// One passage, sampled through the sill or on the independent loading thread.
// A ray hits the cylindrical lining at |p+t*d.xy|^2 = radius_sq. The depth
// of that hit determines perspective, even when looking across the opening.
fn tunnel_wall(p: vec2<f32>, d: vec3<f32>, radius_sq: f32) -> vec3<f32> {
    let b = dot(p,d.xy);
    let c = max(0.,radius_sq-dot(p,p));
    let a = dot(d.xy,d.xy);
    let root = sqrt(b*b+a*c);
    let t = select((root-b)/max(a,1e-8),c/max(root+b,1e-8),b>=0.);
    return vec3<f32>(p,0.) + d*min(t,32./max(d.z,1e-5));
}

// The former flight's cross-sections, in the order of journey::Form.
fn tunnel_contour(kind: i32, q: f32, a: f32, z: f32) -> f32 {
    let tooth = cos(q);
    let facet = abs(fract(q/6.283185+0.5)-0.5);
    switch kind {
        case 0: { return 1.+0.34*facet; }
        case 1: { return 1.+0.095*cos(q+sin(z*0.53))+0.055*sin(2.*q-z); }
        case 2: { return 1.+0.115*cos(q+sin(0.5*q+z)); }
        case 3: { return 1.+0.05*pow(max(0.,tooth),4.); }
        case 4: { return 1.+0.095*tooth+0.06*sin(q*2.+z); }
        case 5: { return 1.+0.18*abs(tooth); }
        case 6: { return 1.+0.14*tooth+0.046*sin(a*27.+z*1.4); }
        case 7: { return 1.+0.22*facet+0.04*sin(q*4.); }
        case 8: { return 1./cos(facet*0.785398); }
        default: { return 1.+0.08*clamp(tooth*5.,-1.,1.); }
    }
}

fn tunnel(p: vec2<f32>, dir: vec3<f32>, clock: f32, style: array<vec4<f32>,4>) -> vec3<f32> {
    let ink = style[0].rgb;
    let light = style[1].rgb;
    let spark = style[2].rgb;
    let kind = i32(style[0].w);
    let rays = style[1].w;
    let twist = style[2].w;
    let t = clock*style[3].x;
    let power = style[3].w;
    let lip = pow(dot(pow(abs(p),vec2<f32>(power)),vec2<f32>(1.)),1./power);
    let bend = vec2<f32>(sin(t*0.77),sin(t*0.97))*0.064;
    let ray = vec3<f32>(dir.xy-bend*dir.z,dir.z);
    let hit = tunnel_wall(p,ray,style[3].z);
    let a = atan2(hit.y,hit.x+1e-6);
    let z = hit.z;
    let phase = a + twist*(t+z*0.35);
    let q = rays*phase;
    let ribs = z*tunnel_contour(kind,q,a,z)+2.35*t;
    let pixel = length(fwidth(p));
    let spread = fwidth(ribs);
    let detail = 1.-smoothstep(0.022,0.12,pixel);
    let depth = smoothstep(0.,30.,z);
    let mist = 1.-exp2(-0.09*z);
    let centre = smoothstep(9.,32.,z);
    let back = select(spark,ink,kind==6);
    var field = mix(ink,light,0.055+0.08*mist + 0.63*depth);
    field = mix(field,back,centre*centre);
    if detail > 0. && z < 32. {
        // Bright travelling ribs, a broad halo on either side of the
        // crease. Fade out subpixel repetitions in the distance.
        let delta = abs(fract(ribs+0.5)-0.5);
        let width = max(0.038,0.6*spread);
        let line = (1.-smoothstep(0.,width,delta))*0.038/width;
        let pulse = 0.5+0.5*sin(a*3.+z*0.81-t);
        let haze = exp2(-12.*delta);
        let strength = detail*(1.-depth);
        let glow = (0.25+0.75*pulse)*strength*(1.-smoothstep(0.3,1.,spread));
        field += (mix(light,spark,pulse)*line*1.25+light*0.36*haze)*glow;

        // A broad twisted ribbon and its fine, independently moving edge.
        let wave = select(0.11,0.28,kind==1 || kind==2 || kind==4);
        let sway = z*0.67+t*1.6-2.*phase;
        let braid = vec2<f32>(phase)+wave*sin(vec2<f32>(sway,sway+1.));
        let offset = abs(fract(braid*(rays/6.283185)+0.5)-0.5)*(6.283185/rays);
        field += strength*(0.6+0.35*sin(sway))*(light*0.53*exp2(-27.*offset.x)
                                              +spark*0.68*exp2(-176.*offset.y));
        // Motes travel towards the lip, in the same coordinates as the ribs.
        let grid = vec2<f32>(a*5.092958,z*0.45+t*1.43);
        let seed = fract(sin(dot(floor(grid),vec2<f32>(37.14,73.51)))*3159.71);
        let f = fract(grid)-vec2<f32>(0.16+seed*0.68,0.5);
        let dust = length(f*vec2<f32>(1.,0.46));
        field += spark*strength*step(0.61,seed)*2.*(1.-smoothstep(0.01,0.05,dust));
    }
    let rim = exp2(-34.*abs(lip-0.987));
    return mix(field,ink, smoothstep(0.99,1.04,lip)) + (spark*1.4+light)*rim;
}
