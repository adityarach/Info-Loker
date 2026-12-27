use super::*;
use crate::state::{OUTFIT_ITEMS, OutfitInfo, fmt_rp};

#[derive(Clone, Copy)]
pub(super) struct Item {
    pub key: &'static str,
    pub name: &'static str,
    pub price: i64,
}

impl HeroAppearance {
    pub fn apply_set(&mut self, set: &OutfitInfo) {
        self.top_idx = set.top_idx;
        self.top_color_idx = set.top_color_idx;
        self.bottom_idx = set.bottom_idx;
        self.bottom_color_idx = set.bottom_color_idx;
    }

    pub fn from_session(game: &GameSession) -> Self {
        Self::deserialize(&game.wardrobe.appearance)
            .unwrap_or_else(|| Self::load(&game.storage, game.save_slot))
    }

    pub(super) fn items(&self) -> [Item; 6] {
        let top = if self.female { FEMALE_TOPS } else { MALE_TOPS };
        [
            Item {
                key: ["tee", "polo", "knit", "kawung", "track"][self.top_idx],
                name: top[self.top_idx],
                price: [0, 75_000, 145_000, 185_000, 240_000][self.top_idx],
            },
            Item {
                key: ["cargo", "chino", "shorts", "bermuda", "taper"][self.bottom_idx],
                name: BOTTOMS[self.bottom_idx],
                price: [0, 65_000, 0, 55_000, 110_000][self.bottom_idx],
            },
            Item {
                key: ["sneakers", "boots", "gum"][self.shoes_idx],
                name: SHOES[self.shoes_idx],
                price: [0, 190_000, 135_000][self.shoes_idx],
            },
            Item {
                key: ["none", "cap", "bucket", "peci"][self.hat],
                name: HATS[self.hat],
                price: [0, 45_000, 60_000, 0][self.hat],
            },
            Item {
                key: ["none", "square", "round", "shades"][self.glasses_idx],
                name: GLASSES[self.glasses_idx],
                price: [0, 55_000, 80_000, 120_000][self.glasses_idx],
            },
            Item {
                key: ["none", "stud"][self.ear],
                name: EARS[self.ear],
                price: [0, 95_000][self.ear],
            },
        ]
    }

    fn remove_locked(&mut self, owns: impl Fn(Item) -> bool) {
        for (i, item) in self.items().into_iter().enumerate() {
            if item.price > 0 && !owns(item) {
                match i {
                    0 => self.top_idx = 0,
                    1 => self.bottom_idx = 0,
                    2 => self.shoes_idx = 0,
                    3 => self.hat = 0,
                    4 => self.glasses_idx = 0,
                    _ => self.ear = 0,
                }
            }
        }
    }

    pub fn legacy_items(&self) -> Vec<String> {
        self.items()
            .iter()
            .filter(|i| i.price > 0)
            .map(|i| i.key.to_owned())
            .collect()
    }

    pub fn clear_paid(&mut self) {
        self.remove_locked(|_| false);
    }

    pub(super) fn keep_owned(&mut self, cs: &CreatorState, game: &GameSession) {
        self.remove_locked(|item| owns(item, cs, game));
    }

    pub(super) fn apply_preset(&mut self, index: usize) {
        let (morphs, features, brow) = match index {
            1 => (
                // Tegas: rahang kotak tegas, tulang pipi tajam, alis rendah lurus, proporsi natural
                [0.72, 0.22, 0.30, 0.56, 0.0, 0.36, 0.45, 0.30, 0.16, 0.08],
                [2, 2, 3, 3],
                0,
            ),
            2 => (
                // Lembut: rahang tirus halus, pipi lembut tanpa sudut patah, alis melengkung tinggi, bibir penuh
                [0.04, 0.04, 0.04, 0.20, 0.46, 0.12, 0.10, 0.38, 0.76, 0.72],
                [-3, 3, -3, -2],
                1,
            ),
            3 => (
                // Oval: pipi lebih berisi, pelipis & mulut lebih lebar, hidung sedikit lebih lebar
                [0.42, 0.14, 0.08, 0.10, 0.78, 0.68, 0.28, 0.06, 0.66, 0.44],
                [5, -4, -1, 6],
                1,
            ),
            _ => ([0.0; 10], [0; 4], 0),
        };
        self.morphs = morphs;
        self.shape[4..].copy_from_slice(&features);
        self.brow_idx = brow;
    }
}

pub(super) fn funded(cs: &CreatorState, game: &GameSession) -> bool {
    cs.return_to == CreatorReturn::Playing
        || (cs.return_to == CreatorReturn::Menu && game.has_saved_run)
}

fn owns(item: Item, cs: &CreatorState, game: &GameSession) -> bool {
    if item.price == 0 {
        return true;
    }
    if !funded(cs, game) {
        return false;
    }
    if game.wardrobe.owned.iter().any(|id| id == item.key) {
        return true;
    }
    // SakuOS sets also grant their separates, independent of dye.
    OUTFIT_ITEMS.iter().any(|set| {
        if game.outfit_mask & (1 << set.idx) == 0 {
            return false;
        }
        let mut a = HeroAppearance::default();
        a.apply_set(set);
        a.items()[..2].iter().any(|p| p.key == item.key)
    })
}

pub(super) struct Quote {
    pub lines: [(Item, bool); 6],
    pub total: i64,
}
pub(super) fn quote(ap: &HeroAppearance, cs: &CreatorState, game: &GameSession) -> Quote {
    let lines = ap.items().map(|item| (item, owns(item, cs, game)));
    let total = lines
        .iter()
        .filter(|(_, owned)| !owned)
        .map(|(i, _)| i.price)
        .sum();
    Quote { lines, total }
}

/// One save envelope for the balance, equipment, inventory and achievements.
/// A cancelled preview never changes the career or the starting template.
pub(super) fn checkout(ap: &HeroAppearance, cs: &mut CreatorState, game: &mut GameSession) -> bool {
    let bill = quote(ap, cs, game);
    let career = funded(cs, game);
    if bill.total > 0 {
        if !career {
            cs.message = "Mulai karier dulu atau pilih barang gratis.".into();
            return false;
        }
        if bill.total > game.run.uang {
            cs.message = format!(
                "Kurang Rp{}. Pilih barang lain.",
                fmt_rp(bill.total.saturating_sub(game.run.uang))
            );
            cs.confirming = false;
            return false;
        }
        if !cs.confirming {
            cs.confirming = true;
            cs.message = "Periksa rincian. Enter untuk bayar, Esc untuk kembali.".into();
            return false;
        }
    }
    if !career {
        if !game.debug_mode
            && game
                .storage
                .write_string(
                    &HeroAppearance::storage_key(game.save_slot),
                    &ap.serialize(),
                )
                .is_err()
        {
            cs.message = "Gagal menyimpan profil. Coba lagi.".into();
            return false;
        }
    } else {
        let before = (
            game.run.uang,
            game.wardrobe.clone(),
            game.active_outfit,
            game.achievements.clone(),
            game.achievement_toast.clone(),
        );
        game.run.uang -= bill.total;
        for (item, owned) in bill.lines {
            if !owned {
                game.wardrobe.owned.push(item.key.to_owned());
            }
        }
        game.wardrobe.appearance = ap.serialize();
        game.wardrobe.active_set = OUTFIT_ITEMS.iter().position(|s| {
            game.outfit_mask & (1 << s.idx) != 0
                && ap.top_idx == s.top_idx
                && ap.top_color_idx == s.top_color_idx
                && ap.bottom_idx == s.bottom_idx
                && ap.bottom_color_idx == s.bottom_color_idx
        });
        game.active_outfit = game.wardrobe.active_set.unwrap_or(usize::MAX);
        game.check_achievements();
        game.persist_save();
        if game.save_failed {
            (
                game.run.uang,
                game.wardrobe,
                game.active_outfit,
                game.achievements,
                game.achievement_toast,
            ) = before;
            cs.message = "Simpan gagal. Saldo dikembalikan.".into();
            cs.confirming = false;
            return false;
        }
    }
    game.toast = if bill.total > 0 {
        format!(
            "Belanja Rp{} · Barang tersimpan di lemari.",
            fmt_rp(bill.total)
        )
    } else {
        "Penampilan disimpan.".into()
    };
    cs.original = None;
    cs.confirming = false;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use il_platform::LocalFsStorage;

    fn career(name: &str) -> (GameSession, CreatorState, std::path::PathBuf) {
        let path = std::env::temp_dir().join(format!(
            "il_studio_{}_{}_{}",
            std::process::id(),
            name,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut game = GameSession::with_storage(LocalFsStorage::new(&path), false);
        game.start_new_run();
        let mut cs = CreatorState::default();
        cs.open(CreatorReturn::Playing, &mut game);
        (game, cs, path)
    }
    #[test]
    fn purchase_checks_balance_again_and_persists_only_in_this_career() {
        let (mut game, mut cs, path) = career("cart");
        let mut ap = HeroAppearance {
            female: true,
            hat: 2,
            ear: 1,
            top_idx: 3,
            bottom_idx: 3,
            shoes_idx: 2,
            glasses_idx: 3,
            shape: [1, -5, 10, -10, 5, -4, 3, 2],
            ..default()
        };
        let total = 650_000;
        assert_eq!(quote(&ap, &cs, &game).total, total);
        game.run.uang = total;
        assert!(!checkout(&ap, &mut cs, &mut game));
        assert!(cs.confirming);
        assert_eq!(game.run.uang, total);
        game.run.uang -= 1;
        assert!(!checkout(&ap, &mut cs, &mut game));
        assert!(!cs.confirming);
        assert_eq!(game.run.uang, total - 1);
        assert!(game.wardrobe.owned.is_empty());
        game.run.uang += 1;
        assert!(!checkout(&ap, &mut cs, &mut game));
        assert!(checkout(&ap, &mut cs, &mut game));
        game.continue_saved_run();
        assert_eq!(game.run.uang, 0);
        assert_eq!(HeroAppearance::from_session(&game), ap);
        ap.top_color_idx = 5;
        assert_eq!(quote(&ap, &cs, &game).total, 0);
        assert!(checkout(&ap, &mut cs, &mut game));
        assert_eq!(game.wardrobe.owned.len(), 6);
        game.next_slot();
        game.start_new_run();
        assert_eq!(quote(&ap, &cs, &game).total, total);
        assert_eq!(
            quote(&HeroAppearance::from_session(&game), &cs, &game).total,
            0
        );
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn phone_grants_separates_and_new_profiles_cannot_take_them() {
        let (mut game, mut cs, path) = career("sets");
        game.run.uang = 200_000;
        assert!(game.buy_or_wear_outfit(1));
        game.continue_saved_run();
        let mut ap = HeroAppearance::from_session(&game);
        assert_eq!((ap.top_idx, ap.bottom_idx), (1, 1));
        assert_eq!(quote(&ap, &cs, &game).total, 0);
        cs.open(CreatorReturn::StartRoulette, &mut game);
        assert_eq!(quote(&ap, &cs, &game).total, 140_000);
        assert!(!checkout(&ap, &mut cs, &mut game));
        ap.keep_owned(&cs, &game);
        assert_eq!((ap.top_idx, ap.bottom_idx), (0, 0));
        assert!(checkout(&ap, &mut cs, &mut game));
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn failed_save_rolls_back_paid_items_and_balance() {
        let (mut game, mut cs, path) = career("rollback");
        let ap = HeroAppearance {
            hat: 1,
            ..default()
        };
        game.run.uang = 90_000;
        let before = game.wardrobe.clone();
        let file = path.join("regular_file");
        std::fs::write(&file, b"test").unwrap();
        game.storage = LocalFsStorage::new(file);
        assert!(!checkout(&ap, &mut cs, &mut game));
        assert!(!checkout(&ap, &mut cs, &mut game));
        assert!(game.save_failed);
        assert_eq!(game.run.uang, 90_000);
        assert_eq!(game.wardrobe, before);
        assert!(!game.achievements.iter().any(|v| v == "new_outfit"));
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn legacy_look_keeps_equipped_pieces() {
        let old = "v1|1|0|1|3|2|1|0|1|2|2|1|0|1|2|0,0,0,0,0,0,0,0,0,0";
        let ap = HeroAppearance::deserialize(old).unwrap();
        assert_eq!(ap.legacy_items(), ["knit", "chino", "boots", "square"]);
        assert_eq!(ap.shape, [0; 8]);
        assert_eq!(HeroAppearance::deserialize(&ap.serialize()), Some(ap));
    }
}
