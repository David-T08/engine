use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

use crate::mesh::Mesh;

#[derive(Default)]
struct MeshBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl MeshBuilder {
    fn vertex(&mut self, position: Vec3, normal: Vec3, uv: Vec2) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push(position.to_array());
        self.normals.push(normal.to_array());
        self.uvs.push(uv.to_array());
        index
    }

    fn triangle(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend([a, b, c]);
    }

    fn face(&mut self, center: Vec3, right: Vec3, up: Vec3, normal: Vec3) {
        let bottom_left = self.vertex(center - right - up, normal, Vec2::new(0.0, 1.0));
        let bottom_right = self.vertex(center + right - up, normal, Vec2::new(1.0, 1.0));
        let top_right = self.vertex(center + right + up, normal, Vec2::new(1.0, 0.0));
        let top_left = self.vertex(center - right + up, normal, Vec2::new(0.0, 0.0));

        self.triangle(bottom_left, bottom_right, top_right);
        self.triangle(bottom_left, top_right, top_left);
    }

    fn cap(&mut self, radius: f32, y: f32, segments: u32, normal: Vec3) {
        let center = self.vertex(Vec3::new(0.0, y, 0.0), normal, Vec2::splat(0.5));
        let first = center + 1;

        for j in 0..=segments {
            let theta = j as f32 / segments as f32 * TAU;
            let (sin, cos) = theta.sin_cos();
            let position = Vec3::new(sin * radius, y, cos * radius);
            let uv = Vec2::new(0.5 + 0.5 * sin, 0.5 + 0.5 * cos * normal.y);
            self.vertex(position, normal, uv);
        }

        for j in 0..segments {
            let a = first + j;
            let b = a + 1;
            if normal.y > 0.0 {
                self.triangle(center, a, b);
            } else {
                self.triangle(center, b, a);
            }
        }
    }

    fn build(self) -> Mesh {
        Mesh {
            positions: self.positions,
            normals: self.normals,
            uvs: self.uvs,
            indices: self.indices,
            material: None,
        }
    }
}

impl Mesh {
    pub fn cube(size: f32) -> Self {
        let half = size / 2.0;
        let faces = [
            (Vec3::Z, Vec3::X, Vec3::Y),
            (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
            (Vec3::X, Vec3::NEG_Z, Vec3::Y),
            (Vec3::NEG_X, Vec3::Z, Vec3::Y),
            (Vec3::Y, Vec3::X, Vec3::NEG_Z),
            (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        ];

        let mut builder = MeshBuilder::default();
        for (normal, right, up) in faces {
            builder.face(normal * half, right * half, up * half, normal);
        }
        builder.build()
    }

    pub fn plane(size: f32) -> Self {
        let half = size / 2.0;
        let mut builder = MeshBuilder::default();
        builder.face(Vec3::ZERO, Vec3::X * half, Vec3::NEG_Z * half, Vec3::Y);
        builder.build()
    }

    pub fn quad(width: f32, height: f32) -> Self {
        let mut builder = MeshBuilder::default();
        builder.face(
            Vec3::ZERO,
            Vec3::X * (width / 2.0),
            Vec3::Y * (height / 2.0),
            Vec3::Z,
        );
        builder.build()
    }

    pub fn uv_sphere(radius: f32, sectors: u32, stacks: u32) -> Self {
        let sectors = sectors.max(3);
        let stacks = stacks.max(2);
        let mut builder = MeshBuilder::default();

        for i in 0..=stacks {
            let v = i as f32 / stacks as f32;
            let phi = v * PI;
            for j in 0..=sectors {
                let u = j as f32 / sectors as f32;
                let theta = u * TAU;
                let normal = Vec3::new(phi.sin() * theta.sin(), phi.cos(), phi.sin() * theta.cos());
                builder.vertex(normal * radius, normal, Vec2::new(u, v));
            }
        }

        let row = sectors + 1;
        for i in 0..stacks {
            for j in 0..sectors {
                let top_left = i * row + j;
                let top_right = top_left + 1;
                let bottom_left = top_left + row;
                let bottom_right = bottom_left + 1;

                if i != stacks - 1 {
                    builder.triangle(bottom_left, bottom_right, top_right);
                }
                if i != 0 {
                    builder.triangle(bottom_left, top_right, top_left);
                }
            }
        }

        builder.build()
    }

    pub fn cylinder(radius: f32, height: f32, segments: u32) -> Self {
        let segments = segments.max(3);
        let half = height / 2.0;
        let mut builder = MeshBuilder::default();

        for j in 0..=segments {
            let u = j as f32 / segments as f32;
            let theta = u * TAU;
            let normal = Vec3::new(theta.sin(), 0.0, theta.cos());
            builder.vertex(normal * radius + Vec3::Y * half, normal, Vec2::new(u, 0.0));
            builder.vertex(normal * radius - Vec3::Y * half, normal, Vec2::new(u, 1.0));
        }

        for j in 0..segments {
            let top_left = j * 2;
            let bottom_left = top_left + 1;
            let top_right = top_left + 2;
            let bottom_right = top_left + 3;

            builder.triangle(bottom_left, bottom_right, top_right);
            builder.triangle(bottom_left, top_right, top_left);
        }

        builder.cap(radius, half, segments, Vec3::Y);
        builder.cap(radius, -half, segments, Vec3::NEG_Y);

        builder.build()
    }
}
