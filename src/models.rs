use macroquad::prelude::*;
use std::f32::consts::TAU;

pub const BLOCK_INDICES: [u16; 36] = [
    0, 3, 2, 0, 2, 1, 4, 5, 6, 4, 6, 7, 0, 4, 7, 0, 7, 3, 1, 2, 6, 1, 6, 5, 3, 7, 6, 3, 6, 2, 0, 1,
    5, 0, 5, 4,
];
pub const PANEL_INDICES: [u16; 6] = [0, 1, 2, 0, 2, 3];

pub struct Models {
    pub coin: Mesh,
    pub tire: Mesh,
    pub exhaust: Mesh,
    pub lights: [Mesh; 2],
    pub drum: Mesh,
}

// Combines static primitives and prebuilt parts into one mesh uploaded once.
pub struct MeshBuilder {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl MeshBuilder {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn solid<const N: usize>(&mut self, points: [Vec3; N], indices: &[u16], color: u32) {
        let base = self.vertices.len() as u16;
        let tint = Color::from_hex(color);
        self.vertices
            .extend(points.map(|p| Vertex::new2(p, Vec2::ZERO, tint)));
        self.indices
            .extend(indices.iter().map(|&index| base + index));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn block(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, color: u32) {
        let (a, b) = (x - w * 0.5, x + w * 0.5);
        let (c, e) = (y - h * 0.5, y + h * 0.5);
        let (f, g) = (z - d * 0.5, z + d * 0.5);
        self.solid(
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

    pub fn panel(&mut self, points: [Vec3; 4], color: u32) {
        self.solid(points, &PANEL_INDICES, color);
    }

    pub fn append(&mut self, mesh: &Mesh, transform: Mat4) {
        let base = self.vertices.len() as u16;
        self.vertices.extend(mesh.vertices.iter().map(|vertex| {
            let mut vertex = *vertex;
            vertex.position = transform.transform_point3(vertex.position);
            vertex
        }));
        self.indices
            .extend(mesh.indices.iter().map(|&index| base + index));
    }

    pub fn build(self) -> Mesh {
        Mesh {
            vertices: self.vertices,
            indices: self.indices,
            texture: None,
        }
    }
}

// Sweep a radius/depth profile around Z. Each band has its own finish.
fn lathe(steps: usize, profile: &[(f32, f32, u32)]) -> Mesh {
    let mut mesh = Mesh {
        vertices: vec![],
        indices: vec![],
        texture: None,
    };
    for i in 0..steps {
        let point = |j: usize, r: f32, z: f32| {
            let angle = TAU * j as f32 / steps as f32;
            vec3(angle.cos() * r, angle.sin() * r, z)
        };
        for pair in profile.windows(2) {
            let (r, z, _) = pair[0];
            let (s, w, color) = pair[1];
            let base = mesh.vertices.len() as u16;
            for p in [
                point(i, r, z),
                point(i + 1, r, z),
                point(i + 1, s, w),
                point(i, s, w),
            ] {
                mesh.vertices
                    .push(Vertex::new2(p, Vec2::ZERO, Color::from_hex(color)));
            }
            mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|n| base + n));
        }
    }
    mesh
}

fn coin() -> Mesh {
    let mut mesh = lathe(
        32,
        &[
            (0., -0.08, 0),
            (0.49, -0.08, 0xf1a61a),
            (0.52, -0.11, 0xa65509),
            (0.59, -0.11, 0xffed83),
            (0.63, -0.07, 0xffc13a),
            (0.63, 0.07, 0xc77409),
            (0.59, 0.11, 0xffd444),
            (0.52, 0.11, 0xfff29b),
            (0.49, 0.08, 0xa65509),
            (0., 0.08, 0xf1a61a),
        ],
    );
    for side in [-1., 1.] {
        let star = |i: usize| {
            let a = TAU * i as f32 / 10.;
            let r = if i.is_multiple_of(2) { 0.42 } else { 0.205 };
            vec3(r * a.sin(), r * a.cos(), side * 0.081)
        };
        for i in 0..10 {
            let base = mesh.vertices.len() as u16;
            let color = if i % 2 == 0 { 0xfff8b5 } else { 0xffd745 };
            for p in [star(i), star(i + 1), vec3(0., 0., side * 0.158)] {
                mesh.vertices
                    .push(Vertex::new2(p, Vec2::ZERO, Color::from_hex(color)));
            }
            mesh.indices.extend([base, base + 1, base + 2]);
        }
    }
    for vertex in &mut mesh.vertices {
        vertex.position *= 0.8;
    }
    mesh
}

fn with_spokes(mut wheel: Mesh) -> Mesh {
    for i in 0..6 {
        let a = i as f32 * TAU / 6.;
        let radial = vec3(a.cos(), a.sin(), 0.);
        let tangent = vec3(-a.sin(), a.cos(), 0.);
        let hub = Vec3::Z * 0.166 + radial * 0.065;
        let rim = Vec3::Z * 0.163 + radial * 0.225 + tangent * 0.018;
        let base = wheel.vertices.len() as u16;
        for p in [
            hub - tangent * 0.032,
            hub + tangent * 0.032,
            rim + tangent * 0.014,
            rim - tangent * 0.014,
        ] {
            wheel
                .vertices
                .push(Vertex::new2(p, Vec2::ZERO, Color::from_hex(0xc7c4c6)));
        }
        wheel.indices.extend([0, 1, 2, 0, 2, 3].map(|n| base + n));
    }
    wheel
}

impl Models {
    pub fn new() -> Self {
        Self {
            coin: coin(),
            tire: with_spokes(lathe(
                24,
                &[
                    (0., -0.15, 0),
                    (0.32, -0.15, 0x16151b),
                    (0.37, -0.12, 0x252431),
                    (0.37, 0.12, 0x101019),
                    (0.32, 0.15, 0x2a2930),
                    (0.25, 0.15, 0x14141b),
                    (0.22, 0.16, 0xc2c0bb),
                    (0.08, 0.16, 0x393b46),
                    (0., 0.17, 0x989ba2),
                ],
            )),
            exhaust: lathe(
                16,
                &[
                    (0.077, 0., 0),
                    (0.077, 0.105, 0x504d54),
                    (0.062, 0.11, 0xe5d6c4),
                    (0., 0.105, 0x0a0911),
                ],
            ),
            lights: [false, true].map(|on| {
                lathe(
                    24,
                    &[
                        (0.135, 0., 0),
                        (0.123, 0.025, 0x651024),
                        (0.104, 0.03, if on { 0xffdd94 } else { 0xff5335 }),
                        (0.08, 0.03, if on { 0xff533a } else { 0xfc1822 }),
                        (0., 0.026, if on { 0xfc2a18 } else { 0x610f20 }),
                    ],
                )
            }),
            drum: lathe(
                16,
                &[
                    (0.43, 0., 0),
                    (0.43, 0.12, 0x211f2a),
                    (0.37, 0.15, 0x37323b),
                    (0.36, 0.37, 0xf35310),
                    (0.35, 0.56, 0xfff5de),
                    (0.34, 0.76, 0xf3550b),
                    (0.33, 0.95, 0xfff5de),
                    (0.32, 1.15, 0xf35310),
                    (0., 1.15, 0xff8637),
                ],
            ),
        }
    }
}

pub fn place(mesh: &Mesh, position: Vec3, rotation: Quat) {
    let pose = Mat4::from_rotation_translation(rotation, position);
    // Access the render thread's matrix stack only for each push/pop.
    unsafe {
        get_internal_gl().quad_gl.push_model_matrix(pose);
    }
    draw_mesh(mesh);
    unsafe {
        get_internal_gl().quad_gl.pop_model_matrix();
    }
}
