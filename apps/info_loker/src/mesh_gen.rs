//! Konversi `osm_baker::model::MeshData` menjadi `bevy::prelude::Mesh` low-poly flat-shaded.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::Mesh;
use bevy::render::render_resource::PrimitiveTopology;
use osm_baker::model::MeshData;

/// Bangun mesh flat-shaded dengan vertex duplikat per segitiga (aman untuk `with_computed_flat_normals()`).
pub fn to_bevy_flat_mesh(data: &MeshData) -> Option<Mesh> {
    if data.indices.len() < 3 {
        return None;
    }
    let mut unindexed_pos: Vec<[f32; 3]> = Vec::with_capacity(data.indices.len());
    for &idx in &data.indices {
        let p = data.positions.get(idx as usize).copied()?;
        unindexed_pos.push(p);
    }
    let uvs = vec![[0.0_f32, 0.0_f32]; unindexed_pos.len()];

    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, unindexed_pos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_computed_flat_normals();

    Some(mesh)
}
