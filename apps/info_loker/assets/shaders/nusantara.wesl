import bevy_pbr::render::{
    mesh_functions::get_local_from_world,
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{view, globals},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var detail_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var detail_smp: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var lake_tex: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var lake_smp: sampler;
// x = high quality, y = active water plane in metres.
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> settings: vec4<f32>;

fn noise2(p: vec2<f32>) -> f32 {
    let h = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.11369, 0.13787));
    let s = h + dot(h, h.yzx + 19.19);
    return fract((s.x+s.y)*s.z);
}

fn relief_uv(uv:vec2<f32>, cell:vec2<f32>, eye:vec3<f32>, fade:f32) -> vec2<f32> {
    let grid=vec2<f32>(4.0,7.0);
    let step_uv=eye.xy/max(abs(eye.z),0.35)*0.014*fade/(grid*10.0);
    var hit=uv;
    var depth=0.0;
    var gap=1.0-textureSampleLevel(detail_tex,detail_smp,hit,0.0).a;
    var prev=gap;
    for(var i=0;i<10;i+=1) {
        if gap<=0.0 {break;}
        prev=gap;
        hit-=step_uv;
        depth+=0.1;
        gap=1.0-textureSampleLevel(detail_tex,detail_smp,hit,0.0).a-depth;
    }
    let refined=hit+step_uv*clamp(-gap/max(prev-gap,0.0001),0.0,1.0);
    return clamp(refined,(cell+0.055)/grid,(cell+0.945)/grid);
}

// Superposed travelling wave trains and damped circular disturbances.
fn waves(p:vec2<f32>, t:f32) -> vec2<f32> {
    let wave=vec2<f32>(sin(dot(p,vec2<f32>(2.2,1.5))+t*1.48),
                       cos(dot(p,vec2<f32>(0.7,3.1))-t*1.88));
    let local=fract(p/5.0)-0.5;
    let age=fract(t*0.32+noise2(floor(p/5.0)));
    let r=length(local);
    let pulse=sin(r*85.0-age*34.0)*exp(-abs(r-age*0.4)*24.0)*(1.0-age);
    return wave*0.045+local/max(r,0.01)*pulse*0.14;
}

@fragment
fn fragment(input:VertexOutput,@builtin(front_facing) front:bool)->FragmentOutput {
    var v=input;
    let p=v.world_position.xyz;
    let eye=normalize(view.world_position-p);
    let dist=distance(view.world_position,p);
    let cell=floor(v.uv*vec2<f32>(4.0,7.0));
    let id=i32(cell.x+4.0*cell.y);
    let normal=normalize(v.world_normal);
    // Derivative tangent frame supports rotated, mirrored and sloping surfaces.
    let dx=dpdx(p);
    let dy=dpdy(p);
    let du=dpdx(v.uv);
    let dv=dpdy(v.uv);
    let hand=select(-1.0,1.0,du.x*dv.y>du.y*dv.x);
    let tu=(dx*dv.y-dy*du.y)*hand;
    let tv=(dy*du.x-dx*dv.x)*hand;
    let u=tu*inverseSqrt(max(dot(tu,tu),1e-18));
    let w=tv*inverseSqrt(max(dot(tv,tv),1e-18));
    let fade=1.0-smoothstep(20.0,68.0,dist);
    if settings.x>0.5 && fade>0.0 && (id==2 || id==7 || id==8 || id==16 || id==26 || id==27) {
        v.uv=relief_uv(v.uv,cell,vec3<f32>(dot(eye,u),dot(eye,w),dot(eye,normal)),fade);
    }
    var data=pbr_input_from_standard_material(v,front);
    let sample_n=textureSampleGrad(detail_tex,detail_smp,v.uv,du,dv).rgb*2.0-1.0;
    let detail=0.72*(1.0-smoothstep(38.0,135.0,dist));
    data.N=normalize(data.N+(u*sample_n.x+w*sample_n.y)*detail);
    data.material.clearcoat=0.0;
    let to_sun=normalize(vec3<f32>(0.82,0.79,0.36));
    if id==14 || id==20 {
        let flakes=pow(noise2(floor(v.uv*vec2<f32>(5600.0,9800.0))),14.0)*fade;
        data.material.clearcoat=0.27+flakes*0.65;
        data.material.clearcoat_perceptual_roughness=0.29-flakes*0.18;
        data.clearcoat_N=normalize(data.N+u*flakes*0.21);
    }
    var out:FragmentOutput;
    out.color=apply_pbr_lighting(data);
    if id==11 {
        let back=pow(max(dot(-eye,to_sun),0.0),3.0);
        let thin=0.12+0.66*back;
        out.color=vec4<f32>(out.color.rgb+data.material.base_color.rgb*vec3<f32>(0.78,1.0,0.42)*thin,1.0);
    }
    if id==13 {
        let local_p = (get_local_from_world(input.instance_index)*input.world_position).xz;
        let slope=waves(local_p,globals.time);
        let n=normalize(vec3<f32>(slope.x,1.0,slope.y));
        let fresnel=0.08+0.76*pow(1.0-clamp(dot(n,eye),0.0,1.0),4.0);
        let ray=reflect(-eye,n);
        var sky=mix(vec3<f32>(0.49,0.68,0.78),vec3<f32>(0.18,0.41,0.66),clamp(ray.y,0.0,1.0));
        if settings.x>0.5 && abs(settings.y-p.y)<1.5 {
            let screen=(input.position.xy-view.viewport.xy)/view.viewport.zw;
            let aspect=vec2<f32>((view.viewport.z/view.viewport.w)*0.5625,1.0);
            let coord=(screen-0.5)*aspect+0.5+slope*0.23;
            let border=min(coord,1.0-coord);
            let mirror=textureSampleLevel(lake_tex,lake_smp,clamp(coord,vec2<f32>(0.002),vec2<f32>(0.998)),0.0);
            sky=mix(sky,mirror.rgb,smoothstep(0.0,0.035,min(border.x,border.y)));
        }
        let sun=pow(max(dot(ray,to_sun),0.0),210.0);
        out.color=vec4<f32>(mix(out.color.rgb,sky,fresnel)+vec3<f32>(1.0,0.92,0.73)*sun*2.4,1.0);
    }
    out.color=main_pass_post_lighting_processing(data,out.color);
    return out;
}
