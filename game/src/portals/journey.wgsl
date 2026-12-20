// Look down a tapered 3D shaft through either face. Keep the actual depth
// buffer at the sill so the ground and the back of the gatehouse stay out.
// In coordinates scaled by the two half-axes, the wall obeys
// |p + t*d.xy|^2 + k*t*d.z = radius_sq. Take the positive intersection,
// using the stable quadratic root even at the edge and on the axis.
const way_length = 5.6;
const way_end = 0.21;

fn way_hit(p: vec2<f32>, d: vec3<f32>, radius_sq: f32) -> vec3<f32> {
    let k = (radius_sq - way_end*way_end) / way_length;
    let a = dot(d.xy, d.xy);
    let b = dot(p, d.xy) + 0.5*k*d.z;
    let c = max(0.0, radius_sq - dot(p,p));
    let root = sqrt(b*b + a*c);
    let t = select((root-b)/max(a, 1e-8), c/max(root+b, 1e-8), b >= 0.0);
    return vec3<f32>(p,0.0) + d*min(t, way_length/max(d.z, 1e-5));
}

// Four luminous hoops hanging in front of the wall. Intersect their planes
// at increasing depths. A ray that hit the wall first cannot see the hoop.
fn way_hoops(p: vec2<f32>, d: vec3<f32>, hit_z: f32, radius_sq: f32,
             pixel: f32, turn: f32, time: f32) -> vec2<f32> {
    var glow = vec2<f32>(0.);
    let slope = d.xy/max(d.z, 1e-5);
    for (var i = 0; i < 4; i++) {
        let z = 0.42 + f32(i)*1.32;
        if z >= hit_z { break; }
        let q = p + slope*z;
        let radius = sqrt(mix(radius_sq, way_end*way_end, z/way_length));
        let offset = abs(length(q) - radius*0.84);
        let width = max(pixel, 0.007);
        let phase = turn + 1.7*z;
        let side = dot(q, vec2<f32>(cos(phase),sin(phase)))/radius;
        let pulse = 0.22+0.78*smoothstep(-0.65,0.8,side+0.35*sin(time+z));
        let edge = 1.0-smoothstep(0.0,2.0*width,offset);
        glow += pulse * vec2<f32>(exp2(-24.0*offset), edge*0.007/width);
    }
    return glow;
}

fn material(m: MaterialIn, base: MaterialOut) -> MaterialOut {
    let ink = m.params[0].rgb;
    let light = m.params[1].rgb;
    let spark = m.params[2].rgb;
    let kind = i32(m.params[0].w);
    let count = m.params[1].w;
    let twist = m.params[2].w;
    let t = m.time * m.params[3].x;
    let p = m.uv;
    let pixel = length(fwidth(p));
    let detail = 1.0-smoothstep(0.018,0.12,pixel);
    let fine = 1.0-smoothstep(0.004,0.025,pixel);
    // Yaw is the only rotation used for a standing doorway. Keep its local
    // horizontal direction on the back face and reverse just the depth.
    let right = vec3<f32>(m.normal.z,0.0,-m.normal.x);
    let ray = vec3<f32>(-dot(right,m.view_dir), -m.view_dir.y*m.params[3].y,
                        abs(dot(m.normal,m.view_dir)));
    let hit = way_hit(p,ray,m.params[3].z);
    let z = hit.z*0.65;
    let a = atan2(hit.y,hit.x+0.00001);
    let axis = 1.0-smoothstep(0.0,0.54,length(hit.xy));
    let lip = pow(dot(pow(abs(p),vec2<f32>(m.params[3].w)),vec2<f32>(1.0)),1.0/m.params[3].w);
    let edge = pow(1.0-smoothstep(0.0,0.15,abs(lip-0.965)),3.0);
    let phase = a + twist*(t+z*1.35);
    let wave = cos(phase*3.0+sin(z*3.0-t));
    let drift = z + 0.53*t;
    let fog = 0.38 + 0.24*wave + 0.15*sin(5.0*drift + a*2.0);
    var field = ink + light * (0.25 + fog);
    if detail > 0.0 {
        let q = count * phase;
        let petal = 0.5+0.5*cos(q);
        let cell = fract(drift*1.6);
        var band = sin(6.283185*cell + wave);
        var bright = 0.0;
        if kind == 8 || kind == 9 || kind == 3 {
            let b = (fract((a + twist*t)*count/6.283185+0.5)-0.5)*6.283185/count;
            let tooth = smoothstep(0.38,0.5,petal);
            let wall = select(log2(cos(b)),0.09*tooth,kind==9);
            let j = fract(1.7*(drift-wall));
            band = cos(6.283185*j);
            bright = 1.0-smoothstep(0.02,0.068,abs(j-0.18));
            bright += step(0.8,petal)*step(0.71,j)*0.84;
            if kind==3 {bright += pow(petal,18.0)*abs(sin(drift*8.0));}
        } else if kind==0 || kind==7 {
            let facet = abs(fract(phase*count/6.283185)-0.5);
            let ridge = fract(drift*1.3 + facet*select(1.25,0.52,kind==7));
            band = 2.0*ridge-1.0;
            bright = pow(ridge,15.0)+pow(petal,24.0)*0.48;
        } else if kind==6 {
            let crack = abs(sin(q+sin(9.0*z+t)*0.61+sin(43.0*z)*0.18));
            band = -0.75 + 1.5*pow(1.0-crack,3.0);
            bright = pow(1.0-crack,15.0)*smoothstep(-0.2,0.8,wave);
        } else if kind==5 {
            let scales = fract(drift*2.25+0.32*petal);
            band = 2.0*scales-1.0;
            bright = pow(scales,8.0);
        } else {
            let braid = cos(q+1.9*sin(z*4.0+t*0.52));
            band = 0.7*braid + 0.3*wave;
            bright = pow(abs(braid),select(18.0,6.0,kind==2))*petal;
        }
        let mist = smoothstep(0.3,way_length,hit.z);
        let carved = ink + light*(0.14+0.48*fog+0.29*band)+spark*bright*(0.94-0.44*mist);
        field = mix(field,carved,detail*(1.0-0.7*mist));
        if fine > 0.0 {
            let hoops = way_hoops(p,ray,hit.z,m.params[3].z,pixel,twist*t,t);
            field += fine*(light*hoops.x*0.62+spark*hoops.y*1.45);
            let grid = vec2<f32>(a*5.092958, drift*6.0);
            let seed = fract(sin(dot(floor(grid),vec2<f32>(37.14,73.51)))*3159.71);
            let f = fract(grid)-vec2<f32>(0.16+seed*0.68,0.5);
            let dust = length(f*vec2<f32>(1.0,select(0.42,0.85,kind==4)));
            field += spark*fine*step(0.66,seed)*3.0*(1.0-smoothstep(0.01,0.1,dust));
        }
    }
    let core = axis*axis;
    field = field*(1.0-0.82*core)+spark*core*select(3.0,0.0,kind==6);
    field += (spark*1.18+light*0.35)*edge;
    var o = base;
    o.color = vec4<f32>(0.0,0.0,0.0,1.0);
    o.emission = max(vec3<f32>(0.0),field);
    return o;
}
