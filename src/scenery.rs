use crate::{
    game::{COAST_LENGTH, LANE, Tunnel, is_coast, last_coast_start},
    models::{MeshBuilder, place},
    scene::{block, panel},
};
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, Equation};
use macroquad::prelude::*;

pub struct Textures {
    sky: Texture2D,
    asphalt: Texture2D,
    windows: Texture2D,
    pub shadow: Texture2D,
    pub lighting: Material,
    pub glow: Texture2D,
    palms: [[Mesh; 4]; 3],
    beach: BeachProps,
    pub models: crate::models::Models,
    pub cached: crate::scene::Cached,
}

fn hash(x: u32, y: u32) -> f32 {
    let n = x
        .wrapping_mul(374761393)
        .wrapping_add(y.wrapping_mul(668265263));
    let n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    n as f32 / u32::MAX as f32
}

fn noise(x: f32, y: f32) -> f32 {
    let (i, j) = (x as u32, y as u32);
    let line = |k| hash(i, k) * (1. - x.fract()) + hash(i + 1, k) * x.fract();
    line(j) * (1. - y.fract()) + line(j + 1) * y.fract()
}

fn texture(w: u16, h: u16, pixel: impl Fn(f32, f32) -> Color) -> Texture2D {
    let mut image = Image::gen_image_color(w, h, WHITE);
    for y in 0..h as u32 {
        for x in 0..w as u32 {
            image.set_pixel(x, y, pixel(x as f32 / w as f32, y as f32 / h as f32));
        }
    }
    Texture2D::from_image(&image)
}

struct BeachProps {
    parasols: [Mesh; 2],
    lifeguard_hut: Mesh,
    sailboat: Mesh,
}

impl BeachProps {
    fn new() -> Self {
        let parasols = [0xf57b57, 0x309f9d].map(|accent| {
            let mut b = MeshBuilder::new();
            for (x, z) in [(-1.8, -1.2), (1.3, 1.9)] {
                b.block(x, 1.25, z, 0.09, 2.5, 0.09, 0xc19b65);
                let rim = |i: usize| {
                    let a = i as f32 * std::f32::consts::TAU / 10.;
                    vec3(x + 1.6 * a.cos(), 2.02, z + 1.6 * a.sin())
                };
                for i in 0..10 {
                    let color = if i % 2 == 0 { accent } else { 0xffefc5 };
                    let (a, c) = (rim(i), rim(i + 1));
                    b.solid([vec3(x, 2.62, z), a, c], &[0, 1, 2], color);
                    b.solid([a, (a + c) * 0.5 - Vec3::Y * 0.19, c], &[0, 1, 2], color);
                }
                b.block(x + 0.8, 0.025, z, 0.76, 0.04, 1.75, accent);
                b.block(x + 0.8, 0.052, z + 0.62, 0.76, 0.014, 0.12, 0xffefc5);
            }
            b.build()
        });
        let mut hut = MeshBuilder::new();
        for x in [-1.5, 1.5] {
            for z in [-1.2, 1.2] {
                hut.block(x, 1.15, z, 0.23, 2.3, 0.23, 0x976447);
            }
        }
        hut.block(0., 2.25, 0., 4.0, 0.22, 3.8, 0xffda96);
        hut.block(0., 3.15, -0.35, 3.4, 1.7, 2.65, 0x51b8b3);
        hut.block(0., 3.6, 1.0, 2.75, 0.58, 0.05, 0x2e4759);
        hut.block(1.72, 3.6, -0.35, 0.05, 0.58, 1.95, 0x2e4759);
        hut.block(0., 4.12, -0.15, 4.05, 0.22, 3.55, 0xff795b);
        for i in 0..5 {
            let height = 0.45 * (5 - i) as f32;
            hut.block(
                0.,
                height / 2.,
                2.1 + i as f32 * 0.38,
                1.25,
                height,
                0.40,
                0xc69967,
            );
        }
        let mut boat = MeshBuilder::new();
        let bow = vec3(0., 0.65, -2.6);
        for side in [-1., 1.] {
            let stern = vec3(side * 0.78, 0.65, 1.8);
            boat.panel(
                [
                    bow,
                    stern,
                    vec3(side * 0.50, 0.03, 1.55),
                    vec3(0., 0.03, -1.75),
                ],
                0xf9edcc,
            );
            boat.solid([bow, stern, vec3(0., 0.65, 1.8)], &[0, 1, 2], 0xb28360);
        }
        boat.block(0., 3.3, 0., 0.09, 5.4, 0.09, 0x815d49);
        boat.solid(
            [
                vec3(0., 5.92, 0.),
                vec3(0.22, 1.15, 0.12),
                vec3(0., 1.25, 1.95),
            ],
            &[0, 1, 2],
            0xffeac2,
        );
        boat.solid(
            [
                vec3(0., 5.2, -0.12),
                vec3(0., 0.92, -2.36),
                vec3(0.15, 1.22, -0.35),
            ],
            &[0, 1, 2],
            0xff8153,
        );
        Self {
            parasols,
            lifeguard_hut: hut.build(),
            sailboat: boat.build(),
        }
    }
}

fn coast(distance: f32, props: &BeachProps) {
    let start = last_coast_start(distance + 150.);
    let near = (distance - start).min(35.);
    let far = (distance - start - COAST_LENGTH).max(-150.);
    if near <= far {
        return;
    }
    let length = near - far;
    let z = (near + far) * 0.5;
    // Raised causeway with a sandy shelf on the left and open water to the right.
    block(0., -0.88, z, 11.6, 1.7, length, 0x827975);
    draw_plane(
        vec3(0., -1.65, z),
        vec2(230., length * 0.5),
        None,
        Color::from_hex(0x337e8b),
    );
    draw_plane(
        vec3(-18., -1.45, z),
        vec2(14., length * 0.5),
        None,
        Color::from_hex(0xd8bb91),
    );
    let tile = (distance / 12.).floor() as i32;
    for i in tile - 2..=tile + 12 {
        let marker = i as f32 * 12.;
        if !is_coast(marker) {
            continue;
        }
        let z = distance - marker;
        let seed = i as u32;
        match i.rem_euclid(9) {
            1 | 5 => place(
                &props.parasols[(seed % 2) as usize],
                vec3(-11. - hash(seed, 2) * 9., -1.44, z),
                Quat::from_rotation_y(hash(seed, 3) * 2.),
            ),
            7 => place(
                &props.lifeguard_hut,
                vec3(-14., -1.45, z),
                Quat::from_rotation_y(0.4),
            ),
            _ => {}
        }
        if i.rem_euclid(7) == 2 {
            let phase = get_time() as f32 * 0.9 + hash(seed, 9) * 6.;
            place(
                &props.sailboat,
                vec3(16. + hash(seed, 4) * 21., -1.69 + 0.09 * phase.sin(), z),
                Quat::from_rotation_y(0.65 + hash(seed, 5))
                    * Quat::from_rotation_z(0.045 * phase.sin()),
            );
        }
        let x = 9. + hash(i as u32, 31) * 25.;
        draw_plane(
            vec3(x, -1.63, z),
            vec2(2.5, 0.11),
            None,
            Color::from_hex(0x93c4bf),
        );
        draw_plane(
            vec3(x + 6., -1.63, z - 1.),
            vec2(1.4, 0.09),
            None,
            Color::from_hex(0x74b0b1),
        );
        if i.rem_euclid(12) == 0 {
            // A red-banded lighthouse on the outer beach.
            for band in 0..5 {
                let width = 2.4 - band as f32 * 0.21;
                block(
                    -22.,
                    band as f32 * 1.3 - 0.78,
                    z,
                    width,
                    1.3,
                    width,
                    if band % 2 == 0 { 0xf0ddc0 } else { 0xaf483f },
                );
            }
            block(-22., 5.8, z, 2.1, 0.3, 2.1, 0x384351);
            block(-22., 6.5, z, 1.25, 1.15, 1.25, 0xffdd87);
            block(-22., 7.2, z, 2., 0.27, 2., 0x9a483f);
        }
    }
}

fn neon_tunnel(distance: f32, tunnel: &Tunnel) {
    let near = (distance - tunnel.start).min(38.);
    let far = (distance - tunnel.end).max(-150.);
    if near <= far {
        return;
    }
    // Extrude an open-ended bore so the mouth approaches on the road and
    // daylight is visible at the far portal before the car leaves it.
    let profile = [
        (-7.6, -0.15),
        (-7.6, 5.2),
        (-5.4, 10.),
        (5.4, 10.),
        (7.6, 5.2),
        (7.6, -0.15),
    ];
    for (edge, color) in profile
        .windows(2)
        .zip([0x343247, 0x252639, 0x202232, 0x29283d, 0x353347])
    {
        let [(x, y), (u, v)] = [edge[0], edge[1]];
        panel(
            [
                vec3(x, y, near),
                vec3(u, v, near),
                vec3(u, v, far),
                vec3(x, y, far),
            ],
            color,
        );
    }
    let mid = (near + far) * 0.5;
    for side in [-1., 1.] {
        let neon = if side < 0. { 0x5cebea } else { 0xff74cb };
        block(side * 7.54, 1.35, mid, 0.10, 0.12, near - far, neon);
    }
    let mut z = distance - tunnel.start;
    z -= ((z - near) / 14.).ceil() * 14.;
    while z >= far {
        for side in [-1., 1.] {
            block(side * 7.48, 2.6, z, 0.17, 5.2, 0.34, 0x504c65);
            panel(
                [
                    vec3(side * 7.49, 5.15, z),
                    vec3(side * 5.36, 9.92, z),
                    vec3(side * 5.36, 9.92, z - 0.19),
                    vec3(side * 7.49, 5.15, z - 0.19),
                ],
                0x91bfef,
            );
        }
        block(0., 9.88, z, 10.8, 0.12, 0.20, 0xbacfff);
        z -= 14.;
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0., 1.);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.,
    )
}

impl Textures {
    pub fn new() -> Self {
        let sky = texture(1280, 320, |x, y| {
            let haze = mix(
                Color::from_hex(0x47618b),
                Color::from_hex(0xff9275),
                y * 1.55,
            );
            let sky = mix(haze, Color::from_hex(0xffdb91), (y - 0.52) * 2.6);
            let clouds = noise(x * 8., y * 10.) * 0.58
                + noise(x * 20., y * 28.) * 0.26
                + noise(x * 58., y * 67.) * 0.16;
            let sky = mix(
                sky,
                Color::from_hex(0x804a69),
                (clouds - 0.46) * 1.55 * (1. - y),
            );
            let glow = vec2((x - 0.53) * 4., y - 0.54).length();
            mix(sky, Color::from_hex(0xffdf92), 0.88 * (-glow * 3.6).exp())
        });
        let asphalt = texture(512, 512, |x, y| {
            let stripe = (x - 0.5) * 11. / LANE;
            let wear = ((stripe - stripe.round()).abs() - 0.26).abs();
            // Keep the surface softly mottled instead of high-contrast per-pixel
            // noise, which shimmers and looks grainy on dense phone displays.
            let grain = hash((x * 512.) as u32, (y * 512.) as u32);
            let long_streaks = noise(x * 58., y * 5.);
            let patches = noise(x * 9., y * 9.);
            let brightness = 0.5 + 0.07 * grain + 0.09 * long_streaks + 0.06 * patches
                - 0.18 * (-wear * 14.).exp();
            mix(
                Color::from_hex(0x191f29),
                Color::from_hex(0x66616a),
                brightness,
            )
        });
        let windows = texture(256, 512, |x, y| {
            let (u, v) = (x * 9., y * 16.);
            let light = hash(u as u32, v as u32);
            if u.fract() < 0.17 || v.fract() < 0.34 {
                Color::from_hex(0x343043)
            } else if light > 0.88 {
                mix(Color::from_hex(0xf5a467), WHITE, (light - 0.88) * 4.)
            } else {
                mix(
                    Color::from_hex(0x282639),
                    Color::from_hex(0x86617a),
                    light * 0.4 + y * 0.4,
                )
            }
        });
        let shadow = texture(128, 128, |x, y| {
            let d = ((x - 0.5).abs().powi(4) + (y - 0.5).abs().powi(4)).sqrt();
            Color::new(0.025, 0.018, 0.045, (1. - d * 4.).max(0.) * 0.85)
        });
        let lighting = load_material(
            ShaderSource::Glsl {
                vertex: include_str!("sunset.vert"),
                fragment: include_str!("sunset.frag"),
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_write: true,
                    depth_test: Comparison::LessOrEqual,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("Drive", UniformType::Float4),
                    UniformDesc::new("TunnelZ", UniformType::Float2),
                ],
                ..Default::default()
            },
        )
        .expect("sunset shader");
        let glow = texture(128, 128, |x, y| {
            let r = vec2(x - 0.5, y - 0.5).length() * 2.;
            Color::new(1., 1., 1., (1. - r).max(0.).powi(3))
        });
        let models = crate::models::Models::new();
        let cached = crate::scene::build_cached(&models);
        Self {
            palms: [10, 5, 2].map(|segments| std::array::from_fn(|i| palm(i as u32, segments))),
            models,
            cached,
            beach: BeachProps::new(),
            lighting,
            glow,
            sky,
            asphalt,
            windows,
            shadow,
        }
    }

    pub fn skyline(&self, distance: f32) {
        let (w, h) = (screen_width(), screen_height());
        clear_background(Color::from_hex(0xd99380));
        draw_texture_ex(
            &self.sky,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h * 0.32)),
                ..Default::default()
            },
        );
        draw_circle(w * 0.53, h * 0.173, h * 0.048, Color::from_hex(0xfffac9));
        let start = last_coast_start(distance + 60.);
        let coast =
            ((distance - start + 60.).min(start + COAST_LENGTH - distance) / 60.).clamp(0., 1.);
        if coast > 0. {
            draw_rectangle(
                0.,
                h * 0.30,
                w,
                h * 0.70,
                mix(Color::from_hex(0xd99380), Color::from_hex(0x689ca5), coast),
            );
        }
        if coast == 1. {
            return;
        }
        for layer in 0..2 {
            for i in 0..95 {
                let height =
                    h * (0.057 + hash(i, layer) * 0.078 - layer as f32 * 0.028) * (1. - coast);
                draw_rectangle(
                    i as f32 * w / 95.,
                    h * 0.31 - height,
                    w / 95. + 1.,
                    height,
                    Color::from_hex([0xcb827b, 0x985e6b][layer as usize]),
                );
            }
        }
    }

    pub fn road(&self, distance: f32, tunnel: &Tunnel) {
        for i in 0..14 {
            draw_plane(
                vec3(0., 0., distance % 11. - i as f32 * 11.),
                vec2(5.5, 5.5),
                Some(&self.asphalt),
                WHITE,
            );
        }
        for side in [-1., 1.] {
            if !is_coast(distance) {
                self.roadside(side, distance);
            }
            block(side * 4.9, 0.008, -60., 0.13, 0.01, 140., 0xffcf73);
            block(side * 5.38, 0.1, -60., 0.28, 0.2, 140., 0x78717a);
            for (y, color) in [
                (0.48, 0x554e59),
                (0.56, 0x928690),
                (0.64, 0x605c68),
                (0.72, 0xd8b8a3),
            ] {
                block(side * 5.32, y, -60., 0.12, 0.08, 140., color);
            }
            for i in 0..22 {
                let z = 5. + distance % 6. - i as f32 * 6.;
                block(side * LANE / 2., 0.008, z, 0.12, 0.01, 2.8, 0xe9dfd1);
                block(side * 5.42, 0.46, z, 0.12, 0.68, 0.16, 0x464251);
                block(side * 5.29, 0.76, z, 0.09, 0.13, 0.09, 0xff9745);
                // Short shoulder markings give the eye a nearby distance cue.
                block(side * 5.08, 0.012, z, 0.17, 0.012, 1.35, 0xe2c596);
                if i % 3 == 0 {
                    // Lamp spacing uses its own loop period to avoid popping.
                    let p = z + distance % 18. - distance % 6.;
                    if is_coast(distance - p) {
                        continue;
                    }
                    block(side * 5.7, 3.6, p, 0.11, 7.2, 0.11, 0x393345);
                    block(side * 4.9, 7.2, p, 1.71, 0.1, 0.12, 0x383342);
                    block(side * 4.32, 7.13, p, 0.75, 0.09, 0.28, 0xffedbd);
                }
            }
            let buildings = std::array::from_fn::<_, 14, _>(|i| {
                let i = i as u32;
                let seed = if side < 0. { 2 } else { 7 };
                let z = (distance - i as f32 * 10. - 9.).rem_euclid(140.) - 131.;
                let x = side * (16. + hash(i, seed) * 10.);
                let height = 7. + hash(i, seed + 1) * 15.;
                (x, height, z)
            });
            // Keep all facades together so the GPU binds the window texture once.
            for (x, height, z) in buildings
                .into_iter()
                .filter(|(_, _, z)| !is_coast(distance - z))
            {
                let tint = mix(WHITE, Color::from_hex(0xffc3a5), -z / 170.);
                draw_cube(
                    vec3(x, height / 2., z),
                    vec3(8., height, 8.),
                    Some(&self.windows),
                    tint,
                );
            }
            for (x, height, z) in buildings
                .into_iter()
                .filter(|(_, _, z)| !is_coast(distance - z))
            {
                block(x, height + 0.5, z, 5., 1., 5., 0x493e53);
                block(
                    x - side * 4.,
                    height / 2.,
                    z + 4.,
                    0.13,
                    height,
                    0.13,
                    0xa57371,
                );
            }
        }
        coast(distance, &self.beach);
        neon_tunnel(distance, tunnel);
        // Fill only remaining gaps after nearer surfaces have written depth.
        draw_plane(
            vec3(0., if is_coast(distance) { -3. } else { -0.06 }, -60.),
            vec2(75., 70.),
            None,
            Color::from_hex(0x49404c),
        );
    }

    fn roadside(&self, side: f32, distance: f32) {
        block(side * 7., 0., -60., 2.9, 0.25, 140., 0x877983);
        block(side * 8.45, 0.06, -60., 0.18, 0.26, 140., 0xb1a097);
        block(side * 10.2, -0.07, -60., 3.3, 0.08, 140., 0x343241);
        for i in 0..32 {
            let z = 6. + distance % 4. - i as f32 * 4.;
            block(side * 7., 0.13, z, 2.85, 0.01, 0.035, 0x514750);
        }
        for i in 0..12 {
            let z = (distance + if side > 0. { 4. } else { 0. } - i as f32 * 11.).rem_euclid(132.)
                - 124.;
            let x = side * 7.25;
            let height = 4.3 + hash(i, 11) * 2.3;
            block(x, 0.37, z, 1.45, 0.48, 2.25, 0x67535a);
            block(x, 0.62, z, 1.53, 0.13, 2.32, 0xc49a7a);
            block(x, 0.74, z, 1.34, 0.22, 2.1, 0x354739);
            block(
                x,
                height * 0.5 + 0.42,
                z,
                0.25,
                height - 0.8,
                0.25,
                0x614134,
            );
            block(
                x - side * 0.125,
                height * 0.5 + 0.42,
                z,
                0.02,
                height - 0.8,
                0.16,
                0x986545,
            );
            let model = Mat4::from_translation(vec3(x, height, z));
            // Only access the render-thread model stack for the push and pop.
            unsafe {
                get_internal_gl().quad_gl.push_model_matrix(model);
            }
            let detail = if z < -60. {
                2
            } else if z < -24. {
                1
            } else {
                0
            };
            draw_mesh(&self.palms[detail][i as usize % 4]);
            unsafe {
                get_internal_gl().quad_gl.pop_model_matrix();
            }
        }
        for i in 0..7 {
            let z = (distance + if side > 0. { 1. } else { 9. } - i as f32 * 18.).rem_euclid(126.)
                - 117.;
            let x = side * 10.;
            let paint = [
                0x526682, 0xd8c6af, 0x762e37, 0x414352, 0xc78a3e, 0xabb5bc, 0x436260,
            ][i];
            draw_plane(
                vec3(x, -0.02, z + 0.35),
                vec2(1.5, 2.8),
                Some(&self.shadow),
                WHITE,
            );
            block(x, 0.55, z, 1.95, 0.66, 4.15, paint);
            block(x, 1.12, z + 0.17, 1.68, 0.53, 2.34, 0x252537);
            block(x, 1.42, z + 0.17, 1.72, 0.1, 2.4, paint);
            block(x - side * 0.85, 1.12, z + 0.17, 0.04, 0.56, 0.1, paint);
            for end in [-1., 1.] {
                block(
                    x - side * 0.87,
                    0.27,
                    z + end * 1.29,
                    0.31,
                    0.59,
                    0.68,
                    0x161621,
                );
                block(
                    x - side * 1.03,
                    0.28,
                    z + end * 1.29,
                    0.03,
                    0.31,
                    0.38,
                    0x958684,
                );
                block(x + end * 0.67, 0.68, z + 2.09, 0.46, 0.15, 0.05, 0xff5538);
            }
        }
        for i in 0..3 {
            let z = distance % 48. - i as f32 * 48. - 8.;
            if z > 9. {
                continue;
            }
            let x = side * 6.18;
            block(x, 1.37, z, 0.1, 2.65, 0.1, 0x948d88);
            block(x, 2.42, z, 1.06, 1.26, 0.12, 0xf2e6d0);
            block(x, 2.42, z + 0.07, 0.96, 1.16, 0.03, 0x163b43);
            for j in 0..2 {
                let y = 2.05 + j as f32 * 0.48;
                for dy in [0., 0.32] {
                    let end = vec3(x + side * 0.25, y + dy, z + 0.1);
                    let mid = vec3(x - side * 0.25, y + 0.16, z + 0.1);
                    let half = Vec3::X * 0.12;
                    panel([end - half, end + half, mid + half, mid - half], 0xffcd54);
                }
            }
        }
    }
}

// Build the curved, split palm leaves once and reuse them along the road.
fn palm(seed: u32, segments: u32) -> Mesh {
    let mut mesh = Mesh {
        vertices: vec![],
        indices: vec![],
        texture: None,
    };
    for i in 0..17 {
        let angle = i as f32 * 2.4 + seed as f32;
        let radial = vec3(angle.cos(), 0., angle.sin());
        let across = vec3(-angle.sin(), 0., angle.cos());
        let length = 1.6 + hash(i, seed) * 1.15;
        let drop = hash(i, seed + 7) * 2.45;
        let point = |t: f32| radial * t * length + Vec3::Y * (3.3 * t - (2.2 + drop) * t * t);
        for j in 0..segments {
            let t = j as f32 / segments as f32;
            let base = point(t);
            let tip = point((j + 1) as f32 / segments as f32);
            let width = 0.035 + 0.34 * ((t + 0.5 / segments as f32) * std::f32::consts::PI).sin();
            for side in [-1., 1.] {
                let color = Color::from_hex(
                    if side < 0. {
                        [0x243b36, 0x2b4436, 0x364937]
                    } else {
                        [0x4b623e, 0x627443, 0x52603b]
                    }[i as usize % 3],
                );
                let edge = (side * across + radial * 0.65 - Vec3::Y * 0.4) * width;
                let index = mesh.vertices.len() as u16;
                for p in [base, tip, tip + edge, base + edge + radial * 0.06] {
                    mesh.vertices.push(Vertex::new2(p, Vec2::ZERO, color));
                }
                mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|n| n + index));
            }
        }
    }
    mesh
}
