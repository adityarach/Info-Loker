//! Minigame shift interaktif cepat (3 ronde timing bar) per jenis pekerjaan.
//! Sesuai PRD FR-030–033 (bisa diselesaikan < 1 menit atau dilewati via auto-resolve).

pub struct ShiftMinigame {
    pub title: String,
    pub prompt: String,
    pub round: u8,
    pub total_rounds: u8,
    pub hits: u8,
    pub cursor: f32,
    pub dir: f32,
    pub speed: f32,
    pub zone_center: f32,
    pub zone_half: f32,
    pub last_feedback: String,
}

impl ShiftMinigame {
    pub fn for_job(job_id: &str, job_name: &str) -> Self {
        let (title, prompt, speed, zone_half) = match job_id {
            "tukang_parkir" | "juru_parkir_resmi" => (
                "Shift Parkir Simpang",
                "Tekan [SPACE] pas di zona hijau: \"Kiri... kiri... PRIIIT!\"",
                1.05,
                0.15,
            ),
            "kenek_angkot" | "supir_angkot" | "supir_travel" => (
                "Shift Ngetem & Rute",
                "Tekan [SPACE] saat lampu hijau untuk angkut penumpang & kejar setoran!",
                1.25,
                0.13,
            ),
            "supir_ambulans" => (
                "Shift Sirene Darurat",
                "Tekan [SPACE] tepat waktu untuk menembus persimpangan macet!",
                1.45,
                0.12,
            ),
            "supir_truk_tambang" | "operator_alat_berat" => (
                "Shift Muatan Bumi Rata",
                "Tekan [SPACE] untuk menjaga keseimbangan tonase di jalur tanah!",
                1.35,
                0.12,
            ),
            _ => (
                "Shift Kerja Harian",
                "Tekan [SPACE] tepat di zona hijau untuk performa terbaik!",
                1.30,
                0.13,
            ),
        };
        Self {
            title: format!("{title} — {job_name}"),
            prompt: prompt.into(),
            round: 1,
            total_rounds: 3,
            hits: 0,
            cursor: 0.05,
            dir: 1.0,
            speed,
            zone_center: 0.55,
            zone_half,
            last_feedback: "Fokus!".into(),
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.cursor += self.dir * self.speed * dt;
        if self.cursor >= 1.0 {
            self.cursor = 1.0;
            self.dir = -1.0;
        } else if self.cursor <= 0.0 {
            self.cursor = 0.0;
            self.dir = 1.0;
        }
    }

    /// Catat tekan [SPACE]. Mengembalikan `Some(multiplier)` jika seluruh ronde selesai.
    pub fn press(&mut self) -> Option<f32> {
        let dist = (self.cursor - self.zone_center).abs();
        if dist <= self.zone_half {
            self.hits += 1;
            self.last_feedback = "TEPAT! Mantap banget!".into();
        } else if dist <= self.zone_half * 1.8 {
            self.last_feedback = "Lumayan, agak mepet!".into();
        } else {
            self.last_feedback = "Meleset! Kena klakson warga.".into();
        }

        if self.round >= self.total_rounds {
            let mult = match self.hits {
                3 => 1.45,
                2 => 1.20,
                1 => 0.95,
                _ => 0.70,
            };
            return Some(mult);
        }
        self.round += 1;
        // Geser zona target biar ronde berikutnya tetap seru
        self.zone_center = match self.round {
            2 => 0.35,
            _ => 0.70,
        };
        self.speed *= 1.12;
        None
    }

    pub fn bar_ascii(&self) -> String {
        const WIDTH: usize = 32;
        let mut s = String::with_capacity(WIDTH + 2);
        s.push('[');
        let cur_idx = (self.cursor * (WIDTH - 1) as f32).round() as usize;
        for i in 0..WIDTH {
            let pos = i as f32 / (WIDTH - 1) as f32;
            let in_zone = (pos - self.zone_center).abs() <= self.zone_half;
            if i == cur_idx {
                s.push('O');
            } else if in_zone {
                s.push('#');
            } else {
                s.push('-');
            }
        }
        s.push(']');
        s
    }
}
