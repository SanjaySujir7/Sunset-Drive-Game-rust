use crate::game::Hazard;
use crate::game::{LIP, RAMP_START, TRAIL, jump_height};
use crate::models::{BLOCK_INDICES, MeshBuilder, Models, PANEL_INDICES, place};
use crate::{
    game::{Game, LANE},
    scenery::Textures,
};
use macroquad::prelude::*;
use std::f32::consts::FRAC_PI_2;

pub fn block(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, color: u32) {
    // Solid boxes share their eight corners. One indexed submission replaces six faces.
    let (a, b) = (x - w * 0.5, x + w * 0.5);
    let (c, e) = (y - h * 0.5, y + h * 0.5);
    let (f, g) = (z - d * 0.5, z + d * 0.5);
    solid(
        [
            vec3(a, c, f),
            vec3(b, c, f),
            vec3(b, e, f),
            vec3(a, e, f),
            vec3(a, c, g),
            vec3(b, c, g),
            vec3(b, e, g),
            vec3(a, e, g),
        ],
        &BLOCK_INDICES,
        color,
    );
}

fn solid<const N: usize>(points: [Vec3; N], indices: &[u16], color: u32) {
    let tint = Color::from_hex(color);
    let vertices = points.map(|p| Vertex::new2(p, Vec2::ZERO, tint));
    // SAFETY: Borrow the renderer only on the main thread for this submission.
    // No other Macroquad context access occurs while this borrow is live.
    let gl = unsafe { get_internal_gl().quad_gl };
    gl.texture(None);
    gl.draw_mode(DrawMode::Triangles);
    gl.geometry(&vertices, indices);
}

pub fn panel(points: [Vec3; 4], color: u32) {
    solid(points, &PANEL_INDICES, color);
}

// Static, repeated objects are built once at startup and reused with a model matrix.
pub struct Cached {
    pub player: [Mesh; 2],
    pub apex: [Mesh; 2],
    pub traffic: Mesh,
    pub truck: Mesh,
    pub parked: [Mesh; 2],
    pub barrier: Mesh,
    pub drums: Mesh,
    pub cargo: Mesh,
    pub ramp: Mesh,
}

pub fn build_cached(models: &Models) -> Cached {
    Cached {
        apex: [false, true].map(build_apex),
        player: [false, true].map(|braking| {
            let mut builder = MeshBuilder::new();
            build_car(&mut builder, models, braking);
            builder.build()
        }),
        traffic: {
            let mut builder = MeshBuilder::new();
            build_traffic_car(&mut builder, models, false, false);
            builder.build()
        },
        truck: build_truck(models),
        parked: [false, true].map(|blink| {
            let mut builder = MeshBuilder::new();
            build_traffic_car(&mut builder, models, true, blink);
            builder.build()
        }),
        barrier: {
            let mut builder = MeshBuilder::new();
            build_barrier(&mut builder);
            builder.build()
        },
        drums: {
            let mut builder = MeshBuilder::new();
            for offset in [-0.84, 0., 0.84] {
                builder.append(
                    &models.drum,
                    Mat4::from_rotation_translation(
                        Quat::from_rotation_x(-FRAC_PI_2),
                        vec3(offset, 0., 0.),
                    ),
                );
            }
            builder.build()
        },
        cargo: {
            let mut builder = MeshBuilder::new();
            build_cargo(&mut builder);
            builder.build()
        },
        ramp: {
            let mut builder = MeshBuilder::new();
            build_ramp(&mut builder);
            builder.build()
        },
    }
}

fn build_nose(builder: &mut MeshBuilder, x: f32) {
    // Recessed center grille, a lower splitter and paired daytime running lights.
    let p = |u, v| vec3(x + u, v, -1.967);
    builder.panel(
        [p(-0.49, 0.26), p(0.49, 0.26), p(0.39, 0.51), p(-0.39, 0.51)],
        0x100f19,
    );
    for i in -5..=5 {
        builder.block(
            x + i as f32 * 0.073,
            0.381,
            -1.977,
            0.013,
            0.21,
            0.014,
            0x3f414e,
        );
    }
    builder.block(x, 0.203, -1.94, 1.81, 0.065, 0.23, 0x191923);
    builder.block(x, 0.244, -1.99, 1.55, 0.018, 0.081, 0xff5634);
    builder.block(x, 0.56, -1.97, 0.10, 0.047, 0.02, 0xffdf95);
    for side in [-1., 1.] {
        let u = |offset: f32| x + side * offset;
        builder.block(u(0.646), 0.35, -1.968, 0.247, 0.133, 0.035, 0x221b28);
        builder.block(u(0.646), 0.35, -1.99, 0.22, 0.016, 0.015, 0x62515a);
        builder.block(u(0.614), 0.532, -1.966, 0.407, 0.136, 0.03, 0x231928);
        builder.block(u(0.614), 0.557, -1.99, 0.345, 0.036, 0.024, 0xfff9d8);
        builder.block(u(0.766), 0.523, -1.99, 0.042, 0.081, 0.024, 0xfff9d8);
        builder.block(u(0.542), 0.506, -1.99, 0.15, 0.025, 0.024, 0xffcf88);
        for i in 0..3 {
            let t = 0.3 + i as f32 * 0.15;
            builder.block(
                u(0.46),
                0.66 + t * 0.17,
                -1.95 + t * 0.61,
                0.25,
                0.014,
                0.04,
                0x34202b,
            );
        }
    }
}

fn build_car(builder: &mut MeshBuilder, parts: &Models, braking: bool) {
    let x = 0.;
    // Cross sections from the hood to the rear lip: depth, width, shoulder, roof width and height.
    let sections = [
        (-1.95, 0.86, 0.54, 0.78, 0.65),
        (-1.34, 1.02, 0.76, 0.86, 0.82),
        (-0.98, 1., 0.79, 0.86, 0.85),
        (-0.27, 0.99, 0.82, 0.7, 1.32),
        (0.23, 1., 0.84, 0.71, 1.37),
        (0.61, 1.04, 0.87, 0.72, 1.32),
        (1.38, 1.1, 0.92, 0.76, 1.01),
        (1.76, 1.06, 0.92, 0.82, 1.0),
        (1.9, 0.97, 0.82, 0.88, 0.9),
    ];
    let rings = sections.map(|(z, w, y, r, h)| {
        let p = |u, v| vec3(x + u, v, z);
        [
            p(-w + 0.1, 0.21),
            p(-w, 0.46),
            p(-w, y),
            p(-0.86, y + 0.03),
            p(-r, h),
            p(r, h),
            p(0.86, y + 0.03),
            p(w, y),
            p(w, 0.46),
            p(w - 0.1, 0.21),
        ]
    });
    // Close both end profiles and connect the bottom edges with a floor pan.
    for cap in [rings[0], rings[rings.len() - 1]] {
        for j in 0..4 {
            builder.panel([cap[j], cap[j + 1], cap[8 - j], cap[9 - j]], 0xd1292e);
        }
    }
    build_nose(builder, x);
    for (i, pair) in rings.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        builder.panel([a[0], b[0], b[9], a[9]], 0x181621);
        let mut colors = [
            0x721320, 0xa21c27, 0xff7962, 0xe8483b, 0xff5140, 0xe6372c, 0xff8a65, 0xc32224,
            0x811825,
        ];
        if (2..=4).contains(&i) {
            colors[3] = 0x232333;
            colors[5] = 0x333044;
        }
        if i == 2 || i == 5 {
            colors[4] = 0x342f42;
        }
        if i == 2 {
            let glass =
                |u: f32, v: f32| a[4].lerp(a[5], u).lerp(b[4].lerp(b[5], u), v) + Vec3::Y * 0.006;
            builder.panel(
                [
                    glass(0., 0.71),
                    glass(1., 0.71),
                    glass(1., 1.),
                    glass(0., 1.),
                ],
                0x55465c,
            );
            for u in [0., 0.952] {
                builder.panel(
                    [
                        glass(u, 0.),
                        glass(u + 0.048, 0.),
                        glass(u + 0.048, 1.),
                        glass(u, 1.),
                    ],
                    0xd53532,
                );
            }
        }
        for (j, color) in colors.into_iter().enumerate() {
            builder.panel([a[j], a[j + 1], b[j + 1], b[j]], color);
        }
        if i != 2 && i != 5 {
            for side in [-1., 1.] {
                let stripe = |p: Vec3, w: f32| vec3(x + side * w, p.y + 0.004, p.z);
                builder.panel(
                    [
                        stripe(a[4], 0.035),
                        stripe(a[4], 0.19),
                        stripe(b[4], 0.19),
                        stripe(b[4], 0.035),
                    ],
                    0x242234,
                );
            }
        }
    }
    for i in 1..7 {
        let t = i as f32 / 7.;
        let p = rings[5][4].lerp(rings[6][4], t);
        builder.block(x, p.y + 0.004, p.z, 1.37, 0.007, 0.009, 0x665365);
    }
    builder.block(x, 0.56, 1.86, 1.91, 0.67, 0.1, 0xbb2025);
    builder.block(x, 0.72, 1.92, 1.93, 0.29, 0.034, 0x180f1b);
    for i in -3..=3 {
        builder.block(
            x + i as f32 * 0.125,
            0.28,
            1.975,
            0.026,
            0.18,
            0.115,
            0x0f1018,
        );
    }
    builder.block(x, 0.32, 1.92, 1.77, 0.19, 0.08, 0x201e29);
    builder.block(x, 0.5, 1.93, 0.46, 0.14, 0.03, 0xffdeb1);
    builder.block(x, 0.71, 1.95, 0.13, 0.05, 0.02, 0xd5b9ac);
    builder.block(x, 1.17, 1.74, 2.13, 0.048, 0.23, 0x211e2c);
    builder.block(x, 1.197, 1.83, 2.13, 0.016, 0.038, 0x676572);
    for side in [-1., 1.] {
        builder.block(x + side * 0.49, 1.07, 1.74, 0.05, 0.2, 0.15, 0x252129);
        builder.block(x + side * 1.058, 1.185, 1.74, 0.035, 0.13, 0.32, 0xcf252a);
        builder.block(x + side * 1.04, 0.93, -0.72, 0.29, 0.11, 0.16, 0xd73932);
        builder.block(x + side * 1.08, 0.93, -0.63, 0.19, 0.073, 0.02, 0x393846);
        for offset in [-1., 1.] {
            builder.append(
                &parts.lights[braking as usize],
                Mat4::from_translation(vec3(x + side * (0.64 + offset * 0.158), 0.72, 1.94)),
            );
            builder.append(
                &parts.exhaust,
                Mat4::from_translation(vec3(x + side * (0.68 + offset * 0.09), 0.32, 1.96)),
            );
        }
    }
    if braking {
        builder.block(x, 1.02, 1.75, 0.72, 0.035, 0.04, 0xff3520);
    }
}

// A low track coupe with arched fenders wrapped around the animated wheels.
fn build_apex(braking: bool) -> Mesh {
    let mut b = MeshBuilder::new();
    let paint = 0x18bda9;
    let carbon = 0x1b2430;
    let ring = |z: f32| {
        let axle = (z + 1.17).abs().min((z - 1.23).abs());
        let fender = (-4. * axle * axle).exp();
        let arch = if axle < 0.44 {
            0.37 + (0.44 * 0.44 - axle * axle).sqrt()
        } else {
            0.26
        };
        let taper = ((z.abs() - 1.55) / 0.45).clamp(0., 1.);
        let w = 0.99 + 0.12 * fender - 0.14 * taper;
        let sill = 0.67 + 0.20 * fender - 0.13 * taper;
        let deck = 0.71 + 0.10 * ((z + 1.) / 2.).clamp(0., 1.) - 0.18 * (-z - 1.).max(0.);
        [
            vec3(-w, arch, z),
            vec3(-w, sill, z),
            vec3(-w * 0.79, sill + 0.04, z),
            vec3(-0.63, deck, z),
            vec3(0.63, deck, z),
            vec3(w * 0.79, sill + 0.04, z),
            vec3(w, sill, z),
            vec3(w, arch, z),
        ]
    };
    for i in 0..48 {
        let a = ring(-2. + i as f32 / 12.);
        let c = ring(-2. + (i + 1) as f32 / 12.);
        for (j, tint) in [
            0x128f87, 0x55e1c7, paint, 0x22cbb5, paint, 0x55e1c7, 0x128f87,
        ]
        .into_iter()
        .enumerate()
        {
            b.panel([a[j], a[j + 1], c[j + 1], c[j]], tint);
        }
    }
    for z in [-2., 2.] {
        let r = ring(z);
        for j in 0..3 {
            b.panel([r[j], r[j + 1], r[6 - j], r[7 - j]], paint);
        }
    }
    // Crown the greenhouse in both directions. The windshield flows over a
    // narrow painted roof into a long backlight between two flying buttresses.
    let cabin = [
        (-1.13, 0.68, 0.75),
        (-0.88, 0.72, 0.94),
        (-0.55, 0.69, 1.19),
        (-0.32, 0.63, 1.29),
        (0.02, 0.63, 1.31),
        (0.31, 0.65, 1.26),
        (0.64, 0.67, 1.10),
        (1.06, 0.69, 0.84),
    ]
    .map(|(z, w, h)| {
        let belt = 0.74 + 0.05 * (z + 1.13) / 2.19;
        let shoulder = belt + (h - belt) * 0.82;
        [
            vec3(-0.83, belt, z),
            vec3(-w, shoulder, z),
            vec3(-w * 0.78, h - 0.025, z),
            vec3(0., h, z),
            vec3(w * 0.78, h - 0.025, z),
            vec3(w, shoulder, z),
            vec3(0.83, belt, z),
        ]
    });
    for (i, pair) in cabin.windows(2).enumerate() {
        let (a, c) = (pair[0], pair[1]);
        for j in 0..6 {
            let side_glass = j == 0 || j == 5;
            let tint = if side_glass {
                0x182c39
            } else if (3..5).contains(&i) {
                paint
            } else if j == 1 || j == 4 {
                0x365062
            } else {
                0x486478
            };
            b.panel([a[j], a[j + 1], c[j + 1], c[j]], tint);
        }
        for (edge, inner) in [(1, 2), (5, 4)] {
            b.panel(
                [
                    a[edge],
                    a[edge].lerp(a[inner], 0.20),
                    c[edge].lerp(c[inner], 0.20),
                    c[edge],
                ]
                .map(|p| p + Vec3::Y * 0.003),
                paint,
            );
        }
    }
    for side in [-1., 1.] {
        let p = |x, y, z| vec3(side * x, y, z);
        b.panel(
            [
                p(0.98, 0.36, -0.51),
                p(1.01, 0.55, 0.24),
                p(1.06, 0.68, 0.60),
                p(1.02, 0.34, 0.45),
            ],
            carbon,
        );
        b.block(side * 1.01, 0.25, 0., 0.13, 0.08, 1.26, carbon);
        b.block(side * 0.89, 0.89, -0.52, 0.26, 0.09, 0.19, paint);
        b.panel(
            [
                p(0.39, 0.54, -2.01),
                p(0.78, 0.54, -2.01),
                p(0.87, 0.65, -1.80),
                p(0.77, 0.65, -1.80),
            ],
            0xfff5d2,
        );
        b.block(
            side * 0.65,
            0.52,
            2.012,
            0.50,
            0.065,
            0.04,
            if braking { 0xff593b } else { 0xc7242d },
        );
        // Raised rear haunch running from the roof rail to the tail, with a
        // visible channel between the buttress and the engine cover.
        let crest = [
            p(0.65, 1.25, 0.29),
            p(0.80, 1.11, 0.73),
            p(0.91, 0.96, 1.24),
            p(0.93, 0.85, 1.74),
        ];
        for edge in crest.windows(2) {
            let foot = |v: Vec3| vec3(v.x + side * 0.075, 0.80, v.z);
            let bevel = vec3(-side * 0.064, -0.012, 0.);
            b.panel([foot(edge[0]), edge[0], edge[1], foot(edge[1])], paint);
            b.panel(
                [edge[0], edge[0] + bevel, edge[1] + bevel, edge[1]],
                0x6adac3,
            );
            b.panel(
                [
                    edge[0] + bevel,
                    foot(edge[0]) + bevel * 2.,
                    foot(edge[1]) + bevel * 2.,
                    edge[1] + bevel,
                ],
                0x147568,
            );
        }
        // Deep front brake ducts and contrasting hood vents set into the nose.
        b.panel(
            [
                p(0.49, 0.31, -2.007),
                p(0.78, 0.33, -2.007),
                p(0.84, 0.48, -2.007),
                p(0.55, 0.45, -2.007),
            ],
            carbon,
        );
        let hood = |x, z| p(x, ring(z)[3].y + 0.006, z);
        b.panel(
            [
                hood(0.27, -1.76),
                hood(0.38, -1.70),
                hood(0.53, -1.24),
                hood(0.34, -1.37),
            ],
            carbon,
        );
        // A swept lip follows the tail instead of a box-shaped wing.
        let lip = [
            p(0., 0.92, 1.81),
            p(0.99, 0.96, 1.70),
            p(1.03, 1.00, 1.86),
            p(0., 0.97, 1.98),
        ];
        b.panel(lip, 0x25323b);
        b.panel(
            [
                lip[2],
                lip[3],
                lip[3] - Vec3::Y * 0.045,
                lip[2] - Vec3::Y * 0.045,
            ],
            paint,
        );
        b.block(side * 0.67, 0.86, 1.84, 0.08, 0.20, 0.12, carbon);
    }
    b.panel(
        [
            vec3(-0.43, 0.30, -2.009),
            vec3(0.43, 0.30, -2.009),
            vec3(0.32, 0.45, -2.009),
            vec3(-0.32, 0.45, -2.009),
        ],
        carbon,
    );
    b.block(0., 0.25, -1.91, 1.78, 0.055, 0.28, carbon);
    b.block(0., 0.30, 1.96, 1.72, 0.17, 0.15, carbon);
    for i in -2..=2 {
        b.block(i as f32 * 0.28, 0.23, 1.92, 0.038, 0.16, 0.32, carbon);
    }
    for i in 0..5 {
        b.block(0., 0.823, 1.04 + i as f32 * 0.12, 0.94, 0.027, 0.07, carbon);
    }
    b.build()
}

fn build_barrier(builder: &mut MeshBuilder) {
    let (x, z) = (0., 0.);
    for side in [-1., 1.] {
        let u = x + side * 0.97;
        builder.block(u, 0.1, z, 0.45, 0.2, 0.75, 0x332e36);
        builder.block(u, 0.76, z, 0.13, 1.32, 0.15, 0xa49b90);
        builder.block(u, 1.44, z, 0.18, 0.19, 0.19, 0xffac21);
    }
    builder.block(x, 0.88, z, 2.54, 0.8, 0.22, 0xe2461e);
    builder.block(x, 1.28, z, 2.55, 0.04, 0.23, 0xff8657);
    for i in 0..4 {
        let p = vec3(x - 1.26 + i as f32 * 0.61, 0.49, z + 0.115);
        let slope = vec3(0.36, 0.77, 0.);
        let width = Vec3::X * 0.28;
        builder.panel([p, p + width, p + width + slope, p + slope], 0xfff1ce);
    }
}

fn build_traffic_car(builder: &mut MeshBuilder, parts: &Models, parked: bool, blink: bool) {
    let (x, z) = (0., 0.);
    let paint = if parked { 0xe69c2d } else { 0x338ac0 };
    let trim = if parked { 0xffc854 } else { 0x78c5df };
    let glass = 0x1b293e;
    builder.block(x, 0.49, z, 1.96, 0.55, 4.12, paint);
    builder.block(x, 0.81, z, 1.92, 0.17, 4.06, trim);
    builder.block(x, 0.94, z + 0.04, 1.82, 0.16, 2.61, paint);
    // Taper the windows toward the roof, with a steeper rear on the parked wagon.
    let rear = if parked { 1.69 } else { 1.29 };
    let roof = if parked { 1.36 } else { 0.75 };
    let base = |side: f32, d: f32| vec3(x + side * 0.91, 0.89, z + d);
    let top = |side: f32, d: f32| vec3(x + side * 0.76, 1.45, z + d);
    builder.panel(
        [
            base(-1., rear),
            base(1., rear),
            top(1., roof),
            top(-1., roof),
        ],
        glass,
    );
    builder.panel(
        [
            base(-1., -1.36),
            base(1., -1.36),
            top(1., -0.7),
            top(-1., -0.7),
        ],
        glass,
    );
    builder.block(
        x,
        1.47,
        z + (roof - 0.7) * 0.5,
        1.56,
        0.095,
        roof + 0.74,
        trim,
    );
    builder.block(x, 0.3, z + 2.065, 1.91, 0.16, 0.1, 0x212432);
    builder.block(x, 0.54, z + 2.075, 0.47, 0.17, 0.03, 0xf5e7bf);
    for side in [-1., 1.] {
        builder.panel(
            [
                base(side, -1.36),
                base(side, rear),
                top(side, roof),
                top(side, -0.7),
            ],
            glass,
        );
        let edge = base(side, rear);
        let corner = top(side, roof);
        let inset = Vec3::X * side * 0.085;
        builder.panel(
            [
                edge,
                corner,
                corner - inset + Vec3::Z * 0.01,
                edge - inset + Vec3::Z * 0.01,
            ],
            paint,
        );
        builder.block(x + side * 1.015, 0.98, z - 0.94, 0.22, 0.12, 0.17, paint);
        builder.block(
            x + side * 0.68,
            0.72,
            z + 2.07,
            0.48,
            0.18,
            0.055,
            if parked { 0xff2f1b } else { 0xc71e29 },
        );
        builder.block(
            x + side * 0.86,
            0.73,
            z + 2.106,
            0.13,
            0.14,
            0.024,
            if blink { 0xffed51 } else { 0x8b3426 },
        );
        for dz in [-1.32, 1.32] {
            builder.append(
                &parts.tire,
                Mat4::from_rotation_translation(
                    Quat::from_rotation_y(side * FRAC_PI_2),
                    vec3(x + side * 0.865, 0.37, z + dz),
                ),
            );
        }
    }
    if parked {
        builder.block(x, 1.56, z, 1.08, 0.09, 0.22, 0x252530);
        builder.block(
            x,
            1.65,
            z,
            0.87,
            0.12,
            0.19,
            if blink { 0xffed67 } else { 0xf68413 },
        );
    }
}

fn build_cargo(builder: &mut MeshBuilder) {
    let (x, z) = (0., 0.);
    for (dx, y) in [(-0.61, 0.56), (0.61, 0.56), (0., 1.63)] {
        let u = x + dx;
        builder.block(u, y, z, 1.19, 1.05, 1., 0xa85a2d);
        for s in [-1., 1.] {
            builder.block(u, y + s * 0.44, z + 0.51, 1.18, 0.13, 0.04, 0xefaa55);
            builder.block(u + s * 0.52, y, z + 0.52, 0.12, 1.03, 0.04, 0xd88842);
            let a = vec3(u - 0.45, y + s * 0.36, z + 0.55);
            let b = vec3(u + 0.45, y - s * 0.36, z + 0.55);
            builder.panel([a, b, b + Vec3::Y * 0.085, a + Vec3::Y * 0.085], 0xffcf80);
        }
    }
}

fn build_truck(models: &Models) -> Mesh {
    let mut b = MeshBuilder::new();
    b.block(0., 0.57, 0., 2.12, 0.33, 6.45, 0x34303c);
    b.block(0., 1.45, -2.36, 2.22, 1.65, 1.65, 0x228785);
    b.block(0., 1.78, -2.38, 2.24, 0.65, 1.48, 0x283f50);
    b.block(0., 1.97, 0.88, 2.40, 2.36, 4.74, 0xdfcea9);
    for side in [-1., 1.] {
        b.block(side * 1.2, 1.48, 0.88, 0.025, 0.28, 4.72, 0xcf6136);
        b.block(side * 0.59, 1.96, 3.27, 1.14, 2.20, 0.05, 0xbcb3a3);
        b.block(side * 0.18, 1.96, 3.31, 0.055, 2.13, 0.05, 0x565665);
        b.block(side * 0.93, 0.67, 3.24, 0.30, 0.18, 0.08, 0xf03c31);
        for axle in [-2.38, 1.49, 2.45] {
            b.append(
                &models.tire,
                Mat4::from_scale_rotation_translation(
                    Vec3::splat(1.2),
                    Quat::from_rotation_y(side * FRAC_PI_2),
                    vec3(side * 1.0, 0.44, axle),
                ),
            );
        }
    }
    b.build()
}

fn obstacle(kind: Hazard, x: f32, z: f32, textures: &Textures) {
    let at = vec3(x, 0., z);
    match kind {
        Hazard::Parked => {
            draw_plane(
                vec3(x, 0.019, z + 0.17),
                vec2(1.45, 2.58),
                Some(&textures.shadow),
                WHITE,
            );
            let blink = ((get_time() * 2.5) as u32).is_multiple_of(2);
            place(&textures.cached.parked[blink as usize], at, Quat::IDENTITY);
        }
        Hazard::Traffic => {
            draw_plane(
                vec3(x, 0.019, z + 0.17),
                vec2(1.45, 2.58),
                Some(&textures.shadow),
                WHITE,
            );
            place(&textures.cached.traffic, at, Quat::IDENTITY);
        }
        Hazard::Truck => {
            draw_plane(
                at + vec3(0., 0.019, 0.16),
                vec2(1.54, 3.58),
                Some(&textures.shadow),
                WHITE,
            );
            place(&textures.cached.truck, at, Quat::IDENTITY);
        }
        Hazard::Barrier => {
            draw_plane(
                vec3(x, 0.019, z + 0.22),
                vec2(1.68, 0.98),
                Some(&textures.shadow),
                WHITE,
            );
            place(&textures.cached.barrier, at, Quat::IDENTITY);
        }
        Hazard::Drums => {
            draw_plane(
                vec3(x, 0.019, z + 0.15),
                vec2(1.6, 0.91),
                Some(&textures.shadow),
                WHITE,
            );
            place(&textures.cached.drums, at, Quat::IDENTITY);
        }
        Hazard::Cargo => {
            draw_plane(
                vec3(x, 0.019, z + 0.15),
                vec2(1.6, 0.91),
                Some(&textures.shadow),
                WHITE,
            );
            place(&textures.cached.cargo, at, Quat::IDENTITY);
        }
    }
}

fn debris(x: f32, z: f32, hit: &crate::game::Crash) {
    let t = hit.age;
    let force = hit.impact / 40.;
    for i in 0..38 {
        let angle = i as f32 * 2.4;
        let spark = i >= 14;
        if spark && t > 0.55 {
            break;
        }
        let launch = 1.5 + force * (2. + (i % 6) as f32);
        let range = launch * (1. - (-2.5 * t).exp()) * 0.65;
        let u = x + angle.cos() * (range + 0.9);
        let v = z - range * (1.1 + angle.sin()) - hit.slide * 0.45;
        let y = 0.8 + launch * t * 0.75 - 4.905 * t * t;
        let bounce = (-y * 0.17).clamp(0., 1.);
        let height = 0.07 + y.max(0.) + 0.65 * bounce * (1. - bounce);
        if spark {
            block(u, height, v, 0.035, 0.035, 0.19, 0xffdc72);
        } else {
            block(
                u,
                height,
                v,
                0.23,
                0.13,
                0.26,
                [0xe04918, 0xffe8c6, 0x34313a][i % 3],
            );
        }
    }
}

fn build_ramp(builder: &mut MeshBuilder) {
    let p = |u: f32, d: f32| vec3(u, 0.028 + jump_height(d), -d);
    let strip = |builder: &mut MeshBuilder, left, right, color| {
        builder.panel(
            [
                p(left, RAMP_START),
                p(right, RAMP_START),
                p(right, LIP),
                p(left, LIP),
            ],
            color,
        )
    };
    strip(builder, -1.43, 1.43, 0x26364a);
    for side in [-1., 1.] {
        let edge = side * 1.43;
        let lip = p(edge, LIP);
        builder.solid(
            [p(edge, RAMP_START), lip, vec3(lip.x, 0., lip.z)],
            &[0, 1, 2],
            0xe29628,
        );
        strip(builder, side * 1.28, edge, 0xffc13d);
        for i in 0..3 {
            let d = RAMP_START + 0.45 + i as f32 * 1.8;
            let lift = Vec3::Y * 0.02;
            builder.panel(
                [
                    p(side * 0.96, d) + lift,
                    p(0., d + 0.7) + lift,
                    p(0., d + 1.22) + lift,
                    p(side * 0.96, d + 0.52) + lift,
                ],
                0x67ffe8,
            );
        }
    }
}

pub fn draw(game: &Game, textures: &Textures, showcase: bool, apex: bool) {
    let distance = game.meters + game.crash.as_ref().map_or(0., |hit| hit.slide);
    let shake = game.crash.as_ref().map_or(Vec3::ZERO, |hit| {
        let t = hit.age;
        vec3((t * 64.).sin(), (t * 49.).sin(), 0.) * hit.impact * 0.009 * (-6. * t).exp()
    });
    textures.skyline(distance);
    let aspect = screen_width() / screen_height().max(1.);
    // Tall screens need a closer, wider chase view rather than a distant top-down crop.
    let portrait = aspect < 0.85;
    let portrait_pullback = (1. / aspect.max(0.25) - 1.).max(0.);
    let follow = if portrait { 0.92 } else { 0.72 };
    let camera_x = game.x * follow / (1. + portrait_pullback * 0.08);
    let lift = game.height();
    let camera = if showcase {
        if portrait {
            let pull = portrait_pullback.min(1.4);
            Camera3D {
                up: Vec3::Y,
                position: vec3(0., 2.35 + pull * 0.45, 6.6 + pull * 2.55),
                target: vec3(0., 0.45, -4.4),
                fovy: (54. + pull * 4.).to_radians(),
                ..Default::default()
            }
        } else {
            Camera3D {
                up: Vec3::Y,
                position: vec3(0., 2.1, 5.7),
                target: vec3(0., 0.1, -4.3),
                fovy: 48f32.to_radians(),
                ..Default::default()
            }
        }
    } else {
        let pace = game.difficulty();
        if portrait {
            let pull = portrait_pullback.min(1.4);
            Camera3D {
                up: Vec3::Y,
                position: vec3(
                    camera_x,
                    3.15 - 0.35 * pace + lift * 0.45 + game.suspension * 0.7 + pull * 0.55,
                    7.2 - 0.45 * pace + pull * 1.8,
                ) + shake,
                target: vec3(
                    camera_x,
                    1.15 - 0.15 * pace + lift * 0.42,
                    -2.4 - pull * 0.7,
                ),
                fovy: (58. + 8. * pace + pull * 4.).to_radians(),
                ..Default::default()
            }
        } else {
            Camera3D {
                up: Vec3::Y,
                position: vec3(
                    camera_x,
                    3.8 - 0.65 * pace + lift * 0.58 + game.suspension * 0.8,
                    8.8 - 0.7 * pace,
                ) + shake,
                target: vec3(camera_x, 1.6 - 0.35 * pace + lift * 0.58, -1.2),
                fovy: (48. + 8. * pace).to_radians(),
                ..Default::default()
            }
        }
    };
    let yaw = if showcase {
        2.38 + (if apex { 0.72 } else { 0.08 }) * (get_time() as f32 * 0.45).sin()
    } else {
        game.yaw()
    };
    set_camera(&camera);
    textures.lighting.set_uniform(
        "Drive",
        vec4(
            5. + distance % 18.,
            game.x,
            yaw,
            if game.braking { 1. } else { 0.2 },
        ),
    );
    gl_use_material(&textures.lighting);
    textures.lighting.set_uniform(
        "TunnelZ",
        vec2(distance - game.tunnel.end, distance - game.tunnel.start),
    );
    textures.road(distance, &game.tunnel);
    for (index, row) in game.rows.iter().enumerate().filter(|_| !showcase) {
        let z = distance - row.distance;
        if z < -136. {
            continue;
        }
        for (slot, hazard) in row.hazards.iter().enumerate() {
            let Some(kind) = hazard else { continue };
            let lane = slot as i32 - 1;
            let mut object_z = -kind.ahead(row.distance - game.meters) + (distance - game.meters);
            if object_z > 8. {
                continue;
            }
            if let Some(hit) = &game.crash
                && hit.row == index
                && hit.lane == lane
            {
                if matches!(kind, Hazard::Parked | Hazard::Traffic | Hazard::Truck) {
                    // The struck vehicle rolls forward while our car skids to rest.
                    object_z -= hit.slide + hit.impact * 0.14 * (1. - (-3. * hit.age).exp());
                    obstacle(*kind, lane as f32 * LANE, object_z, textures);
                } else {
                    debris(lane as f32 * LANE, object_z, hit);
                }
            } else {
                obstacle(*kind, lane as f32 * LANE, object_z, textures);
            }
        }
        let x = row.lane as f32 * LANE;
        if row.ramp {
            place(&textures.cached.ramp, vec3(x, 0., z), Quat::IDENTITY);
        }
        if !row.has_trail {
            continue;
        }
        for (i, offset) in TRAIL.into_iter().enumerate() {
            let depth = z - offset;
            if row.picked[i] || !(-90.0..=5.0).contains(&depth) {
                continue;
            }
            let t = get_time() as f32 * 2.5 + i as f32 * 0.45;
            let altitude = if row.ramp { jump_height(offset) } else { 0. };
            if altitude == 0. && depth > -30. {
                draw_plane(
                    vec3(x, 0.019, depth),
                    vec2(0.54, 0.28),
                    Some(&textures.shadow),
                    WHITE,
                );
            }
            place(
                &textures.models.coin,
                vec3(x, altitude + 1.05 + 0.11 * t.sin(), depth),
                Quat::from_rotation_y(t),
            );
        }
    }
    let shadow =
        Mat4::from_translation(vec3(game.x - 0.08, 0.023, 0.12)) * Mat4::from_rotation_y(yaw);
    // SAFETY: The renderer is borrowed only for this push/pop on the render thread.
    unsafe {
        get_internal_gl().quad_gl.push_model_matrix(shadow);
    }
    draw_plane(
        Vec3::ZERO,
        vec2(1.65, 2.62),
        Some(&textures.shadow),
        Color::new(1., 1., 1., 1. - lift * 0.21),
    );
    unsafe {
        get_internal_gl().quad_gl.pop_model_matrix();
    }
    let rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(game.pitch());
    let chassis = Mat4::from_rotation_translation(rotation, vec3(game.x, lift, 0.));
    for side in [-1., 1.] {
        for z in [-1.17, 1.23] {
            place(
                &textures.models.tire,
                chassis.transform_point3(vec3(side * 0.945, 0.37, z)),
                rotation
                    * Quat::from_rotation_x(-distance / 0.37)
                    * Quat::from_rotation_y(side * FRAC_PI_2),
            );
        }
    }
    let pose = chassis
        * Mat4::from_translation(Vec3::Y * game.suspension)
        * Mat4::from_rotation_x(game.suspension * 0.33)
        * Mat4::from_rotation_z(game.roll);
    // SAFETY: Only change Macroquad's model stack on the render thread.
    // Drop each internal handle before issuing any other draw calls.
    unsafe {
        get_internal_gl().quad_gl.push_model_matrix(pose);
    }
    let body = if apex {
        &textures.cached.apex
    } else {
        &textures.cached.player
    };
    draw_mesh(&body[game.braking as usize]);
    unsafe {
        get_internal_gl().quad_gl.pop_model_matrix();
    }
    gl_use_default_material();
    set_default_camera();
    let project = camera.matrix();
    let glow = |point: Vec3, width: f32, color: Color| {
        let p = project * point.extend(1.);
        if p.w < 1. {
            return;
        }
        let size = screen_height() * width / p.w;
        let x = screen_width() * (1. + p.x / p.w) * 0.5;
        let y = screen_height() * (1. - p.y / p.w) * 0.5;
        draw_texture_ex(
            &textures.glow,
            x - size / 2.,
            y - size / 2.,
            color,
            DrawTextureParams {
                dest_size: Some(vec2(size, size)),
                ..Default::default()
            },
        );
    };
    for side in [-1., 1.] {
        for i in 0..5 {
            let z = 5. + distance % 18. - i as f32 * 18.;
            if crate::game::is_coast(distance - z) {
                continue;
            }
            glow(
                vec3(side * 4.32, 7.13, z),
                3.8,
                Color::new(1., 0.79, 0.43, 0.68),
            );
        }
        if showcase || yaw.cos() < -0.5 {
            glow(
                pose.transform_point3(vec3(side * 0.615, 0.54, -1.99)),
                1.45,
                Color::new(1., 0.87, 0.61, 0.54),
            );
            continue;
        }
        glow(
            pose.transform_point3(vec3(side * 0.63, 0.72, 1.95)),
            1.05,
            Color::new(1., 0.12, 0.04, if game.braking { 0.85 } else { 0.32 }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_models_fit_the_draw_batch() {
        let models = Models::new();
        let cached = build_cached(&models);
        let meshes = [
            ("player", &cached.player[0]),
            ("braking player", &cached.player[1]),
            ("traffic", &cached.traffic),
            ("parked", &cached.parked[0]),
            ("blinking parked", &cached.parked[1]),
            ("barrier", &cached.barrier),
            ("drums", &cached.drums),
            ("cargo", &cached.cargo),
            ("ramp", &cached.ramp),
        ];
        for (name, mesh) in meshes {
            assert!(!mesh.indices.is_empty(), "{name} mesh is empty");
            assert_eq!(mesh.indices.len() % 3, 0, "{name} has partial triangles");
            assert!(
                mesh.indices.len() < 32768 && mesh.vertices.len() < u16::MAX as usize,
                "{name} exceeds the configured draw batch"
            );
            assert!(
                mesh.indices
                    .iter()
                    .all(|&i| (i as usize) < mesh.vertices.len()),
                "{name} has an out-of-range index"
            );
        }
    }
}
