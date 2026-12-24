//! Konten vertical slice INFO LOKER yang tertanam (embedded JSON) + validasi ketat.
//! Seluruh nama tempat, instansi, dan entitas di `data/` adalah 100% fiktif (docs/08).

use il_core::content::ContentError;
use il_core::{Content, ContentData};

const JOBS_JSON: &str = include_str!("../data/jobs.json");
const BACKGROUNDS_JSON: &str = include_str!("../data/backgrounds.json");
const ENDINGS_JSON: &str = include_str!("../data/endings.json");
const EVENTS_JSON: &str = include_str!("../data/events.json");

pub fn load_vertical_slice() -> Result<Content, Vec<ContentError>> {
    let data = ContentData {
        jobs: serde_json::from_str(JOBS_JSON).expect("jobs.json valid JSON"),
        backgrounds: serde_json::from_str(BACKGROUNDS_JSON).expect("backgrounds.json valid JSON"),
        endings: serde_json::from_str(ENDINGS_JSON).expect("endings.json valid JSON"),
        events: serde_json::from_str(EVENTS_JSON).expect("events.json valid JSON"),
    };
    Content::from_data(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Daftar nama nyata yang dilarang muncul di data game (penjaga dasar docs/08).
    const FORBIDDEN_REAL_NAMES: &[&str] = &[
        "jakarta",
        "surabaya",
        "bandung",
        "kalimantan",
        "sulawesi",
        "sumatra",
        "bali",
        "jawa",
        "papua",
        "kpk",
        "bpjs",
        "satpol pp",
        "pertamina",
        "freeport",
        "gojek",
        "grab",
        "ojek online",
        "bca",
        "bri",
        "mandiri",
        "indomaret",
        "alfamart",
    ];

    #[test]
    fn vertical_slice_content_is_valid() {
        let content = load_vertical_slice().expect("konten vertical slice harus valid");
        assert!(content.jobs().len() >= 8);
        assert!(content.backgrounds().len() >= 3);
        assert!(content.events().len() >= 20);
        assert!(content.endings().len() >= 10);
    }

    #[test]
    fn vertical_slice_has_no_forbidden_real_names() {
        for (name, raw) in [
            ("jobs.json", JOBS_JSON),
            ("backgrounds.json", BACKGROUNDS_JSON),
            ("endings.json", ENDINGS_JSON),
            ("events.json", EVENTS_JSON),
        ] {
            let low = raw.to_lowercase();
            for bad in FORBIDDEN_REAL_NAMES {
                // Batas kata sederhana untuk menghindari kecocokan parsial yang keliru (mis. "bri" di "pabrik").
                for token in low.split(|c: char| !c.is_alphanumeric()) {
                    if *bad == token {
                        panic!("nama nyata terlarang '{bad}' ditemukan di {name}");
                    }
                }
                if bad.contains(' ') && low.contains(bad) {
                    panic!("frasa nyata terlarang '{bad}' ditemukan di {name}");
                }
            }
        }
    }
}
