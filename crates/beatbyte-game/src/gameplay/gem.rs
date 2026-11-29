//! The note's body: a bevelled button in a metal collar (plan
//! `docs/plans/aaa-look.md`, stage 3).
//!
//! Until 0.20.2 a gem was two flat cylinders, a coloured one on a
//! black one. A cylinder has one edge and no flank the light can
//! catch, so a note read as a sticker on the board. Here both parts
//! are turned on a lathe from a profile: the cap has a flat top (the
//! strum ring and the white centre lie on it) and a two-step bevel
//! down to its wall, and the collar is a ring with a sloped outer
//! flank the key light runs along.
//!
//! The meshes carry position, normal and uv and nothing else: the
//! layout every other mesh on the neck has, so no new pipeline is
//! compiled when the first note appears.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// How many steps a lathe takes round the axis. A gem near the hit
/// line is about 90 pixels wide; 40 steps keep its outline round.
pub const LATHE_STEPS: u32 = 40;

/// The share of a cap's radius that is its flat top. Everything a
/// player reads on the face — the strum ring (to 0.44) and the
/// hammer-on's white cap (to 0.68) — lies inside it.
pub const CAP_FLAT: f32 = 0.74;

/// The cap's profile, from the edge of its flat top outward and down:
/// `(radius, height)` pairs for a cap of radius `radius` whose top is
/// at `+half` and whose foot is at `-half`. Pure — pinned.
#[must_use]
pub fn cap_profile(radius: f32, half: f32) -> Vec<[f32; 2]> {
    let depth = 2.0 * half;
    vec![
        [radius * CAP_FLAT, half],
        // The shallow facet: the one that catches the light.
        [radius * 0.92, half - depth * 0.30],
        // The steep facet into the wall.
        [radius, half - depth * 0.68],
        [radius, -half],
    ]
}

/// The collar's profile: a flat lip that reaches under the cap's
/// bevel, then a sloped flank out to `outer`, then a short wall.
/// Pure — pinned.
#[must_use]
pub fn collar_profile(cap_radius: f32, outer: f32, half: f32) -> Vec<[f32; 2]> {
    let lip = cap_radius + (outer - cap_radius) * 0.35;
    vec![
        [cap_radius * 0.97, half],
        [lip, half],
        [outer, -half * 0.25],
        [outer, -half],
    ]
}

/// Turn `profile` round the Y axis. Every segment of the profile gets
/// its own two rings with the segment's own normal, so a facet is a
/// facet and not a smoothed bulge. With `capped` the first point's
/// ring is closed by a flat disc facing up.
///
/// UVs are the mesh seen from above, the widest ring touching the
/// tile's edge — what a cylinder's top face has, so the gem's face
/// texture lies on the cap as it did on the cylinder.
#[must_use]
pub fn lathe(profile: &[[f32; 2]], capped: bool, steps: u32) -> Mesh {
    let widest = profile.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let around = |step: u32| {
        let angle = core::f32::consts::TAU * step as f32 / steps as f32;
        (angle.cos(), angle.sin())
    };
    if capped {
        let [radius, height] = profile[0];
        positions.push([0.0, height, 0.0]);
        normals.push([0.0, 1.0, 0.0]);
        for step in 0..steps {
            let (c, s) = around(step);
            positions.push([radius * c, height, radius * s]);
            normals.push([0.0, 1.0, 0.0]);
        }
        for step in 0..steps {
            // Seen from above (+Y toward the eye, +X right, +Z down)
            // the ring runs clockwise, so centre → next → this is the
            // counter-clockwise, front-facing order.
            indices.extend([0, 1 + (step + 1) % steps, 1 + step]);
        }
    }
    for pair in profile.windows(2) {
        let ([r0, y0], [r1, y1]) = (pair[0], pair[1]);
        // The segment runs (dr, dy) in the profile's plane; its
        // outward normal is that turned a quarter: (-dy, dr).
        let (dr, dy) = (r1 - r0, y1 - y0);
        let length = (dr * dr + dy * dy).sqrt();
        if length <= f32::EPSILON {
            continue;
        }
        let (nr, ny) = (-dy / length, dr / length);
        let base = positions.len() as u32;
        for step in 0..steps {
            let (c, s) = around(step);
            positions.push([r0 * c, y0, r0 * s]);
            normals.push([nr * c, ny, nr * s]);
            positions.push([r1 * c, y1, r1 * s]);
            normals.push([nr * c, ny, nr * s]);
        }
        for step in 0..steps {
            let next = (step + 1) % steps;
            let (a, b) = (base + 2 * step, base + 2 * step + 1);
            let (c, d) = (base + 2 * next, base + 2 * next + 1);
            indices.extend([a, c, b, b, c, d]);
        }
    }
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [0.5 + p[0] / (2.0 * widest), 0.5 + p[2] / (2.0 * widest)])
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// A note's cap: radius `radius`, `height` tall, centred on its own
/// middle like the cylinder it replaces.
#[must_use]
pub fn cap_mesh(radius: f32, height: f32) -> Mesh {
    lathe(&cap_profile(radius, height / 2.0), true, LATHE_STEPS)
}

/// A note's collar round a cap of `cap_radius`, out to `outer`.
#[must_use]
pub fn collar_mesh(cap_radius: f32, outer: f32, height: f32) -> Mesh {
    lathe(
        &collar_profile(cap_radius, outer, height / 2.0),
        false,
        LATHE_STEPS,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn floats3(mesh: &Mesh, attribute: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        match mesh.attribute(attribute) {
            Some(VertexAttributeValues::Float32x3(values)) => {
                values.iter().map(|v| Vec3::from_array(*v)).collect()
            }
            _ => panic!("the mesh lacks a three-float attribute"),
        }
    }

    fn triangles(mesh: &Mesh) -> Vec<[usize; 3]> {
        match mesh.indices() {
            Some(Indices::U32(indices)) => indices
                .chunks(3)
                .map(|t| [t[0] as usize, t[1] as usize, t[2] as usize])
                .collect(),
            _ => panic!("the mesh is not indexed"),
        }
    }

    /// The winding is what decides which side is drawn. Every
    /// triangle's own normal must point the way its vertices' normals
    /// do, or the facet is culled and the gem has a hole.
    #[test]
    fn every_facet_faces_the_way_its_normals_say() {
        for mesh in [cap_mesh(0.17, 0.055), collar_mesh(0.17, 0.19, 0.042)] {
            let positions = floats3(&mesh, Mesh::ATTRIBUTE_POSITION);
            let normals = floats3(&mesh, Mesh::ATTRIBUTE_NORMAL);
            let triangles = triangles(&mesh);
            assert!(!triangles.is_empty());
            for [a, b, c] in triangles {
                let face = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
                assert!(face.length() > 0.0, "a degenerate triangle");
                assert!(
                    face.normalize().dot(normals[a]) > 0.9,
                    "triangle {a},{b},{c} is wound against its normal"
                );
            }
            for normal in normals {
                assert!((normal.length() - 1.0).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn the_cap_fills_the_cylinder_it_replaces() {
        let (radius, height) = (0.17f32, 0.055f32);
        let positions = floats3(&cap_mesh(radius, height), Mesh::ATTRIBUTE_POSITION);
        let top = positions.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        let foot = positions.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        let reach = positions
            .iter()
            .map(|p| p.xz().length())
            .fold(f32::MIN, f32::max);
        assert!((top - height / 2.0).abs() < 1e-6);
        assert!((foot + height / 2.0).abs() < 1e-6);
        assert!((reach - radius).abs() < 1e-5);
    }

    /// The marks a player reads lie on the flat top: the strum ring
    /// ends at 0.44 of the radius, the hammer-on's cap at 0.68.
    #[test]
    fn the_flat_top_holds_every_mark_on_the_face() {
        let gem = 0.17;
        let (_, ring_outer) = super::super::stage3d::face_ring_radii(gem);
        let hopo_cap = super::super::stage3d::centre_radius(gem, true);
        assert!(ring_outer < gem * CAP_FLAT);
        assert!(hopo_cap < gem * CAP_FLAT);
    }

    #[test]
    fn the_profiles_only_ever_run_outward_and_down() {
        for profile in [cap_profile(0.17, 0.0275), collar_profile(0.17, 0.19, 0.021)] {
            for pair in profile.windows(2) {
                assert!(pair[1][0] >= pair[0][0], "a profile turns inward");
                assert!(pair[1][1] <= pair[0][1], "a profile climbs");
            }
        }
        // The collar's lip starts inside the cap's wall, so no gap
        // shows the board between cap and collar.
        assert!(collar_profile(0.17, 0.19, 0.021)[0][0] < 0.17);
    }

    /// Position, normal, uv — the layout the rest of the neck has. A
    /// fourth attribute compiles a pipeline on the first note's frame.
    #[test]
    fn the_meshes_carry_the_necks_vertex_layout_and_nothing_more() {
        for mesh in [cap_mesh(0.17, 0.055), collar_mesh(0.17, 0.19, 0.042)] {
            let mut names: Vec<_> = mesh.attributes().map(|(a, _)| a.name).collect();
            names.sort_unstable();
            assert_eq!(names, ["Vertex_Normal", "Vertex_Position", "Vertex_Uv"]);
        }
    }

    #[test]
    fn the_uvs_stay_on_the_tile() {
        for mesh in [cap_mesh(0.17, 0.055), collar_mesh(0.17, 0.19, 0.042)] {
            let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("no uvs");
            };
            for [u, v] in uvs {
                assert!((0.0..=1.0).contains(u) && (0.0..=1.0).contains(v));
            }
        }
    }
}
