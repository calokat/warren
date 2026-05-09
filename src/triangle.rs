use std::ops::Mul;

use glam::{Mat4, Vec2, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub a: Vec3,
    pub b: Vec3,
    pub c: Vec3,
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
            a: (rhs * self.a.extend(1.0)).truncate(),
            b: (rhs * self.b.extend(1.0)).truncate(),
            c: (rhs * self.c.extend(1.0)).truncate(),
        }
    }
}

impl Triangle {
    pub fn project(self, proj_mat: Mat4) -> Triangle {
        let a_4 = proj_mat * self.a.extend(1.0);
        let b_4 = proj_mat * self.b.extend(1.0);
        let c_4 = proj_mat * self.c.extend(1.0);

        return Triangle {
            a: ((a_4 / a_4.w).truncate() + Vec3::ONE) / 2.0,
            b: ((b_4 / b_4.w).truncate() + Vec3::ONE) / 2.0,
            c: ((c_4 / c_4.w).truncate() + Vec3::ONE) / 2.0,
        };
    }
}
