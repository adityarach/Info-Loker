import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> horizon: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> climate: vec4<f32>;

fn hash(p: vec2<f32>) -> f32 {
    let v = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    let q = v + dot(v, v.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let t = fract(p);
    let u = t * t * (3.0 - 2.0 * t);
    return mix(
        mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

fn fbm(p: vec2<f32>) -> f32 {
    var uv = p;
    var sum = 0.0;
    var weight = 0.52;
    for (var i = 0; i < 6; i++) {
        sum += weight * noise(uv);
        weight *= 0.50;
        uv = vec2<f32>(1.61 * uv.x + 1.24 * uv.y, -1.24 * uv.x + 1.61 * uv.y) + vec2<f32>(7.3, 4.1);
    }
    return sum;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ray = normalize(in.world_position.xyz - view.world_position.xyz);
    let h = max(ray.y, 0.0);
    let t = climate.x;
    let wet = clamp(climate.y, 0.0, 1.2);
    let daylight = clamp(climate.z, 0.0, 1.0);
    let sun = normalize(vec3<f32>(cos(climate.w), max(sin(climate.w), -0.35), 0.52));
    let sun_dot = max(dot(ray, sun), 0.0);
    let sun_elev = smoothstep(0.02, 0.52, sun.y);

    // Physical-inspired Rayleigh + Mie atmospheric gradient (deep cobalt zenith -> hazy tropical horizon).
    let night_zenith = vec3<f32>(0.008, 0.016, 0.048);
    let day_zenith = mix(vec3<f32>(0.075, 0.14, 0.34), vec3<f32>(0.032, 0.19, 0.62), sun_elev);
    let storm_zenith = vec3<f32>(0.055, 0.078, 0.115);
    let clear_zenith = mix(night_zenith, day_zenith, daylight);
    let zenith = mix(clear_zenith, storm_zenith, clamp(wet * 0.72, 0.0, 0.90) * daylight);

    let rayleigh = pow(1.0 - h, 2.2);
    var sky = mix(zenith, horizon.rgb, rayleigh * 0.92 + 0.08 * smoothstep(0.25, 0.0, h));

    // Warm Mie horizon scattering belt toward sun azimuth during morning/dusk.
    let mie_band = pow(sun_dot, 3.0) * exp(-h * 3.8) * (1.0 - clamp(wet * 0.75, 0.0, 0.90)) * daylight;
    let sun_tint = mix(vec3<f32>(1.0, 0.38, 0.14), vec3<f32>(1.0, 0.94, 0.80), sun_elev);
    sky += sun_tint * mie_band * 0.42;

    // Soft Mie halo + crisp physical sun disc (never a flat hard white sticker).
    let sun_halo = pow(sun_dot, 64.0) * 0.55 + pow(sun_dot, 12.0) * 0.16;
    let sun_disc = smoothstep(0.99945, 0.99982, sun_dot) * 4.5;
    sky += sun_tint * (sun_halo + sun_disc) * daylight * (1.0 - clamp(wet * 0.85, 0.0, 0.96));

    // Night moon glow + subtle crisp stars.
    let night = 1.0 - daylight;
    if (night > 0.02) {
        let moon_dir = normalize(vec3<f32>(-0.52, 0.42, -0.74));
        let md = max(dot(ray, moon_dir), 0.0);
        let moon_disc = smoothstep(0.99935, 0.99975, md);
        let moon_halo = pow(md, 48.0) * 0.24;
        let star_uv = ray.xz / (h + 0.32) * 280.0;
        let star_cell = hash(floor(star_uv));
        let star_dot = smoothstep(0.9945, 0.9995, star_cell)
            * (1.0 - smoothstep(0.0, 0.24, length(fract(star_uv) - 0.5)));
        sky += vec3<f32>(0.86, 0.93, 1.0) * (moon_disc * 1.65 + moon_halo + star_dot * 0.65)
            * night * (1.0 - clamp(wet * 0.85, 0.0, 0.95));
    }

    // Dual-layer tropical clouds (puffy cumulus with directional self-shadow + silver lining + wispy cirrus).
    let horizon_fade = smoothstep(0.015, 0.24, h);
    let p_low = ray.xz / (h + 0.14) * 1.15 + vec2<f32>(0.011, 0.003) * t;
    let p_high = ray.xz / (h + 0.28) * 1.95 + vec2<f32>(0.004, -0.002) * t;
    let d_low = fbm(p_low);
    let d_high = fbm(p_high + vec2<f32>(12.7, -5.4));
    let coverage = clamp(0.49 - wet * 0.22, 0.20, 0.54);
    let low_mask = smoothstep(coverage, coverage + 0.24, d_low) * horizon_fade;
    let high_mask = smoothstep(0.56 - wet * 0.10, 0.80, d_high) * horizon_fade * (1.0 - low_mask * 0.65);

    let d_sun = fbm(p_low + sun.xz * 0.16);
    let shade = clamp((d_sun - d_low) * 2.8 + 0.52, 0.14, 1.0);

    let day_lit = mix(vec3<f32>(1.05, 0.54, 0.30), vec3<f32>(1.06, 1.02, 0.96), sun_elev);
    let storm_lit = vec3<f32>(0.29, 0.35, 0.44);
    let night_lit = vec3<f32>(0.048, 0.065, 0.105);
    let base_lit = mix(night_lit, mix(day_lit, storm_lit, clamp(wet * 0.82, 0.0, 0.94)), daylight);
    let base_shadow = mix(
        vec3<f32>(0.018, 0.025, 0.045),
        mix(
            mix(vec3<f32>(0.34, 0.25, 0.32), vec3<f32>(0.48, 0.56, 0.68), sun_elev),
            vec3<f32>(0.10, 0.13, 0.18),
            clamp(wet * 0.88, 0.0, 0.96),
        ),
        daylight,
    );
    let silver = pow(sun_dot, 10.0) * (1.0 - clamp(wet * 0.72, 0.0, 0.88)) * daylight * (1.0 - low_mask * 0.35);
    let cloud_rgb = mix(base_shadow, base_lit, shade) + day_lit * silver * 0.52;
    let cirrus_rgb = mix(base_lit * 0.88, horizon.rgb * 0.90, 0.28);

    var rgb = mix(sky, cirrus_rgb, high_mask * 0.38);
    rgb = mix(rgb, cloud_rgb, low_mask * 0.94);

    // Subtle horizon mist integration so sky meets skyline/hills cleanly.
    rgb = mix(horizon.rgb, rgb, smoothstep(0.0, 0.10, h));
    return vec4<f32>(rgb, 1.0);
}
