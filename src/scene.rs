use std::path::Path;

use glam::Vec3;
use gltf::buffer::Data;

use crate::{Color, triangle::Triangle, vertex::Vertex};

#[derive(Debug)]
pub struct Scene {
    gltf: gltf::Document,
    buffers: Vec<Data>,
}

impl Scene {
    pub fn new(path: &Path) -> Self {
        let (gltf, buffers, _) = gltf::import(path).expect("Invalid path");
        Self { gltf, buffers }
    }

    pub fn triangles(&self) -> Vec<Triangle> {
        let mut triangles: Vec<Triangle> = vec![];
        for mesh in self.gltf.meshes() {
            for prim in mesh.primitives() {
                let reader = prim.reader(|buffer| Some(&self.buffers[buffer.index()]));
                let indices: Vec<u32> = reader
                    .read_indices()
                    .map(|iter| iter.into_u32().collect())
                    .unwrap_or_default();

                let positions: Vec<[f32; 3]> = reader
                    .read_positions()
                    .map(|iter| iter.collect())
                    .unwrap_or_default();

                let normals: Vec<[f32; 3]> = reader
                    .read_normals()
                    .map(|iter| iter.collect())
                    .unwrap_or_default();

                indices.chunks(3).for_each(|chunk| {
                    let (a_pos, b_pos, c_pos) = (
                        Vec3::from_array(positions[chunk[0] as usize]),
                        Vec3::from_array(positions[chunk[1] as usize]),
                        Vec3::from_array(positions[chunk[2] as usize]),
                    );

                    let (a_normal, b_normal, c_normal) = (
                        Vec3::from_array(normals[chunk[0] as usize]),
                        Vec3::from_array(normals[chunk[1] as usize]),
                        Vec3::from_array(normals[chunk[2] as usize]),
                    );
                    let red = Color { r: 255, g: 0, b: 0 };
                    triangles.push(Triangle {
                        a: Vertex {
                            position: a_pos,
                            normal: a_normal,
                            color: red,
                        },
                        b: Vertex {
                            position: b_pos,
                            normal: b_normal,
                            color: red,
                        },
                        c: Vertex {
                            position: c_pos,
                            normal: c_normal,
                            color: red,
                        },
                    });
                });
            }
        }
        return triangles;
    }
}
