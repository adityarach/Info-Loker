//! Konversi `osm_baker::model::MeshData` menjadi `bevy::prelude::Mesh` dengan **world-space UVs**.
//! Untuk bangunan, segitiga dinding dan atap dipisah otomatis agar dinding mendapat fasad
//! rumah/ruko sementara atap datar mendapat tekstur dak beton/genteng tanpa melar.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::Mesh;
use bevy::render::render_resource::PrimitiveTopology;
use osm_baker::model::MeshData;

pub fn to_bevy_textured_mesh(data: &MeshData, uv_scale_m: f32) -> Option<Mesh> {
    if data.indices.len() < 3 {
        return None;
    }
    let scale = uv_scale_m.max(0.5);
    let mut positions = Vec::with_capacity(data.indices.len());
    let mut uvs = Vec::with_capacity(data.indices.len());

    for tri in data.indices.as_chunks::<3>().0 {
        let p0 = data.positions.get(tri[0] as usize).copied()?;
        let p1 = data.positions.get(tri[1] as usize).copied()?;
        let p2 = data.positions.get(tri[2] as usize).copied()?;
        push_tri_with_box_uv(&mut positions, &mut uvs, p0, p1, p2, scale);
    }
    build_flat_mesh(positions, uvs)
}

/// Pisahkan mesh bangunan menjadi `(dinding, atap)` berdasarkan normal Y segitiga.
pub fn to_bevy_building_meshes(data: &MeshData, uv_scale_m: f32) -> (Option<Mesh>, Option<Mesh>) {
    if data.indices.len() < 3 {
        return (None, None);
    }
    let scale = uv_scale_m.max(0.5);
    let mut wall_pos = Vec::new();
    let mut wall_uv = Vec::new();
    let mut roof_pos = Vec::new();
    let mut roof_uv = Vec::new();

    for tri in data.indices.as_chunks::<3>().0 {
        let (Some(&p0), Some(&p1), Some(&p2)) = (
            data.positions.get(tri[0] as usize),
            data.positions.get(tri[1] as usize),
            data.positions.get(tri[2] as usize),
        ) else {
            continue;
        };
        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let nx = (e1[1] * e2[2] - e1[2] * e2[1]).abs();
        let ny = (e1[2] * e2[0] - e1[0] * e2[2]).abs();
        let nz = (e1[0] * e2[1] - e1[1] * e2[0]).abs();
        if ny > nx && ny > nz {
            push_tri_with_box_uv(&mut roof_pos, &mut roof_uv, p0, p1, p2, scale * 1.4);
        } else {
            push_tri_with_box_uv(&mut wall_pos, &mut wall_uv, p0, p1, p2, scale);
        }
    }

    (
        build_flat_mesh(wall_pos, wall_uv),
        build_flat_mesh(roof_pos, roof_uv),
    )
}

fn push_tri_with_box_uv(
    positions: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    p0: [f32; 3],
    p1: [f32; 3],
    p2: [f32; 3],
    scale: f32,
) {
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

fn build_flat_mesh(positions: Vec<[f32; 3]>, uvs: Vec<[f32; 2]>) -> Option<Mesh> {
    if positions.len() < 3 {
        return None;
    }
    Some(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_computed_flat_normals(),
    )
}
