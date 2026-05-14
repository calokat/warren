use std::ops::Mul;

use glam::{Mat4, Vec2};

use crate::{Color, vertex::Vertex};

#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub a: Vertex,
    pub b: Vertex,
    pub c: Vertex,
}

#[derive(Clone, Copy, Debug)]
pub struct Triangle2D {
    pub a: Vec2,
    pub b: Vec2,
    pub c: Vec2,
}

impl Mul<Mat4> for Triangle {
    type Output = Triangle;

    fn mul(self, rhs: Mat4) -> Self::Output {
        Triangle {
            a: self.a * rhs,
            b: self.b * rhs,
            c: self.c * rhs,
        }
    }
}

impl Triangle {
    pub fn project(&self, proj_mat: Mat4) -> Triangle {
        return Triangle {
            a: self.a.project(proj_mat),
            b: self.b.project(proj_mat),
            c: self.c.project(proj_mat),
        };
    }

    pub fn sample(&self, alpha: f32, beta: f32, gamma: f32) -> Vertex {
        return Vertex {
            position: self.a.position * alpha + self.b.position * beta + self.c.position * gamma,
            normal: (self.a.normal * alpha + self.b.normal * beta + self.c.normal * gamma)
                .normalize(),
            color: Color { r: 255, g: 0, b: 0 },
            // uv: self.a.uv * alpha + self.b.uv * beta + self.c.uv * gamma,
            uv: self.a.uv,
        };
    }
}
