import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> horizon: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> climate: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 {
    let v = fract(vec3<f32>(p.xyx) * vec3<f32>(.1031,.1030,.0973));
    let q = v + dot(v, v.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let t = fract(p);
    let u = t*t*(3.0-2.0*t);
    return mix(mix(hash(i),hash(i+vec2<f32>(1.,0.)),u.x),
               mix(hash(i+vec2<f32>(0.,1.)),hash(i+vec2<f32>(1.)),u.x),u.y);
}

fn cloud(p: vec2<f32>) -> f32 {
    var uv = p;
    var sum = 0.0;
    var weight = 0.54;
    for (var i = 0; i<5; i++) {
        sum += weight * noise(uv);
        weight *= 0.49;
        uv = vec2<f32>(1.62*uv.x + 1.27*uv.y,1.62*uv.y - 1.27*uv.x) + 8.2;
    }
    return sum;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ray = normalize(in.world_position.xyz-view.world_position.xyz);
    let h = max(ray.y,0.0);
    let wet = climate.y;
    let daylight = climate.z;
    let sun = normalize(vec3<f32>(cos(climate.w),sin(climate.w),0.46));
    let glow = max(dot(ray,sun),0.);
    let blue = mix(vec3<f32>(.005,.012,.044),vec3<f32>(.045,.26,.69),daylight);
    let zenith = mix(blue,horizon.rgb*.62,wet);
    var rgb = mix(horizon.rgb,zenith,smoothstep(0.,.79,h));
    let amber = mix(vec3<f32>(1.,.42,.15),vec3<f32>(1.,.95,.82),smoothstep(.02,.48,sun.y));
    rgb += amber * daylight * (1.-wet)*(.45*pow(glow,12.) + 4.*smoothstep(.9994,.99986,glow));
    let moon = normalize(vec3<f32>(-.55,.37,-.79));
    rgb += vec3<f32>(.88,.94,1.)*(1.-daylight)*smoothstep(.9994,.9998,dot(ray,moon));
    let stars = ray.xz/(h+.35)*260.;
    rgb += (1.-daylight)*smoothstep(.995,1.,hash(floor(stars))) *
           (1.-smoothstep(.0,.26,length(fract(stars)-.5)))*.58;
    let p = ray.xz/(h+.055)*1.28 + vec2<f32>(.009,.002)*climate.x;
    let density = cloud(p) + .32*wet;
    let cover = smoothstep(.478,.67,density)*smoothstep(.025,.23,h);
    let light = mix(vec3<f32>(.046,.059,.096),amber*1.36,daylight)*(1.-wet*.68);
    let edge = smoothstep(.51,.82,density);
    let vapor = mix(light,light*.53+horizon.rgb*.26,edge);
    return vec4<f32>(mix(rgb,vapor,cover),1.);
}
