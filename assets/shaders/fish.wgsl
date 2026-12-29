// Bends a fish picture so it swims, and can draw a thin rim round it.
#import bevy_sprite::{
    mesh2d_functions as mesh_functions,
    mesh2d_vertex_output::VertexOutput,
}

// x: how far the tail swings (body lengths), y: where it is in the stroke, z: rim strength
@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> swim: vec4<f32>;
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
    p.y -= swim.x * u * u * sin(swim.y + p.x * 4.5);
    let world = mesh_functions::mesh2d_position_local_to_world(
        mesh_functions::get_world_from_local(v.instance_index), vec4<f32>(p, 1.0));
    out.world_position = world;
    out.position = mesh_functions::mesh2d_position_world_to_clip(world);
    out.uv = v.uv;
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(picture, picture_sampler, in.uv);
    var near = 0.0;
    for (var i = 0; i < 8; i++) {
        let a = f32(i) * 0.7853982;
        let at = in.uv + vec2<f32>(cos(a), sin(a)) * 0.016;
        near = max(near, textureSampleLevel(picture, picture_sampler, at, 0.0).a);
    }
    let rim = near * swim.z * (1.0 - color.a);
    let alpha = color.a + rim;
    return vec4<f32>((color.rgb * color.a + vec3<f32>(rim)) / max(alpha, 0.001), alpha);
}
