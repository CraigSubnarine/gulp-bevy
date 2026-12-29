// Bends a fish picture so it swims, tints golden fish, and draws a rim round fish that need picking out.
#import bevy_sprite::{
    mesh2d_functions as mesh_functions,
    mesh2d_vertex_output::VertexOutput,
}

struct Look {
    // x: how far the tail swings (body lengths), y: where it is in the stroke, z: rim width (picture widths), w: tint
    swim: vec4<f32>,
    rim: vec4<f32>,
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> look: Look;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var picture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var picture_sampler: sampler;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

@vertex
fn vertex(v: Vertex) -> VertexOutput {
    var out: VertexOutput;
    var p = v.position;
    // The head (right of 0.2) holds still; the wave grows towards the tail.
    let u = clamp((0.2 - p.x) / 0.75, 0.0, 1.25);
    if (look.swim.w > 2.5) {
        // A serpent: a wave running head to tail, biggest mid-body.
        let t = clamp(0.5 - p.x, 0.0, 1.0);
        p.y += look.swim.x * sin(look.swim.y - t * 8.6) * (0.13 + sin(3.14159 * t * 0.94));
    } else {
        p.y -= look.swim.x * u * u * sin(look.swim.y + p.x * 4.5);
    }
    let world = mesh_functions::mesh2d_position_local_to_world(
        mesh_functions::get_world_from_local(v.instance_index), vec4<f32>(p, 1.0));
    out.world_position = world;
    out.position = mesh_functions::mesh2d_position_world_to_clip(world);
    out.uv = v.uv;
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var color = textureSample(picture, picture_sampler, in.uv);
    if (look.swim.w > 2.5) {
        // Flashes red when bitten.
        return vec4<f32>(mix(color.rgb, look.rim.rgb, look.rim.a * 0.75), color.a);
    }
    if (look.swim.w > 1.5) {
        // A dizzy fish: sickly green and purple bands.
        let band = step(0.5, fract(in.uv.x * 7.0 + in.uv.y * 2.0));
        let paint = mix(vec3<f32>(0.25, 0.85, 0.05), vec3<f32>(0.35, 0.03, 0.6), band);
        color = vec4<f32>(mix(color.rgb, paint, 0.7), color.a);
    } else if (look.swim.w > 0.5) {
        let light = dot(color.rgb, vec3<f32>(0.3, 0.6, 0.1));
        color = vec4<f32>(mix(color.rgb, vec3<f32>(1.0, 0.62, 0.05) * (light * 1.8 + 0.12), 0.8), color.a);
    }
    if (look.swim.z <= 0.0) {
        return color;
    }
    var near = 0.0;
    for (var i = 0; i < 8; i++) {
        let a = f32(i) * 0.7853982;
        let at = in.uv + vec2<f32>(cos(a), sin(a)) * look.swim.z;
        near = max(near, textureSampleLevel(picture, picture_sampler, at, 0.0).a);
    }
    let rim = near * look.rim.a * (1.0 - color.a);
    let alpha = color.a + rim;
    return vec4<f32>((color.rgb * color.a + look.rim.rgb * rim) / max(alpha, 0.001), alpha);
}
