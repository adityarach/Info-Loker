//! Konversi `osm_baker::model::MeshData` menjadi `bevy::prelude::Mesh` dengan **world-space UVs**
//! agar tekstur PBR (aspal, fasad ruko, jendela, genteng) tampil tajam & proporsional tanpa melar!

use bevy::asset::RenderAssetUsages;
use bevy::prelude::Mesh;
use bevy::render::render_resource::PrimitiveTopology;
use osm_baker::model::MeshData;

/// `uv_scale_m` = ukuran satu pengulangan tekstur dalam meter (mis. 6.0m untuk 2 lantai ruko, 5.0m untuk aspal).
pub fn to_bevy_textured_mesh(data: &MeshData, uv_scale_m: f32) -> Option<Mesh> {
    if data.indices.len() < 3 {
        return None;
    }
    let scale = uv_scale_m.max(0.5);
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(data.indices.len());
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(data.indices.len());

    for tri in data.indices.as_chunks::<3>().0 {
        let p0 = data.positions.get(tri[0] as usize).copied()?;
        let p1 = data.positions.get(tri[1] as usize).copied()?;
        let p2 = data.positions.get(tri[2] as usize).copied()?;

        // Proyeksi box/triplanar sederhana berbasis normal segitiga
        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let nx = (e1[1] * e2[2] - e1[2] * e2[1]).abs();
        let ny = (e1[2] * e2[0] - e1[0] * e2[2]).abs();
        let nz = (e1[0] * e2[1] - e1[1] * e2[0]).abs();

        for p in [p0, p1, p2] {
            positions.push(p);
            let uv = if ny >= nx && ny >= nz {
                [p[0] / scale, p[2] / scale]
            } else if nx >= nz {
                [p[2] / scale, -p[1] / scale]
            } else {
                [p[0] / scale, -p[1] / scale]
            };
            uvs.push(uv);
        }
    }

    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_computed_flat_normals();

    Some(mesh)
}
