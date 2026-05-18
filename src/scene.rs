use std::path::Path;

use glam::{Vec2, Vec3};
use gltf::image::Format;

use crate::{Color, triangle::Triangle, vertex::Vertex};

#[derive(Debug)]
pub struct Scene {
    gltf: gltf::Document,
    buffers: Vec<gltf::buffer::Data>,
    images: Vec<gltf::image::Data>,
}

impl Scene {
    pub fn new(path: &Path) -> Self {
        let (gltf, buffers, images) = gltf::import(path).expect("Invalid path");
        for i in images.iter() {
            println!("{}x{} in format {:?}", i.width, i.height, i.format);
        }
        Self {
            gltf,
            buffers,
            images,
        }
    }

    pub fn triangles(&self) -> Vec<Triangle> {
        let mut triangles: Vec<Triangle> = vec![];
        for mesh in self.gltf.meshes() {
            for prim in mesh.primitives() {
                if let Some(tex) = prim.material().pbr_metallic_roughness().base_color_texture() {
                    println!("Base color image index: {}", tex.texture().source().index());
                }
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

                let uvs: Vec<[f32; 2]> = reader
                    .read_tex_coords(0)
                    .map(|iter| iter.into_f32().collect())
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

                    let (a_uv, b_uv, c_uv) = (
                        Vec2::from_array(uvs[chunk[0] as usize]),
                        Vec2::from_array(uvs[chunk[1] as usize]),
                        Vec2::from_array(uvs[chunk[2] as usize]),
                    );
                    let red = Color { r: 255, g: 0, b: 0 };
                    triangles.push(Triangle {
                        a: Vertex {
                            position: a_pos,
                            normal: a_normal,
                            color: red,
                            uv: a_uv,
                        },
                        b: Vertex {
                            position: b_pos,
                            normal: b_normal,
                            color: red,
                            uv: b_uv,
                        },
                        c: Vertex {
                            position: c_pos,
                            normal: c_normal,
                            color: red,
                            uv: c_uv,
                        },
                    });
                });
            }
        }
        return triangles;
    }

    pub fn sample_image(&self, coords: Vec2, image_index: usize) -> Color {
        let img = &self.images[image_index];
        match img.format {
            Format::R16G16B16 => {
                let pixel_x = (coords.x * img.width as f32) as u32;
                let pixel_y = (coords.y * img.height as f32) as u32;
                let buf_index = ((pixel_y * img.width + pixel_x) * 6) as usize;
                let r = u16::from_le_bytes([img.pixels[buf_index], img.pixels[buf_index + 1]]);
                let g = u16::from_le_bytes([img.pixels[buf_index + 2], img.pixels[buf_index + 3]]);
                let b = u16::from_le_bytes([img.pixels[buf_index + 4], img.pixels[buf_index + 5]]);
                return Color {
                    r: (r >> 8) as u32,
                    g: (g >> 8) as u32,
                    b: (b >> 8) as u32,
                };
            }
            Format::R8G8B8 => {
                let pixel_x = (coords.x.fract() * img.width as f32) as u32;
                let pixel_y = (coords.y.fract() * img.height as f32) as u32;
                let buf_index = ((pixel_y * img.width + pixel_x) * 3) as usize;
                let r = img.pixels[buf_index];
                let g = img.pixels[buf_index + 1];
                let b = img.pixels[buf_index + 2];
                return Color {
                    r: r as u32,
                    g: g as u32,
                    b: b as u32,
                };
            }
            _ => unimplemented!("We need more colors"),
        };
    }
}
