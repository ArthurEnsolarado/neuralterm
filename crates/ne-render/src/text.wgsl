struct Screen {
    size: vec2<f32>,
    atlas: vec2<f32>,
};

@group(0) @binding(0) var<uniform> screen: Screen;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;

struct Quad {
    @location(0) pos: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) uv_pos: vec2<f32>,
    @location(3) uv_size: vec2<f32>,
    @location(4) color: vec4<f32>,
};

struct Vertex {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs(@builtin(vertex_index) index: u32, quad: Quad) -> Vertex {
    // Four corners of a triangle strip.
    let corner = vec2<f32>(f32(index & 1u), f32(index >> 1u));
    let pixel = quad.pos + corner * quad.size;

    var out: Vertex;
    out.position = vec4<f32>(
        pixel.x / screen.size.x * 2.0 - 1.0,
        1.0 - pixel.y / screen.size.y * 2.0,
        0.0,
        1.0,
    );
    out.uv = (quad.uv_pos + corner * quad.uv_size) / screen.atlas;
    out.color = quad.color;
    return out;
}

@fragment
fn fs(vertex: Vertex) -> @location(0) vec4<f32> {
    let coverage = textureSample(atlas, atlas_sampler, vertex.uv).r;
    return vec4<f32>(vertex.color.rgb, vertex.color.a * coverage);
}
