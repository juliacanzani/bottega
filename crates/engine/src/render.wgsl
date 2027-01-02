// Lights the painted surface, one pixel per cell.

struct Scene {
    light: vec3f,
    cell: f32,
    size: vec2u,
    mirror: f32,
    roughness: f32,
    ambient: f32,
    flat_flakes: f32,
    loose: f32,
    // Meters from the middle of the picture to the lamp, or 0 if it is too far to matter.
    lamp: f32,
    exposure: f32,
}

@group(0) @binding(0) var<uniform> scene: Scene;
// Linear reflectance in rgb, height in meters in a.
@group(0) @binding(1) var<storage, read> surface: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> picture: array<u32>;
// Share of each cell that mirrors as graphite, share of light that this lead mirrors, and
// share of the cell that mirrors as the medium does. A single entry stands for all cells.
@group(0) @binding(3) var<storage, read> finish: array<vec4f>;

const PI = 3.14159265;

fn height(x: i32, y: i32) -> f32 {
    let last = vec2i(scene.size) - 1;
    let at = clamp(vec2i(x, y), vec2i(0), last);
    return surface[u32(at.y) * scene.size.x + u32(at.x)].a;
}

// Light mirrored by the surface, seen from straight above (GGX).
fn mirrored(normal: vec3f, light: vec3f) -> f32 {
    let view = vec3f(0.0, 0.0, 1.0);
    let half_way = normalize(light + view);
    let n_l = max(dot(normal, light), 0.0);
    let n_v = max(normal.z, 0.001);
    let n_h = max(dot(normal, half_way), 0.0);
    let a2 = pow(scene.roughness, 4.0);
    let d = n_h * n_h * (a2 - 1.0) + 1.0;
    let facets = a2 / (PI * d * d);
    let fresnel = scene.mirror + (1.0 - scene.mirror) * pow(1.0 - dot(view, half_way), 5.0);
    let shadowing = 0.5 / (n_l * sqrt(n_v * n_v * (1.0 - a2) + a2) + n_v * sqrt(n_l * n_l * (1.0 - a2) + a2));
    return facets * fresnel * shadowing * n_l * PI;
}

// Light mirrored by flakes of graphite, as `mirrored` (Beckmann). The flakes lie flat, so
// it falls off much faster away from the mirror angle than a glossy film does: strokes
// that shine are still black from elsewhere.
fn sheen(normal: vec3f, light: vec3f, closed: f32, lead: f32) -> f32 {
    let view = vec3f(0.0, 0.0, 1.0);
    let half_way = normalize(light + view);
    let n_l = max(dot(normal, light), 0.001);
    let n_v = max(normal.z, 0.001);
    let n_h = max(dot(normal, half_way), 0.001);
    let v_h = dot(view, half_way);
    let tilt = mix(scene.loose, scene.flat_flakes, closed);
    let m2 = tilt * tilt;
    let n_h2 = n_h * n_h;
    let facets = exp((n_h2 - 1.0) / (n_h2 * m2)) / (PI * m2 * n_h2 * n_h2);
    let fresnel = lead + (1.0 - lead) * pow(1.0 - v_h, 5.0);
    let shadowing = min(1.0, 2.0 * n_h * min(n_v, n_l) / v_h);
    return facets * fresnel * shadowing / (4.0 * n_v) * PI;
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
    var light = scene.light;
    if scene.lamp > 0.0 {
        // A near lamp is seen from each place at an angle of its own.
        let place = (vec2f(id.xy) + 0.5 - 0.5 * vec2f(scene.size)) * scene.cell;
        light = normalize(scene.light * scene.lamp - vec3f(place, 0.0));
    }
    // A flat surface gets exactly 1, so paint keeps its own color.
    let lambert = max(dot(normal, light), 0.0) / light.z;
    let index = id.y * scene.size.x + id.x;
    let shade = scene.ambient + (1.0 - scene.ambient) * lambert;
    let mirrors = finish[min(index, arrayLength(&finish) - 1)];
    var mirror = mirrors.z * mirrored(normal, light);
    if mirrors.x > 0.0 {
        // Flakes mirror as one only where they close up.
        mirror += mirrors.x * mirrors.x * sheen(normal, light, mirrors.x, mirrors.y);
    }
    let color = surface[index].rgb * shade + (1.0 - scene.ambient) * mirror / light.z;
    picture[index] = pack4x8unorm(vec4f(to_srgb(color * scene.exposure), 1.0));
}
