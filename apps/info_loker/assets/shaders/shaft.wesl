import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> shaft_color: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let v = normalize(view.world_position.xyz - in.world_position.xyz);
    // Soft Fresnel edge fade so cone silhouette completely disappears (no hard triangles).
    let edge = pow(abs(dot(n, v)), 2.4);
    // Vertical height fade from bulb top (uv.y = 0) down to soft airy mist near road (uv.y = 1).
    let v_fade = smoothstep(0.0, 0.22, in.uv.y) * pow(clamp(1.0 - in.uv.y, 0.0, 1.0), 1.6);
    let alpha = shaft_color.a * edge * v_fade;
    return vec4<f32>(shaft_color.rgb * alpha, alpha);
}
