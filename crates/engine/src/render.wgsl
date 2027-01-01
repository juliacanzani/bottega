// Lights the painted surface, one pixel per cell.

struct Scene {
    light: vec3f,
    cell: f32,
    size: vec2u,
    mirror: f32,
    roughness: f32,
}

@group(0) @binding(0) var<uniform> scene: Scene;
// Linear reflectance in rgb, height in meters in a.
@group(0) @binding(1) var<storage, read> surface: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> picture: array<u32>;

// Share of the light that comes from everywhere. By eye.
const AMBIENT = 0.35;
const PI = 3.14159265;

fn height(x: i32, y: i32) -> f32 {
    let last = vec2i(scene.size) - 1;
    let at = clamp(vec2i(x, y), vec2i(0), last);
    return surface[u32(at.y) * scene.size.x + u32(at.x)].a;
}

// Light mirrored by the surface, seen from straight above (GGX).
fn mirrored(normal: vec3f) -> f32 {
    let view = vec3f(0.0, 0.0, 1.0);
    let half_way = normalize(scene.light + view);
    let n_l = max(dot(normal, scene.light), 0.0);
    let n_v = max(normal.z, 0.001);
    let n_h = max(dot(normal, half_way), 0.0);
    let a2 = pow(scene.roughness, 4.0);
    let d = n_h * n_h * (a2 - 1.0) + 1.0;
    let facets = a2 / (PI * d * d);
    let fresnel = scene.mirror + (1.0 - scene.mirror) * pow(1.0 - dot(view, half_way), 5.0);
    let shadowing = 0.5 / (n_l * sqrt(n_v * n_v * (1.0 - a2) + a2) + n_v * sqrt(n_l * n_l * (1.0 - a2) + a2));
    return facets * fresnel * shadowing * n_l * PI;
}

fn to_srgb(v: vec3f) -> vec3f {
    let c = clamp(v, vec3f(0.0), vec3f(1.0));
    return select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, 12.92 * c, c <= vec3f(0.0031308));
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if any(id.xy >= scene.size) {
        return;
    }
    let p = vec2i(id.xy);
    let slope = vec2f(
        height(p.x + 1, p.y) - height(p.x - 1, p.y),
        height(p.x, p.y + 1) - height(p.x, p.y - 1),
    ) / (2.0 * scene.cell);
    let normal = normalize(vec3f(-slope, 1.0));
    // A flat surface gets exactly 1, so paint keeps its own color.
    let lambert = max(dot(normal, scene.light), 0.0) / scene.light.z;
    let index = id.y * scene.size.x + id.x;
    let light = AMBIENT + (1.0 - AMBIENT) * lambert;
    let color = surface[index].rgb * light + (1.0 - AMBIENT) * mirrored(normal) / scene.light.z;
    picture[index] = pack4x8unorm(vec4f(to_srgb(color), 1.0));
}
