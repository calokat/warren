use std::ops::Mul;

use glam::{Mat4, Vec2, Vec3};

use crate::Color;

#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub color: Color,
    pub uv: Vec2,
}

impl Mul<Mat4> for Vertex {
    type Output = Vertex;

    fn mul(self, rhs: Mat4) -> Self::Output {
        return Vertex {
            position: (rhs * self.position.extend(1.0)).truncate(),
            normal: rhs.transform_vector3(self.normal).normalize(),
            ..self
        };
    }
}

impl Vertex {
    pub fn project(&self, proj: Mat4) -> Vertex {
        let pos_4d = proj * self.position.extend(1.0);
        let persp_div_pos = pos_4d / pos_4d.w;
        return Vertex {
            position: persp_div_pos.truncate(),
            ..*self
        };
    }

    pub fn lerp(&self, rhs: &Self, t: f32) -> Self {
        Self {
            position: self.position.lerp(rhs.position, t),
            normal: self.normal.slerp(rhs.normal, t),
            color: self.color,
            uv: self.uv.lerp(rhs.uv, t),
        }
    }
}
