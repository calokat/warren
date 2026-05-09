use std::path::Path;

use glam::Vec3;
use gltf::buffer::Data;

use crate::triangle::Triangle;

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

                indices.chunks(3).for_each(|chunk| {
                    triangles.push(Triangle {
                        a: Vec3::from_array(positions[chunk[0] as usize]),
                        b: Vec3::from_array(positions[chunk[1] as usize]),
                        c: Vec3::from_array(positions[chunk[2] as usize]),
                    });
                });
                // let reader = prim.reader(|buffer| Some(&self.buffers[buffer.index()]));
                // if let Some(idx) = reader.read_indices() {
                //     idx.into_u32();
                // }
                // while let (
                //     Some(a),
                //     Some(_),
                //     Some(_),
                //     Some(b),
                //     Some(_),
                //     Some(_),
                //     Some(c),
                //     Some(_),
                //     Some(_),
                // ) = (
                //     iter.next(),
                //     iter.next(),
                //     iter.next(),
                //     iter.next(),
                //     iter.next(),
                //     iter.next(),
                //     iter.next(),
                //     iter.next(),
                //     iter.next(),
                // ) {
                //     triangles.push(Triangle {
                //         a: Vec3::from_array(a),
                //         b: Vec3::from_array(b),
                //         c: Vec3::from_array(c),
                //     });
                // }
            }
        }
        return triangles;
    }
}
