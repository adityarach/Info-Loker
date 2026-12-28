import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{view,globals},
};
@if(VIEW_TRANSMISSION_TEXTURE)
import bevy_pbr::render::mesh_view_bindings::{view_transmission_texture,view_transmission_sampler};

@fragment
fn fragment(v:VertexOutput)->@location(0) vec4<f32> {
    @if(VIEW_TRANSMISSION_TEXTURE) {
        let uv=(v.position.xy-view.viewport.xy)/view.viewport.zw;
        let p=v.world_position.xyz;
        let t=globals.time;
        let d=distance(p,view.world_position);
        let weight=smoothstep(6.0,22.0,d)*(1.0-smoothstep(54.0,105.0,d));
        let wind=sin(uv.y*218.0+t*4.3+cos(uv.x*53.0-t))*cos(uv.x*124.0+t*1.3);
        let edge=smoothstep(0.0,0.2,min(v.uv.x,1.0-v.uv.x));
        let offset=weight*edge*wind*vec2<f32>(0.75,2.6)/view.viewport.zw;
        return textureSampleLevel(view_transmission_texture,view_transmission_sampler,uv+offset,0.0);
    }
    @else {
        discard;
    }
}
