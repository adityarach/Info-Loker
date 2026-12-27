use super::*;
use crate::state::fmt_rp;
use CreatorCmd as Cmd;
use Val::{Percent, Px};

const INK: Color = Color::srgb(0.034, 0.078, 0.096);
const SOFT: Color = Color::srgb(0.12, 0.19, 0.215);
const MINT: Color = Color::srgb(0.37, 0.92, 0.75);
const GOLD: Color = Color::srgb(1., 0.785, 0.42);
const MUTED: Color = Color::srgb(0.67, 0.75, 0.77);
const WARN: Color = Color::srgb(1., 0.52, 0.43);
const WHITE: Color = Color::WHITE;

struct Fonts {
    bold: Handle<Font>,
    regular: Handle<Font>,
}
type Parent<'a> = ChildSpawnerCommands<'a>;

fn row(p: &mut Parent, draw: impl FnOnce(&mut Parent)) {
    p.spawn(Node {
        width: Percent(100.),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::SpaceBetween,
        column_gap: Px(5.),
        ..default()
    })
    .with_children(draw);
}

impl Fonts {
    fn label(&self, p: &mut Parent, t: impl Into<String>, size: f32, c: Color) {
        let font = if c == MUTED {
            &self.regular
        } else {
            &self.bold
        };
        p.spawn((
            Text::new(t.into()),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(c),
            bevy::picking::Pickable::IGNORE,
        ));
    }

    fn button(&self, p: &mut Parent, t: &str, cmd: Cmd, bg: Color) {
        let small = matches!(t, "+" | "-" | "<" | ">");
        let primary = matches!(cmd, Cmd::SaveAndExit);
        let h = if primary { 43. } else { 33. };
        let node = Node {
            height: Px(h),
            width: if small { Px(32.) } else { Val::Auto },
            min_width: Px(if small { 32. } else { 0. }),
            flex_shrink: if small { 0. } else { 1. },
            flex_basis: if small { Px(32.) } else { Px(0.) },
            flex_grow: if small { 0. } else { 1. },
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect {
                top: Px(1.),
                left: Px(1.),
                right: Px(1.),
                bottom: Px(3.5),
            },
            border_radius: BorderRadius::all(Px(7.)),
            ..default()
        };
        p.spawn((Button, node, crate::ui::button_fx(bg, 3.5), handler(cmd)))
            .with_children(|b| {
                self.label(
                    b,
                    t,
                    if small {
                        17.
                    } else if primary {
                        13.5
                    } else {
                        11.8
                    },
                    if bg == SOFT { WHITE } else { INK },
                );
            });
    }
    fn choice(&self, p: &mut Parent, t: &str, cmd: Cmd, active: bool) {
        self.button(p, t, cmd, if active { MINT } else { SOFT });
    }
    fn cycle(&self, p: &mut Parent, title: &str, value: &str, f: Field) {
        row(p, |r| {
            self.label(r, title, 11.5, MUTED);
            r.spawn((
                Node {
                    flex_grow: 1.,
                    flex_shrink: 1.,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                bevy::picking::Pickable::IGNORE,
                children![(
                    Text::new(value),
                    TextFont {
                        font: self.bold.clone().into(),
                        font_size: FontSize::Px(12.2),
                        ..default()
                    },
                    TextColor(WHITE),
                    bevy::picking::Pickable::IGNORE,
                )],
            ));
            self.button(r, "<", Cmd::Cycle(f, -1), SOFT);
            self.button(r, ">", Cmd::Cycle(f, 1), SOFT);
        });
    }
    fn colors(&self, p: &mut Parent, f: Field, idx: usize, colors: &[(&str, [f32; 3])]) {
        row(p, |r| {
            for (i, (_, rgb)) in colors.iter().enumerate() {
                let color = if matches!(f, Field::HairColor) {
                    const HAIR_SW: [Color; 7] = [
                        Color::srgb(0.10, 0.10, 0.11),
                        Color::srgb(0.28, 0.18, 0.12),
                        Color::srgb(0.48, 0.28, 0.14),
                        Color::srgb(0.56, 0.20, 0.12),
                        Color::srgb(0.84, 0.68, 0.34),
                        Color::srgb(0.68, 0.70, 0.74),
                        Color::srgb(0.95, 0.96, 0.98),
                    ];
                    HAIR_SW[i.min(6)]
                } else if matches!(f, Field::Eye) {
                    const EYE_SW: [Color; 5] = [
                        Color::srgb(0.32, 0.19, 0.10),
                        Color::srgb(0.62, 0.42, 0.18),
                        Color::srgb(0.11, 0.10, 0.11),
                        Color::srgb(0.48, 0.54, 0.60),
                        Color::srgb(0.36, 0.54, 0.34),
                    ];
                    EYE_SW[i.min(4)]
                } else if matches!(f, Field::HatColor) {
                    Color::linear_rgb(rgb[0], rgb[1], rgb[2])
                } else {
                    Color::srgb(
                        rgb[0].clamp(0., 1.),
                        rgb[1].clamp(0., 1.),
                        rgb[2].clamp(0., 1.),
                    )
                };
                r.spawn((
                    Button,
                    Node {
                        height: Px(28.),
                        flex_grow: 1.,
                        border_radius: BorderRadius::all(Px(6.)),
                        border: UiRect::all(Px(if i == idx { 3. } else { 1.5 })),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderColor::all(if i == idx { MINT } else { SOFT }),
                    handler(Cmd::Color(f, i)),
                ));
            }
        });
        self.label(p, colors[idx].0, 11.5, MUTED);
    }
    fn adjust(&self, p: &mut Parent, name: &str, i: usize, value: i32, shape: bool) {
        let cmd = |d| {
            if shape {
                Cmd::Shape(i, d)
            } else {
                Cmd::Morph(i, 0.05 * d as f32)
            }
        };
        row(p, |r| {
            self.label(r, name, 12.5, WHITE);
            r.spawn(Node {
                flex_grow: 1.,
                ..default()
            });
            self.label(
                r,
                if shape {
                    format!("{value:+}")
                } else {
                    format!("{value}%")
                },
                12.,
                MINT,
            );
            self.button(r, "-", cmd(-1), SOFT);
            self.button(r, "+", cmd(1), SOFT);
        });
    }
}

fn handler(cmd: Cmd) -> impl Bundle {
    observe(
        move |_ev: On<Activate>,
              mut ap: ResMut<HeroAppearance>,
              mut cs: ResMut<CreatorState>,
              mut s: ResMut<GameSession>,
              mut q: ResMut<SfxQueue>| {
            apply_creator_cmd(cmd, &mut ap, &mut cs, &mut s, &mut q);
        },
    )
}

fn pane(left: bool) -> (Node, BackgroundColor) {
    (
        Node {
            position_type: PositionType::Absolute,
            top: Px(16.),
            left: if left { Px(16.) } else { Val::Auto },
            right: if left { Val::Auto } else { Px(16.) },
            width: Px(if left { 364. } else { 285. }),
            max_width: Percent(if left { 31. } else { 25. }),
            padding: UiRect::all(Px(16.)),
            border_radius: BorderRadius::all(Px(14.)),
            flex_direction: FlexDirection::Column,
            row_gap: Px(10.),
            ..default()
        },
        BackgroundColor(INK),
    )
}

pub(super) fn draw(
    commands: &mut Commands,
    root: Entity,
    assets: &AssetServer,
    ap: &HeroAppearance,
    cs: &CreatorState,
    game: &GameSession,
) {
    let ui = Fonts {
        bold: assets.load("fonts/Poppins-Bold.ttf"),
        regular: assets.load("fonts/Poppins-Regular.ttf"),
    };
    let bill = quote(ap, cs, game);
    commands.entity(root).with_children(|root| {
        root.spawn(pane(true)).with_children(|p| {
            ui.label(
                p,
                format!("STUDIO WARGA    /    SLOT {:02}", game.save_slot + 1),
                11.,
                MINT,
            );
            ui.label(p, "Ruang Gaya", 24., WHITE);
            use CreatorTab::*;
            for tabs in [
                [
                    (Identitas, "Profil"),
                    (Tubuh, "Tubuh"),
                    (Wajah, "Wajah"),
                    (Detail, "Detail"),
                ],
                [
                    (Rambut, "Rambut"),
                    (Busana, "Busana"),
                    (Kaki, "Sepatu"),
                    (Aksesori, "Aksesori"),
                ],
            ] {
                row(p, |r| {
                    for (tab, label) in tabs {
                        ui.choice(r, label, Cmd::Tab(tab), cs.tab == tab);
                    }
                });
            }
            controls(&ui, p, ap, cs.tab, cs.preset_idx, &bill);
            row(p, |r| {
                ui.button(r, "Acak", Cmd::Randomize, SOFT);
                ui.button(r, "Atur ulang", Cmd::Reset, SOFT);
                ui.button(r, "Milikku", Cmd::Owned, SOFT);
            });
        });
        root.spawn(pane(false)).with_children(|p| {
            let career = shop::funded(cs, game);
            let cash = if career { game.run.uang } else { 0 };
            let short = bill.total > 0 && bill.total > cash;
            ui.label(
                p,
                if career {
                    "SALDO KARIER"
                } else {
                    "SEBELUM KARIER"
                },
                11.,
                MINT,
            );
            ui.label(
                p,
                if career {
                    format!("Rp {}", fmt_rp(cash))
                } else {
                    "Pratinjau".into()
                },
                22.,
                WHITE,
            );
            ui.label(p, "PILIHANMU", 11., MUTED);
            for ((item, owned), name) in bill.lines.iter().zip([
                "Atasan", "Bawahan", "Sepatu", "Kepala", "Kacamata", "Telinga",
            ]) {
                row(p, |r| {
                    let title = if item.key == "none" {
                        format!("{name}   -")
                    } else {
                        item.name.into()
                    };
                    ui.label(
                        r,
                        title,
                        12.,
                        if item.key == "none" { MUTED } else { WHITE },
                    );
                    if item.key != "none" {
                        let state = if item.price == 0 {
                            "Gratis".into()
                        } else if *owned {
                            "Dimiliki".into()
                        } else {
                            format!("Rp {}", fmt_rp(item.price))
                        };
                        ui.label(r, state, 12., if *owned { MINT } else { GOLD });
                    }
                });
            }
            p.spawn((
                Node {
                    height: Px(1.),
                    ..default()
                },
                BackgroundColor(SOFT),
            ));
            row(p, |r| {
                ui.label(r, "Total", 15., WHITE);
                ui.label(
                    r,
                    format!("Rp {}", fmt_rp(bill.total)),
                    16.,
                    if short { WARN } else { GOLD },
                );
            });
            if career {
                let diff = cash.saturating_sub(bill.total);
                ui.label(
                    p,
                    if short {
                        format!("Kurang Rp {}", fmt_rp(diff.saturating_abs()))
                    } else {
                        format!("Sisa saldo Rp {}", fmt_rp(diff))
                    },
                    13.,
                    if short { WARN } else { MINT },
                );
            }
            let hint = if !cs.message.is_empty() {
                cs.message.as_str()
            } else if !career {
                "Belanja dibuka saat karier dimulai. Pilih Milikku untuk memakai barang gratis."
            } else if short {
                "Pilih Milikku untuk melepas semua barang yang belum kamu beli."
            } else {
                "Beli sekali per model. Ganti warna dan pakai ulang gratis."
            };
            ui.label(p, hint, 12., MUTED);
            row(p, |r| {
                ui.button(
                    r,
                    if bill.total == 0 {
                        "Simpan & pakai"
                    } else if short {
                        "Saldo tidak cukup"
                    } else if cs.confirming {
                        "Bayar & pakai"
                    } else {
                        "Tinjau pembelian"
                    },
                    Cmd::SaveAndExit,
                    if short {
                        WARN
                    } else if cs.confirming {
                        GOLD
                    } else {
                        MINT
                    },
                )
            });
            row(p, |r| {
                ui.button(
                    r,
                    if cs.confirming {
                        "Kembali   /   Esc"
                    } else {
                        "Batal   /   Esc"
                    },
                    Cmd::Cancel,
                    SOFT,
                )
            });
        });
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Percent(35.),
                bottom: Px(14.),
                width: Percent(37.),
                flex_direction: FlexDirection::Column,
                row_gap: Px(6.),
                padding: UiRect::all(Px(8.)),
                border_radius: BorderRadius::all(Px(12.)),
                ..default()
            },
            BackgroundColor(INK),
        ))
        .with_children(|p| {
            row(p, |r| {
                ui.label(r, "KAMERA", 10.5, MINT);
                ui.label(r, "Geser karakter atau Q / E untuk memutar", 11., MUTED);
            });
            row(p, |r| {
                for (view, t) in [
                    (CreatorCamView::Wajah, "1  Wajah"),
                    (CreatorCamView::Setengah, "2  Dada"),
                    (CreatorCamView::Penuh, "3  Tubuh"),
                    (CreatorCamView::Sepatu, "4  Kaki"),
                ] {
                    ui.choice(r, t, Cmd::Cam(view), cs.cam_view == view);
                }
            });
        });
    });
}

fn controls(
    ui: &Fonts,
    p: &mut Parent,
    a: &HeroAppearance,
    tab: CreatorTab,
    preset_idx: Option<usize>,
    bill: &shop::Quote,
) {
    use CreatorTab::*;
    match tab {
        Identitas => {
            ui.label(p, "MODEL", 11., MINT);
            row(p, |r| {
                ui.choice(r, "Pria", Cmd::Gender(false), !a.female);
                ui.choice(r, "Wanita", Cmd::Gender(true), a.female);
            });
            ui.label(p, "BENTUK DASAR WAJAH", 11., MINT);
            row(p, |r| {
                for (i, t) in ["Asli", "Tegas", "Lembut", "Oval"].iter().enumerate() {
                    ui.choice(r, t, Cmd::Preset(i), preset_idx == Some(i));
                }
            });
            ui.label(p, "WARNA KULIT", 11., MINT);
            ui.colors(p, Field::Skin, a.skin_idx, &SKIN_TONES);
            ui.label(p, "WARNA MATA", 11., MINT);
            ui.colors(p, Field::Eye, a.eye_idx, &EYE_COLORS);
        }
        Tubuh | Wajah | Detail => {
            ui.label(
                p,
                match tab {
                    Tubuh => "PROPORSI TUBUH",
                    Wajah => "STRUKTUR WAJAH",
                    _ => "DETAIL WAJAH",
                },
                11.,
                MINT,
            );
            for i in match tab {
                Wajah => 0..6,
                Detail => 6..10,
                _ => 0..0,
            } {
                ui.adjust(
                    p,
                    MORPH_LABELS[i],
                    i,
                    (100. * a.morphs[i]).round() as i32,
                    false,
                );
            }
            let labels = [
                "Tinggi badan",
                "Perawakan",
                "Lebar bahu",
                "Lingkar pinggang",
                "Lebar mulut",
                "Ujung hidung",
                "Kedalaman dagu",
                "Lebar pelipis",
            ];
            for i in match tab {
                Tubuh => 0..4,
                Detail => 4..8,
                _ => 0..0,
            } {
                ui.adjust(p, labels[i], i, i32::from(a.shape[i]), true);
            }
        }
        Rambut => {
            ui.label(p, "RAMBUT & ALIS", 11., MINT);
            ui.cycle(
                p,
                "Gaya",
                if a.female { FEMALE_HAIRS } else { MALE_HAIRS }[a.hair_idx],
                Field::Hair,
            );
            ui.colors(p, Field::HairColor, a.hair_color_idx, &HAIR_COLORS);
            ui.cycle(p, "Alis", BROWS[a.brow_idx], Field::Brow);
            if !a.female {
                ui.cycle(p, "Kumis", BEARDS[a.beard_idx], Field::Beard);
            }
            if a.hat != 0 {
                ui.label(p, "Lepas penutup kepala untuk melihat rambut.", 12., GOLD);
            }
        }
        Busana => {
            ui.label(p, "ATASAN", 11., MINT);
            ui.cycle(p, "Model", bill.lines[0].0.name, Field::Top);
            ui.colors(p, Field::TopColor, a.top_color_idx, &TOP_COLORS);
            ui.label(p, "BAWAHAN", 11., MINT);
            ui.cycle(p, "Model", bill.lines[1].0.name, Field::Bottom);
            ui.colors(p, Field::BottomColor, a.bottom_color_idx, &BOTTOM_COLORS);
        }
        Kaki => {
            ui.label(p, "SEPATU", 11., MINT);
            ui.cycle(p, "Model", bill.lines[2].0.name, Field::Shoes);
            ui.colors(p, Field::ShoesColor, a.shoes_color_idx, &SHOE_COLORS);
        }
        Aksesori => {
            ui.label(p, "AKSESORI", 11., MINT);
            ui.cycle(p, "Kepala", HATS[a.hat], Field::Hat);
            if a.hat != 0 {
                ui.colors(p, Field::HatColor, a.hat_color, &HEAD_COLORS);
            }
            ui.cycle(p, "Mata", GLASSES[a.glasses_idx], Field::Glasses);
            ui.cycle(p, "Telinga", EARS[a.ear], Field::Ear);
        }
    }
}
