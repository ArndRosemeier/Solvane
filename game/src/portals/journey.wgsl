// A logarithmic polar map pulls the eye into the mouth. Screen derivatives
// choose the detail level, so a distant hall pays for only the broad swirl.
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
    let r = max(0.014,length(p));
    let z = -log2(r);
    let a = atan2(p.y,p.x+0.00001);
    let phase = a + twist*(t+z*2.0);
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
        let edge = pow(1.0-smoothstep(0.0,0.3,abs(r-0.93)),3.0);
        let carved = ink + light*(0.14+0.58*fog+0.33*band)+spark*(bright*1.18+edge*1.4);
        field = mix(field,carved,detail*smoothstep(pixel,9.0*pixel+0.01,r));
        if fine>0.0 {
            let grid = vec2<f32>(a*5.092958, drift*6.0);
            let seed = fract(sin(dot(floor(grid),vec2<f32>(37.14,73.51)))*3159.71);
            let f = fract(grid)-vec2<f32>(0.16+seed*0.68,0.5);
            let dust = length(f*vec2<f32>(1.0,select(0.42,0.85,kind==4)));
            field += spark*fine*step(0.66,seed)*3.0*(1.0-smoothstep(0.01,0.1,dust));
        }
    }
    let core = 1.0-smoothstep(0.01,0.2,r);
    var o = base;
    o.color = vec4<f32>(0.0,0.0,0.0,1.0);
    o.emission = max(vec3<f32>(0.0),field)*(1.0-0.7*core)+spark*core*core*select(2.7,0.0,kind==6);
    return o;
}
