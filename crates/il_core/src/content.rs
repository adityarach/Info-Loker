//! Loader & validator konten data-driven (karier, background, event, ending).
//! Menjamin tidak ada referensi yatim/buntu sebelum simulasi dijalankan.

use crate::model::{Background, Effect, EndingDef, Event, JobNode};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ContentData {
    pub jobs: Vec<JobNode>,
    pub backgrounds: Vec<Background>,
    pub events: Vec<Event>,
    pub endings: Vec<EndingDef>,
}

#[derive(Clone, Debug)]
pub struct Content {
    pub data: ContentData,
    job_idx: HashMap<String, usize>,
    bg_idx: HashMap<String, usize>,
    event_idx: HashMap<String, usize>,
    ending_idx: HashMap<String, usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentError {
    DuplicateId {
        kind: &'static str,
        id: String,
    },
    MissingRef {
        kind: &'static str,
        from: String,
        target: String,
    },
    InvalidValue {
        id: String,
        detail: String,
    },
    Empty {
        kind: &'static str,
    },
}

impl std::fmt::Display for ContentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ContentError::DuplicateId { kind, id } => write!(f, "ID duplikat ({kind}): {id}"),
            ContentError::MissingRef { kind, from, target } => {
                write!(f, "Referensi {kind} hilang dari '{from}' -> '{target}'")
            }
            ContentError::InvalidValue { id, detail } => {
                write!(f, "Nilai tidak valid pada '{id}': {detail}")
            }
            ContentError::Empty { kind } => write!(f, "Daftar {kind} kosong"),
        }
    }
}

impl std::error::Error for ContentError {}

impl Content {
    pub fn from_data(data: ContentData) -> Result<Self, Vec<ContentError>> {
        let mut errors = Vec::new();
        if data.jobs.is_empty() {
            errors.push(ContentError::Empty { kind: "jobs" });
        }
        if data.backgrounds.is_empty() {
            errors.push(ContentError::Empty {
                kind: "backgrounds",
            });
        }
        if data.endings.is_empty() {
            errors.push(ContentError::Empty { kind: "endings" });
        }

        let job_idx = index_unique("job", &data.jobs, |j| &j.id, &mut errors);
        let bg_idx = index_unique("background", &data.backgrounds, |b| &b.id, &mut errors);
        let event_idx = index_unique("event", &data.events, |e| &e.id, &mut errors);
        let ending_idx = index_unique("ending", &data.endings, |e| &e.id, &mut errors);

        if !data.jobs.is_empty() && !data.jobs.iter().any(|j| j.entry) {
            errors.push(ContentError::InvalidValue {
                id: "jobs".into(),
                detail: "minimal satu pekerjaan harus bertanda entry = true".into(),
            });
        }

        // Validasi job & promosi
        for job in &data.jobs {
            if job.wage < 0 {
                errors.push(ContentError::InvalidValue {
                    id: job.id.clone(),
                    detail: "wage tidak boleh negatif".into(),
                });
            }
            if !(0.0..=1.0).contains(&job.layoff_monthly) {
                errors.push(ContentError::InvalidValue {
                    id: job.id.clone(),
                    detail: "layoff_monthly harus di [0, 1]".into(),
                });
            }
            if !(0.0..=1.0).contains(&job.accident_daily) {
                errors.push(ContentError::InvalidValue {
                    id: job.id.clone(),
                    detail: "accident_daily harus di [0, 1]".into(),
                });
            }
            for p in &job.leads_to {
                if !job_idx.contains_key(&p.job) {
                    errors.push(ContentError::MissingRef {
                        kind: "job",
                        from: job.id.clone(),
                        target: p.job.clone(),
                    });
                }
                if !(0.0..=1.0).contains(&p.chance) {
                    errors.push(ContentError::InvalidValue {
                        id: job.id.clone(),
                        detail: format!("peluang promosi ke '{}' harus di [0, 1]", p.job),
                    });
                }
            }
        }

        // Cek keterjangkauan: setiap job harus dapat dicapai dari job entry atau public
        let mut reachable: HashSet<&str> = data
            .jobs
            .iter()
            .filter(|j| j.entry || j.public)
            .map(|j| j.id.as_str())
            .collect();
        let mut changed = true;
        while changed {
            changed = false;
            for job in &data.jobs {
                if !reachable.contains(job.id.as_str()) {
                    continue;
                }
                for p in &job.leads_to {
                    if job_idx.contains_key(&p.job) && reachable.insert(p.job.as_str()) {
                        changed = true;
                    }
                }
            }
        }
        for job in &data.jobs {
            if !reachable.contains(job.id.as_str()) {
                errors.push(ContentError::InvalidValue {
                    id: job.id.clone(),
                    detail: "pekerjaan tidak dapat dicapai dari entry/public".into(),
                });
            }
        }

        // Validasi event & referensi efek
        for ev in &data.events {
            if ev.choices.is_empty() {
                errors.push(ContentError::InvalidValue {
                    id: ev.id.clone(),
                    detail: "event harus memiliki minimal 1 pilihan".into(),
                });
            }
            for jid in &ev.when.jobs {
                if !job_idx.contains_key(jid) {
                    errors.push(ContentError::MissingRef {
                        kind: "job",
                        from: ev.id.clone(),
                        target: jid.clone(),
                    });
                }
            }
            for ch in &ev.choices {
                for eff in ch.effects.iter().chain(ch.on_fail.iter()) {
                    match eff {
                        Effect::SetJob { job } if !job_idx.contains_key(job) => {
                            errors.push(ContentError::MissingRef {
                                kind: "job",
                                from: ev.id.clone(),
                                target: job.clone(),
                            });
                        }
                        Effect::Ending { id } if !ending_idx.contains_key(id) => {
                            errors.push(ContentError::MissingRef {
                                kind: "ending",
                                from: ev.id.clone(),
                                target: id.clone(),
                            });
                        }
                        Effect::Schedule { event, prob, .. } => {
                            if !event_idx.contains_key(event) {
                                errors.push(ContentError::MissingRef {
                                    kind: "event",
                                    from: ev.id.clone(),
                                    target: event.clone(),
                                });
                            }
                            if !(0.0..=1.0).contains(prob) {
                                errors.push(ContentError::InvalidValue {
                                    id: ev.id.clone(),
                                    detail: format!(
                                        "probabilitas jadwal '{event}' harus di [0, 1]"
                                    ),
                                });
                            }
                        }
                        _ => {}
                    }
                }
                for sch in &ch.schedule {
                    if !event_idx.contains_key(&sch.event) {
                        errors.push(ContentError::MissingRef {
                            kind: "event",
                            from: ev.id.clone(),
                            target: sch.event.clone(),
                        });
                    }
                    if !(0.0..=1.0).contains(&sch.prob) {
                        errors.push(ContentError::InvalidValue {
                            id: ev.id.clone(),
                            detail: format!("probabilitas jadwal '{}' harus di [0, 1]", sch.event),
                        });
                    }
                }
            }
        }

        if errors.is_empty() {
            Ok(Self {
                data,
                job_idx,
                bg_idx,
                event_idx,
                ending_idx,
            })
        } else {
            Err(errors)
        }
    }

    pub fn job(&self, id: &str) -> Option<&JobNode> {
        self.job_idx.get(id).map(|&i| &self.data.jobs[i])
    }

    pub fn background(&self, id: &str) -> Option<&Background> {
        self.bg_idx.get(id).map(|&i| &self.data.backgrounds[i])
    }

    pub fn event(&self, id: &str) -> Option<&Event> {
        self.event_idx.get(id).map(|&i| &self.data.events[i])
    }

    pub fn ending(&self, id: &str) -> Option<&EndingDef> {
        self.ending_idx.get(id).map(|&i| &self.data.endings[i])
    }

    pub fn entry_job(&self) -> &JobNode {
        self.data
            .jobs
            .iter()
            .find(|j| j.entry)
            .expect("validated: minimal 1 entry job")
    }

    pub fn jobs(&self) -> &[JobNode] {
        &self.data.jobs
    }

    pub fn backgrounds(&self) -> &[Background] {
        &self.data.backgrounds
    }

    pub fn events(&self) -> &[Event] {
        &self.data.events
    }

    pub fn endings(&self) -> &[EndingDef] {
        &self.data.endings
    }
}

fn index_unique<T>(
    kind: &'static str,
    items: &[T],
    key: impl Fn(&T) -> &str,
    errors: &mut Vec<ContentError>,
) -> HashMap<String, usize> {
    let mut map = HashMap::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let id = key(item).to_string();
        match map.entry(id) {
            std::collections::hash_map::Entry::Occupied(e) => {
                errors.push(ContentError::DuplicateId {
                    kind,
                    id: e.key().clone(),
                });
            }
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(i);
            }
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{EndingCategory, Skill};

    fn minimal_valid() -> ContentData {
        ContentData {
            jobs: vec![JobNode {
                id: "parkir".into(),
                nama: "Tukang Parkir".into(),
                track: "transport".into(),
                tier: 0,
                wage: 80_000,
                volatility: 0.2,
                energy: 30,
                stress: 1,
                main_skill: Skill::Fisik,
                public: true,
                layoff_monthly: 0.02,
                accident_daily: 0.002,
                requires: Default::default(),
                leads_to: vec![],
                entry: true,
            }],
            backgrounds: vec![Background {
                id: "perantau".into(),
                nama: "Perantau".into(),
                uang: 500_000,
                utang: 0,
                skills: vec![],
                ijazah: false,
                nama_baik: 50,
                relasi: 10,
                nurani: 20,
            }],
            events: vec![],
            endings: vec![EndingDef {
                id: "pensiun".into(),
                nama: "Pensiun".into(),
                category: EndingCategory::Biasa,
                deskripsi: "Selesai".into(),
            }],
        }
    }

    #[test]
    fn validates_minimal_content() {
        assert!(Content::from_data(minimal_valid()).is_ok());
    }

    #[test]
    fn detects_missing_promotion_target() {
        let mut d = minimal_valid();
        d.jobs[0].leads_to.push(crate::model::Promotion {
            job: "ghaib".into(),
            min_tenure_days: 30,
            requires: Default::default(),
            chance: 0.5,
        });
        let errs = Content::from_data(d).unwrap_err();
        assert!(
            errs.iter()
                .any(|e| matches!(e, ContentError::MissingRef { kind: "job", .. }))
        );
    }

    #[test]
    fn detects_unreachable_job() {
        let mut d = minimal_valid();
        d.jobs.push(JobNode {
            id: "terisolasi".into(),
            nama: "Terisolasi".into(),
            track: "transport".into(),
            tier: 3,
            wage: 500_000,
            volatility: 0.0,
            energy: 25,
            stress: 2,
            main_skill: Skill::Ngomong,
            public: false,
            layoff_monthly: 0.01,
            accident_daily: 0.0,
            requires: Default::default(),
            leads_to: vec![],
            entry: false,
        });
        let errs = Content::from_data(d).unwrap_err();
        assert!(
            errs.iter()
                .any(|e| matches!(e, ContentError::InvalidValue { id, .. } if id == "terisolasi"))
        );
    }
}
