//! Pipeline OpenStreetMap -> anonimisasi -> kolase -> mesh 3D low-poly -> chunk & validasi.
//! Lihat docs/05-Map-OSM-Pipeline.md dan docs/08-Legal-Compliance-Satire.md.

pub mod anonymize;
pub mod baker;
pub mod collage;
pub mod model;
pub mod partition;
#[cfg(feature = "pbf")]
pub mod pbf;
pub mod project;
pub mod validate;
