//! Serialisasi save game berversi dan jalur migrasi skema (FR-080).

use crate::sim::RunState;
use serde::{Deserialize, Serialize};

pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveEnvelope {
    pub schema_version: u32,
    pub checksum: u64,
    pub state: RunState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveError {
    Serialization(String),
    UnsupportedVersion(u32),
    ChecksumMismatch,
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::Serialization(e) => write!(f, "gagal baca/tulis save: {e}"),
            SaveError::UnsupportedVersion(v) => write!(f, "versi save tidak didukung: {v}"),
            SaveError::ChecksumMismatch => {
                write!(f, "checksum save tidak cocok (kemungkinan rusak)")
            }
        }
    }
}

impl std::error::Error for SaveError {}

/// Checksum FNV-1a ringan untuk deteksi korupsi file save (bukan anti-cheat).
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

pub fn save_envelope(state: &RunState) -> Result<SaveEnvelope, SaveError> {
    let payload = serde_json::to_vec(state).map_err(|e| SaveError::Serialization(e.to_string()))?;
    Ok(SaveEnvelope {
        schema_version: CURRENT_SCHEMA_VERSION,
        checksum: fnv1a(&payload),
        state: state.clone(),
    })
}

pub fn save_to_json(state: &RunState) -> Result<String, SaveError> {
    serde_json::to_string_pretty(&save_envelope(state)?)
        .map_err(|e| SaveError::Serialization(e.to_string()))
}

pub fn load_from_json(raw: &str) -> Result<RunState, SaveError> {
    let mut env: SaveEnvelope =
        serde_json::from_str(raw).map_err(|e| SaveError::Serialization(e.to_string()))?;
    if env.schema_version > CURRENT_SCHEMA_VERSION {
        return Err(SaveError::UnsupportedVersion(env.schema_version));
    }
    // Verifikasi checksum terhadap payload state
    let payload =
        serde_json::to_vec(&env.state).map_err(|e| SaveError::Serialization(e.to_string()))?;
    if fnv1a(&payload) != env.checksum {
        return Err(SaveError::ChecksumMismatch);
    }
    // Titik migrasi skema masa depan: if env.schema_version < 2 { ... }
    env.state.schema_version = CURRENT_SCHEMA_VERSION;
    Ok(env.state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Background;

    #[test]
    fn roundtrip_and_tamper_detection() {
        let bg = Background {
            id: "p".into(),
            nama: "Perantau".into(),
            uang: 250_000,
            utang: 0,
            skills: vec![],
            ijazah: false,
            nama_baik: 50,
            relasi: 5,
            nurani: 10,
        };
        let state = RunState::new(&bg, "parkir".into());
        let json = save_to_json(&state).unwrap();
        let loaded = load_from_json(&json).unwrap();
        assert_eq!(state, loaded);

        let tampered = json.replace("250000", "99999999");
        assert_eq!(load_from_json(&tampered), Err(SaveError::ChecksumMismatch));
    }
}
