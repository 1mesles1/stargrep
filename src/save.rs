use std::fs;
use std::path::Path;
use crossterm::style::Color;
use crate::canvas::Canvas;
use crate::contracts::{Contract, ContractKind};
use crate::equipment::{
    HandItem, HandShieldKind, HeroWeaponKind, MissileKind, RoverShieldKind,
    RoverWeaponKind, ShipShieldKind, ShipWeaponKind, SuitKind,
};
use crate::options::{Lang, StoryScenario};
use crate::player::{AugMode, PlayerState};
use crate::world::{Galaxy, Race};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedLocation {
    Space,
    City { planet_idx: usize, px: usize, py: usize },
    Surface { planet_idx: usize, rx: usize, ry: usize },
}

pub const SAVE_FILE: &str = "stargrep_save.txt";

pub fn save_dir() -> std::path::PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return std::path::PathBuf::from(xdg).join("stargrep");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return std::path::PathBuf::from(home).join(".config").join("stargrep");
        }
    }
    std::path::PathBuf::from(".")
}

pub fn slot_filename(slot: usize) -> &'static str {
    match slot {
        1 => "stargrep_save_1.txt",
        2 => "stargrep_save_2.txt",
        _ => "stargrep_save_3.txt",
    }
}

pub fn slot_file_path(slot: usize) -> std::path::PathBuf {
    save_dir().join(slot_filename(slot))
}

pub fn resolve_slot_path(slot: usize) -> Option<std::path::PathBuf> {
    let primary = slot_file_path(slot);
    if primary.exists() {
        return Some(primary);
    }
    let legacy_slot = std::path::PathBuf::from(slot_filename(slot));
    if legacy_slot.exists() {
        return Some(legacy_slot);
    }
    if slot == 1 && Path::new(SAVE_FILE).exists() {
        return Some(std::path::PathBuf::from(SAVE_FILE));
    }
    None
}

pub fn save_exists() -> bool {
    (1..=3).any(|s| resolve_slot_path(s).is_some())
}

pub fn slot_summary(slot: usize, is_en: bool) -> (bool, String) {
    let Some(path) = resolve_slot_path(slot) else {
        return (false, if is_en { "— Empty slot —".to_string() } else { "— Пустой слот —".to_string() });
    };
    let Ok(content) = fs::read_to_string(&path) else {
        return (false, if is_en { "— Corrupted file —".to_string() } else { "— Файл повреждён —".to_string() });
    };
    let mut is_hz = false;
    let mut turn: u32 = 1;
    let mut credits: i32 = 0;
    let mut level: i32 = 1;
    for line in content.lines() {
        if let Some(v) = line.strip_prefix("SCENARIO=") {
            is_hz = v.trim() == "1";
        } else if let Some(v) = line.strip_prefix("TURN=") {
            turn = v.trim().parse().unwrap_or(1);
        } else if let Some(v) = line.strip_prefix("SHIP=") {
            let p: Vec<i32> = v.split(',').filter_map(|s| s.parse().ok()).collect();
            if p.len() >= 10 {
                credits = p[9];
            }
        } else if let Some(v) = line.strip_prefix("HERO=") {
            let p: Vec<i32> = v.split(',').filter_map(|s| s.parse().ok()).collect();
            if p.len() >= 8 {
                level = p[7].clamp(1, 30);
            }
        }
    }
    let label = if is_en {
        let story = if is_hz { "Horizon" } else { "Echo" };
        format!("{} | Lv.{} | Turn {} | {} cr.", story, level, turn, credits)
    } else {
        let story = if is_hz { "Горизонт" } else { "Эхо" };
        format!("{} | Ур.{} | Ход {} | {} кр.", story, level, turn, credits)
    };
    (true, label)
}

pub fn save_game_slot(slot: usize, galaxy: &Galaxy, player: &PlayerState, turn: u32, loc: SavedLocation) -> Result<(), String> {
    let mut lines = Vec::new();
    lines.push(format!("SEED={}", galaxy.seed));
    lines.push(format!("TURN={}", turn));
lines.push(format!(
    "SHIP={},{},{},{},{},{},{},{},{},{},{},{},{}",
    player.ship.system_id, player.ship.x, player.ship.y,
    player.ship.hull, player.ship.max_hull,
    player.ship.fuel, player.ship.max_fuel,
    player.ship.cargo_max, player.ship.rover_charge, player.ship.credits,
    player.ship.ore_tons, player.ship.scrap_tons, player.ship.bank_debt
));
    let aug_id = match player.hero.aug_mode {
        AugMode::None => 0,
        AugMode::Implants => 1,
        AugMode::PsiCrystals => 2,
    };
    lines.push(format!(
        "HERO={},{},{},{},{},{},{},{},{},{},{}",
        player.hero.health, player.hero.max_health,
        player.hero.strength, player.hero.endurance,
        player.hero.reaction, player.hero.psi, aug_id,
        player.hero.level, player.hero.xp,
        player.hero.stat_points, player.hero.stim_uses
    ));
    lines.push(format!(
        "SCENARIO={}",
        if player.main_quest.scenario == StoryScenario::EventHorizon { 1 } else { 0 }
    ));
    let mut keys_mask: u8 = 0;
    for i in 0..5 {
        if player.main_quest.keys_collected[i] {
            keys_mask |= 1 << i;
        }
    }
    lines.push(format!(
        "QUEST={},{},{},{},{},{},{}",
        player.main_quest.stage,
        player.main_quest.keys_count(),
        if player.main_quest.ai_revealed { 1 } else { 0 },
        if player.main_quest.completed { 1 } else { 0 },
        keys_mask,
        if player.main_quest.ai_allied { 1 } else { 0 },
        if player.main_quest.guardian_defeated { 1 } else { 0 }
    ));
    lines.push(format!(
        "REP={},{},{},{},{}",
        player.reputation[0], player.reputation[1], player.reputation[2],
        player.reputation[3], player.reputation[4]
    ));

    let suit_idx = match player.hero_gear.suit { Some(SuitKind::AncientScale) => 3, Some(s) => SuitKind::all().iter().position(|x| *x == s).map(|i| i as i32).unwrap_or(-1), None => -1 };
    let encode_hand = |h: Option<HandItem>| -> (i32, i32) {
        match h {
            None => (0, -1),
            Some(HandItem::Weapon(w)) => (1, HeroWeaponKind::all().iter().position(|x| *x == w).unwrap_or(0) as i32),
            Some(HandItem::Shield(s)) => (2, HandShieldKind::all().iter().position(|x| *x == s).unwrap_or(0) as i32),
        }
    };
    let (lh_t, lh_i) = encode_hand(player.hero_gear.left_hand);
    let (rh_t, rh_i) = encode_hand(player.hero_gear.right_hand);
    let rw_i = player.rover_gear.weapon.and_then(|w| RoverWeaponKind::all().iter().position(|x| *x == w)).map(|i| i as i32).unwrap_or(-1);
    let rs_i = player.rover_gear.shield.and_then(|s| RoverShieldKind::all().iter().position(|x| *x == s)).map(|i| i as i32).unwrap_or(-1);
    let sw_i = match player.ship_gear.weapon { Some(ShipWeaponKind::Singularity) => 5, Some(w) => ShipWeaponKind::all().iter().position(|x| *x == w).map(|i| i as i32).unwrap_or(-1), None => -1 };
    let ss_i = match player.ship_gear.shield { Some(ShipShieldKind::TerraAegis) => 3, Some(s) => ShipShieldKind::all().iter().position(|x| *x == s).map(|i| i as i32).unwrap_or(-1), None => -1 };
    let ms_i = player.ship_gear.missile_type.and_then(|m| MissileKind::all().iter().position(|x| *x == m)).map(|i| i as i32).unwrap_or(-1);

    lines.push(format!(
        "GEAR={},{},{},{},{},{},{},{},{},{},{}",
        suit_idx, lh_t, lh_i, rh_t, rh_i, rw_i, rs_i, sw_i, ss_i, ms_i, player.ship_gear.missile_count
    ));

    let (col_s, col_p) = match player.race_quests.colony {
        Some((s, p)) => (s as i32, p as i32),
        None => (-1, -1),
    };
    lines.push(format!(
        "RACEQ={},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        player.race_quests.status[0], player.race_quests.status[1], player.race_quests.status[2], player.race_quests.status[3], player.race_quests.status[4],
        player.race_quests.progress[0], player.race_quests.progress[1], player.race_quests.progress[2], player.race_quests.progress[3], player.race_quests.progress[4],
        if player.race_quests.has_terraformer { 1 } else { 0 },
        col_s, col_p,
        player.race_quests.colony_trees, player.ship.rover_max_charge
    ));
    lines.push(format!(
        "PSIB={},{},{},{}",
        if player.race_quests.has_psi_beacon { 1 } else { 0 },
        player.race_quests.teleport_last_turn,
        player.sys_pirates,
        player.sys_ai
    ));

    for c in &player.contracts {
        let k_id = match c.kind {
            ContractKind::Freight => 0,
            ContractKind::Courier => 1,
            ContractKind::Survey => 2,
            ContractKind::SalvageRobots => 3,
            ContractKind::OrbitBounty => 4,
            ContractKind::LostBeacon => 5,
        };
        let p_id = c.planet_idx.map(|i| i as i32).unwrap_or(-1);
        lines.push(format!(
            "CONTRACT={}|{}|{}|{}|{}|{}|{}|{}",
            k_id,
            c.title.replace('|', " "),
            c.system_id,
            p_id,
            c.target_name.replace('|', " "),
            c.origin_planet.replace('|', " "),
            c.cargo_tons,
            c.reward
        ));
    }
    match loc {
        SavedLocation::Space => lines.push("LOC=0".to_string()),
        SavedLocation::City { planet_idx, px, py } => lines.push(format!("LOC=1,{},{},{}", planet_idx, px, py)),
        SavedLocation::Surface { planet_idx, rx, ry } => lines.push(format!("LOC=2,{},{},{}", planet_idx, rx, ry)),
    }
    if !player.hero.installed_augs.is_empty() {
        lines.push(format!("AUGS={}", player.hero.installed_augs.join(",")));
    }
    for n in &player.notes {
        lines.push(format!("NOTE={}", n.replace('\n', " ")));
    }

    let dir = save_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Ошибка создания каталога: {}", e))?;
    fs::write(slot_file_path(slot), lines.join("\n")).map_err(|e| format!("Ошибка записи: {}", e))
}

pub fn load_game_slot(slot: usize, is_en: bool) -> Result<(Galaxy, PlayerState, u32, SavedLocation), String> {
    let path = resolve_slot_path(slot).ok_or_else(|| if is_en { "Slot is empty.".to_string() } else { "Слот сохранения пуст.".to_string() })?;
    let content = fs::read_to_string(&path).map_err(|_| if is_en { "Save file not found.".to_string() } else { "Файл сохранения не найден.".to_string() })?;
    let mut seed: u64 = 42_007;
    let mut is_horizon = false;
    for line in content.lines() {
        if let Some(v) = line.strip_prefix("SEED=") {
            seed = v.parse().unwrap_or(seed);
        } else if let Some(v) = line.strip_prefix("SCENARIO=") {
            is_horizon = v.trim() == "1";
        }
    }
    let scenario = if is_horizon { StoryScenario::EventHorizon } else { StoryScenario::EchoProtocol };
    let galaxy = Galaxy::generate_full(seed, is_horizon, is_en);
    let mut turn: u32 = 1;
    let mut saved_loc = SavedLocation::Space;
    let mut player = PlayerState::new_full(0, &galaxy, scenario, is_en);
    player.contracts.clear();
    player.notes.clear();

    for line in content.lines() {
        if let Some(v) = line.strip_prefix("TURN=") {
            turn = v.parse().unwrap_or(1);
        } else if let Some(v) = line.strip_prefix("SHIP=") {
            let p: Vec<i32> = v.split(',').filter_map(|s| s.parse().ok()).collect();
if p.len() >= 10 {
    player.ship.system_id = (p[0] as usize).min(119);
    player.ship.x = p[1]; player.ship.y = p[2];
    player.ship.hull = p[3]; player.ship.max_hull = p[4];
    player.ship.fuel = p[5]; player.ship.max_fuel = p[6];
    player.ship.cargo_max = p[7].clamp(10, 50);
    player.ship.rover_charge = p[8]; player.ship.credits = p[9];
    if p.len() >= 13 {
        player.ship.ore_tons = p[10];
        player.ship.scrap_tons = p[11];
        player.ship.bank_debt = p[12];
    }
}
        } else if let Some(v) = line.strip_prefix("HERO=") {
            let p: Vec<i32> = v.split(',').filter_map(|s| s.parse().ok()).collect();
            if p.len() >= 7 {
                player.hero.health = p[0].min(400);
                player.hero.max_health = p[1].min(400);
                player.hero.strength = p[2].min(15);
                player.hero.endurance = p[3].min(15);
                player.hero.reaction = p[4].min(15);
                player.hero.psi = p[5].min(15);
                player.hero.aug_mode = match p[6] { 1 => AugMode::Implants, 2 => AugMode::PsiCrystals, _ => AugMode::None };
                if p.len() >= 11 {
                    player.hero.level = (p[7].clamp(1, 30)) as u8;
                    player.hero.xp = p[8].max(0) as u32;
                    player.hero.stat_points = p[9].max(0) as u8;
                    player.hero.stim_uses = (p[10].clamp(0, 2)) as u8;
                }
            }
        } else if let Some(v) = line.strip_prefix("QUEST=") {
            let p: Vec<u8> = v.split(',').filter_map(|s| s.parse().ok()).collect();
            if p.len() >= 4 {
                player.main_quest.stage = p[0];
                if p.len() >= 5 {
                    let mask = p[4];
                    for i in 0..5 {
                        player.main_quest.keys_collected[i] = (mask & (1 << i)) != 0;
                    }
                } else {
                    for i in 0..(p[1].min(5) as usize) {
                        player.main_quest.keys_collected[i] = true;
                    }
                }
                player.main_quest.ai_revealed = p[2] == 1;
                player.main_quest.completed = p[3] == 1;
                if p.len() >= 6 { player.main_quest.ai_allied = p[5] == 1; }
                if p.len() >= 7 { player.main_quest.guardian_defeated = p[6] == 1; }
                if player.main_quest.completed { player.main_quest.guardian_defeated = true; }
                if player.main_quest.stage >= 2 {
                    player.main_quest.ship_repaired = true;
                    player.main_quest.brain_scanned = true;
                }
            }
        } else if let Some(v) = line.strip_prefix("REP=") {
            let p: Vec<i32> = v.split(',').filter_map(|s| s.parse().ok()).collect();
            if p.len() == 5 {
                player.reputation = [p[0], p[1], p[2], p[3], p[4]];
            }
        } else if let Some(v) = line.strip_prefix("GEAR=") {
            let p: Vec<i32> = v.split(',').filter_map(|s| s.parse().ok()).collect();
            if p.len() == 11 {
                player.hero_gear.suit = if p[0] == 3 { Some(SuitKind::AncientScale) } else if p[0] >= 0 { SuitKind::all().get(p[0] as usize).copied() } else { None };
                let decode_hand = |t: i32, idx: i32| -> Option<HandItem> {
                    match t {
                        1 => HeroWeaponKind::all().get(idx as usize).copied().map(HandItem::Weapon),
                        2 => HandShieldKind::all().get(idx as usize).copied().map(HandItem::Shield),
                        _ => None,
                    }
                };
                player.hero_gear.left_hand = decode_hand(p[1], p[2]);
                player.hero_gear.right_hand = decode_hand(p[3], p[4]);
                player.rover_gear.weapon = if p[5] >= 0 { RoverWeaponKind::all().get(p[5] as usize).copied() } else { None };
                player.rover_gear.shield = if p[6] >= 0 { RoverShieldKind::all().get(p[6] as usize).copied() } else { None };
                player.ship_gear.weapon = if p[7] == 5 { Some(ShipWeaponKind::Singularity) } else if p[7] >= 0 { ShipWeaponKind::all().get(p[7] as usize).copied() } else { None };
                player.ship_gear.shield = if p[8] == 3 { Some(ShipShieldKind::TerraAegis) } else if p[8] >= 0 { ShipShieldKind::all().get(p[8] as usize).copied() } else { None };
                player.ship_gear.missile_type = if p[9] >= 0 { MissileKind::all().get(p[9] as usize).copied() } else { None };
                player.ship_gear.missile_count = p[10].clamp(0, 3) as u8;
            }
        } else if let Some(v) = line.strip_prefix("CONTRACT=") {
            let parts: Vec<&str> = v.split('|').collect();
            if parts.len() == 8 {
                let kind = match parts[0].parse::<u8>().unwrap_or(0) {
                    1 => ContractKind::Courier,
                    2 => ContractKind::Survey,
                    3 => ContractKind::SalvageRobots,
                    4 => ContractKind::OrbitBounty,
                    5 => ContractKind::LostBeacon,
                    _ => ContractKind::Freight,
                };
                let p_idx: i32 = parts[3].parse().unwrap_or(-1);
                player.contracts.push(Contract {
                    kind,
                    title: parts[1].to_string(),
                    system_id: parts[2].parse().unwrap_or(0),
                    planet_idx: if p_idx >= 0 { Some(p_idx as usize) } else { None },
                    target_name: parts[4].to_string(),
                    origin_planet: parts[5].to_string(),
                    issuer_race: Race::Humans,
                    cargo_tons: parts[6].parse().unwrap_or(0),
                    reward: parts[7].parse().unwrap_or(100),
                });
            }
        } else if let Some(v) = line.strip_prefix("RACEQ=") {
            let p: Vec<i32> = v.split(',').filter_map(|s| s.parse().ok()).collect();
            if p.len() == 14 {
                for i in 0..5 {
                    player.race_quests.status[i] = p[i] as u8;
                    player.race_quests.progress[i] = p[5 + i] as u8;
                }
                player.race_quests.has_terraformer = p[10] == 1;
                if p[11] >= 0 && p[12] >= 0 {
                    player.race_quests.colony = Some((p[11] as usize, p[12] as usize));
                }
                player.race_quests.colony_trees = p[13].max(0) as usize;
                player.ship.rover_max_charge = if p.len() > 14 && p[14] >= 100 { p[14] } else if player.ship.rover_charge > 100 { 200 } else { 100 };
            }
        } else if let Some(v) = line.strip_prefix("PSIB=") {
            let p: Vec<u32> = v.split(',').filter_map(|s| s.parse().ok()).collect();
            if p.len() >= 2 {
                player.race_quests.has_psi_beacon = p[0] == 1;
                player.race_quests.teleport_last_turn = p[1];
                if p.len() >= 4 {
                    player.sys_pirates = p[2] as u8;
                    player.sys_ai = p[3] as u8;
                }
            }
        } else if let Some(v) = line.strip_prefix("LOC=") {
            let p: Vec<usize> = v.split(',').filter_map(|s| s.parse().ok()).collect();
            if p.len() >= 4 {
                saved_loc = match p[0] {
                    1 => SavedLocation::City { planet_idx: p[1], px: p[2], py: p[3] },
                    2 => SavedLocation::Surface { planet_idx: p[1], rx: p[2], ry: p[3] },
                    _ => SavedLocation::Space,
                };
            }
        } else if let Some(v) = line.strip_prefix("AUGS=") {
            player.hero.installed_augs = v.split(',').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect();
        } else if let Some(v) = line.strip_prefix("NOTE=") {
            player.notes.push(v.to_string());
        }
    }

    Ok((galaxy, player, turn, saved_loc))
}

/// Отрисовка заставки (если is_start_screen) и центрального черного окна меню (1..4)
pub fn draw_space_backdrop(canvas: &mut Canvas, cols: usize, rows: usize) {
    let pw = cols as i32;
    let ph = (rows * 2) as i32;
    for i in 0..70 {
        let sx = ((i * 73 + 19) % (pw.max(10) - 4)) + 2;
        let sy = ((i * 41 + 11) % (ph.max(10) - 4)) + 2;
        let col = if i % 5 == 0 { Color::Cyan } else if i % 3 == 0 { Color::White } else { Color::DarkGrey };
        canvas.set_pixel(sx, sy, col);
    }
    canvas.fill_circle(pw / 4, ph / 3, 9, Color::DarkBlue);
    canvas.fill_circle(pw / 4 - 2, ph / 3 - 2, 6, Color::Blue);
    canvas.draw_sprite((pw * 3) / 4, ph / 3, &[".W.", "CWC", "R.R"], &[('W', Color::White), ('C', Color::Cyan), ('R', Color::Red)]);

    let logo_x = cols.saturating_sub(42) / 2;
    canvas.draw_text(logo_x, 3, "╔═╗╔╦╗╔═╗╦═╗╔═╗╦═╗╔═╗╔═╗", Color::Cyan);
    canvas.draw_text(logo_x, 4, "╚═╗ ║ ╠═╣╠╦╝║ ╦╠╦╝║╣ ╠═╝", Color::White);
    canvas.draw_text(logo_x, 5, "╚═╝ ╩ ╩ ╩╩╚═╚═╝╩╚═╚═╝╩  ", Color::DarkCyan);
}

pub fn draw_main_menu(canvas: &mut Canvas, cols: usize, rows: usize, is_start_screen: bool, lang: Lang, status_msg: &str) {
    let is_en = lang == Lang::En;
    if false {
        // Космическая заставка на весь экран
        let pw = cols as i32;
        let ph = (rows * 2) as i32;
        for i in 0..70 {
            let sx = ((i * 73 + 19) % (pw.max(10) - 4)) + 2;
            let sy = ((i * 41 + 11) % (ph.max(10) - 4)) + 2;
            let col = if i % 5 == 0 { Color::Cyan } else if i % 3 == 0 { Color::White } else { Color::DarkGrey };
            canvas.set_pixel(sx, sy, col);
        }
        // Планета и корабль на заставке
        canvas.fill_circle(pw / 4, ph / 3, 9, Color::DarkBlue);
        canvas.fill_circle(pw / 4 - 2, ph / 3 - 2, 6, Color::Blue);
        canvas.draw_sprite((pw * 3) / 4, ph / 3, &[".W.", "CWC", "R.R"], &[('W', Color::White), ('C', Color::Cyan), ('R', Color::Red)]);

        let logo_x = cols.saturating_sub(42) / 2;
        canvas.draw_text(logo_x, 3, "╔═╗╔╦╗╔═╗╦═╗╔═╗╦═╗╔═╗╔═╗", Color::Cyan);
        canvas.draw_text(logo_x, 4, "╚═╗ ║ ╠═╣╠╦╝║ ╦╠╦╝║╣ ╠═╝", Color::White);
        canvas.draw_text(logo_x, 5, "╚═╝ ╩ ╩ ╩╩╚═╚═╝╩╚═╚═╝╩  ", Color::DarkCyan);
    }

    // Черное окно меню строго по центру экрана
    let box_w = 46;
    let box_h = 16;
    let bx = cols.saturating_sub(box_w) / 2;
    let by = rows.saturating_sub(box_h) / 2;

    // Заливаем внутренность черным цветом
    for y in by..(by + box_h) {
        for x in bx..(bx + box_w) {
            canvas.set_pixel(x as i32, (y * 2) as i32, Color::Black);
            canvas.set_pixel(x as i32, (y * 2 + 1) as i32, Color::Black);
            canvas.draw_text(x, y, " ", Color::White);
        }
    }

    let title = match (is_start_screen, is_en) { (true, true) => "MAIN MENU", (false, true) => "PAUSE MENU", (true, false) => "ГЛАВНОЕ МЕНЮ", (false, false) => "МЕНЮ ПАУЗЫ" };
    canvas.draw_box(bx, by, box_w, box_h, title, Color::Yellow);

    let has_save = save_exists();
    canvas.draw_text(bx + 4, by + 3, if is_en { "[1] New Game" } else { "[1] Новая игра" }, Color::White);
    canvas.draw_text(
        bx + 4,
        by + 5,
        if has_save { if is_en { "[2] Load Game" } else { "[2] Загрузка" } } else { if is_en { "[2] Load Game (no save)" } else { "[2] Загрузка (нет сохранения)" } },
        if has_save { Color::Cyan } else { Color::DarkGrey },
    );
    canvas.draw_text(
        bx + 4,
        by + 7,
        if is_start_screen { if is_en { "[3] Save Game (unavailable)" } else { "[3] Сохранение (недоступно)" } } else { if is_en { "[3] Save Game" } else { "[3] Сохранение" } },
        if is_start_screen { Color::DarkGrey } else { Color::Green },
    );
    canvas.draw_text(bx + 4, by + 9, if is_en { "[4] Options" } else { "[4] Опции" }, Color::Yellow);
    canvas.draw_text(bx + 4, by + 11, if is_en { "[5] Quit Game" } else { "[5] Выход из игры" }, Color::Red);

    if !is_start_screen {
        canvas.draw_text(bx + 4, by + 13, if is_en { "[Esc / Q] Resume game" } else { "[Esc / Q] Вернуться в игру" }, Color::Grey);
    }
    if !status_msg.is_empty() {
        canvas.draw_text_clipped(bx + 2, by + 14, box_w - 4, status_msg, Color::Yellow);
    }
}
pub fn draw_slot_menu(canvas: &mut Canvas, cols: usize, rows: usize, is_saving: bool, lang: Lang, status_msg: &str) {
    let is_en = lang == Lang::En;
    let box_w = 56.min(cols.saturating_sub(4));
    let box_h = 14;
    let bx = cols.saturating_sub(box_w) / 2;
    let by = rows.saturating_sub(box_h) / 2;

    for y in by..(by + box_h) {
        for x in bx..(bx + box_w) {
            canvas.set_pixel(x as i32, (y * 2) as i32, Color::Black);
            canvas.set_pixel(x as i32, (y * 2 + 1) as i32, Color::Black);
            canvas.draw_text(x, y, " ", Color::White);
        }
    }

    let title = match (is_saving, is_en) {
        (true, true) => "SAVE GAME — SELECT SLOT",
        (false, true) => "LOAD GAME — SELECT SLOT",
        (true, false) => "СОХРАНЕНИЕ — ВЫБЕРИТЕ СЛОТ",
        (false, false) => "ЗАГРУЗКА — ВЫБЕРИТЕ СЛОТ",
    };
    canvas.draw_box(bx, by, box_w, box_h, title, if is_saving { Color::Green } else { Color::Cyan });

    for slot in 1..=3 {
        let (occupied, desc) = slot_summary(slot, is_en);
        let row_y = by + 2 + slot * 2;
        let line = format!("[{}] {}", slot, desc);
        let col = if occupied { Color::White } else { Color::DarkGrey };
        canvas.draw_text_clipped(bx + 3, row_y, box_w - 6, &line, col);
    }

    let hint = if is_en { "[1-3] Select slot | [Esc / Q] Back" } else { "[1-3] Выбрать слот | [Esc / Q] Назад" };
    canvas.draw_text_clipped(bx + 3, by + 10, box_w - 6, hint, Color::Yellow);

    if !status_msg.is_empty() {
        canvas.draw_text_clipped(bx + 3, by + 12, box_w - 6, status_msg, Color::Red);
    }
}

pub fn draw_ending_choice(canvas: &mut Canvas, map_w: usize, map_h: usize, is_horizon: bool, is_en: bool) {
    if is_en && is_horizon {
        canvas.draw_box(0, 0, map_w, map_h, "HORIZON-0 STABILIZER TERMINAL — FINALE", Color::Magenta);
        canvas.draw_text(4, 3, "The High Prophet is defeated. The Singularity Stabilizer is linked.", Color::White);
        canvas.draw_text(4, 4, "You stand at the event horizon. Choose the fate of the sector:", Color::Grey);
        canvas.draw_text(4, 7, "[1] ACTIVATE STABILIZER (Save the Sector)", Color::Green);
        canvas.draw_text(8, 8, "Neutralize the black hole. All 5 races make peace (+30 rep, +1500 cr).", Color::Grey);
        canvas.draw_text(4, 11, "[2] ABSORB SINGULARITY PULSE (Path of Power)", Color::Cyan);
        canvas.draw_text(8, 12, "Infuse ship and body with dark energy (+3 all stats, +30 HP/Fuel).", Color::Grey);
        canvas.draw_text(4, 15, "[3] SELL TECH TO BLACK MARKET (Path of the Tycoon)", Color::Yellow);
        canvas.draw_text(8, 16, "Hand control to smuggling syndicates (+3500 cr, -20 rep).", Color::Grey);
        return;
    }
    if is_en && !is_horizon {
        canvas.draw_box(0, 0, map_w, map_h, "CRADLE CENTRAL CORE — FINALE", Color::Magenta);
        canvas.draw_text(4, 3, "The Architect Avatar is defeated. You stand before the Ancient AI Core.", Color::White);
        canvas.draw_text(4, 4, "Your erased memory is restored: you were the Core Keeper. Choose:", Color::Grey);
        canvas.draw_text(4, 7, "[1] DESTROY THE CORE (Freedom of the Galaxy)", Color::Red);
        canvas.draw_text(8, 8, "End the machine threat forever (+1000 cr, +25 rep with all races).", Color::Grey);
        canvas.draw_text(4, 11, "[2] MERGE WITH THE CORE (Path of the Architect)", Color::Cyan);
        canvas.draw_text(8, 12, "Become the new AI Mind (+3 Psi & Reaction, +30 max ship hull).", Color::Grey);
        canvas.draw_text(4, 15, "[3] REBOOT THE PROTOCOL (Path of Preservation)", Color::Yellow);
        canvas.draw_text(8, 16, "Put the AI into peaceful sleep and open the archives (+2000 cr).", Color::Grey);
        return;
    }
    if is_horizon {
        canvas.draw_box(0, 0, map_w, map_h, "ТЕРМИНАЛ СТАБИЛИЗАТОРА «ГОРИЗОНТ-0» — ФИНАЛ", Color::Magenta);
        canvas.draw_text(4, 3, "Верховный Пророк повержен. Стабилизатор Сингулярности подключен к ядру.", Color::White);
        canvas.draw_text(4, 4, "Вы в шаге от горизонта событий. Выберите судьбу сектора:", Color::Grey);

        canvas.draw_text(4, 7, "[1] ЗАПУСТИТЬ СТАБИЛИЗАТОР (Спасение сектора)", Color::Green);
        canvas.draw_text(8, 8, "Черная дыра нейтрализована. Все 5 рас заключают мир (+30 реп., +1500 кр.).", Color::Grey);

        canvas.draw_text(4, 11, "[2] ПОГЛОТИТЬ ИМПУЛЬС СИНГУЛЯРНОСТИ (Путь Силы)", Color::Cyan);
        canvas.draw_text(8, 12, "Усилить корабль и тело энергией дыры (+3 ко всем статам, +30 HP/бак).", Color::Grey);

        canvas.draw_text(4, 15, "[3] ПРОДАТЬ ТЕХНОЛОГИЮ ЧЕРНОМУ РЫНКУ (Путь Магната)", Color::Yellow);
        canvas.draw_text(8, 16, "Передать контроль корпорациям контрабандистов (+3500 кр., -20 реп.).", Color::Grey);
        return;
    }
    canvas.draw_box(0, 0, map_w, map_h, "ТЕРМИНАЛ ЯДРА «КОЛЫБЕЛИ» — ФИНАЛ", Color::Magenta);
    canvas.draw_text(4, 3, "Память полностью восстановлена. Вы — последний командир Хранителей.", Color::White);
    canvas.draw_text(4, 4, "Главный реактор Древнего ИИ перед вами. Выберите судьбу галактики:", Color::Grey);

    canvas.draw_text(4, 7, "[1] УНИЧТОЖИТЬ ЯДРО (Путь Хранителя)", Color::Green);
    canvas.draw_text(8, 8, "Угроза ИИ стерта навсегда. Все 5 рас чтят вас (+25 репутации, +1000 кр.).", Color::Grey);

    canvas.draw_text(4, 11, "[2] ПЕРЕХВАТИТЬ УПРАВЛЕНИЕ (Путь Симбиоза)", Color::Cyan);
    canvas.draw_text(8, 12, "Подчинить код себе (+2 ко всем характеристикам, +500 кр., ИИ не атакует).", Color::Grey);

    canvas.draw_text(4, 15, "[3] СКАЧАТЬ ЧЕРТЕЖИ И УЙТИ (Путь Наемника)", Color::Yellow);
    canvas.draw_text(8, 16, "Продать древние технологии на черном рынке (+2000 кр., свободный мир).", Color::Grey);
}

pub fn apply_ending_choice(choice: u8, player: &mut PlayerState, log: &mut Vec<String>) -> bool {
    if player.main_quest.scenario == StoryScenario::EventHorizon {
        match choice {
            1 => {
                player.main_quest.completed = true;
                player.ship.credits += 1500;
                for r in &mut player.reputation { *r += 30; }
                player.notes.push("ФИНАЛ: Черная дыра стабилизирована. Сектор спасен.".to_string());
                log.push("ПОБЕДА! Черная дыра нейтрализована (+1500 кр., +30 реп.). Открыт свободный полет!".to_string());
                return true;
            }
            2 => {
                player.main_quest.completed = true;
                player.hero.strength = (player.hero.strength + 3).min(15);
                player.hero.endurance = (player.hero.endurance + 3).min(15);
                player.hero.reaction = (player.hero.reaction + 3).min(15);
                player.hero.psi = (player.hero.psi + 3).min(15);
                player.ship.max_hull += 30;
                player.ship.hull = player.ship.max_hull;
                player.ship.max_fuel += 30;
                player.ship.fuel = player.ship.max_fuel;
                player.notes.push("ФИНАЛ: Энергия сингулярности впитана в корабль и тело.".to_string());
                log.push("ПОБЕДА! Сила сингулярности ваша (+3 статы, +30 HP/бак). Свободный полет!".to_string());
                return true;
            }
            3 => {
                player.main_quest.completed = true;
                player.ship.credits += 3500;
                for r in &mut player.reputation { *r -= 20; }
                player.notes.push("ФИНАЛ: Координаты и технологии проданы синдикатам за 3500 кр.".to_string());
                log.push("ПОБЕДА! Технология продана (+3500 кр.). Вся галактика открыта для фриплея!".to_string());
                return true;
            }
            _ => return false,
        }
    }
    match choice {
        1 => {
            player.main_quest.completed = true;
            player.ship.credits += 1000;
            for r in &mut player.reputation {
                *r += 25;
            }
            player.notes.push("ФИНАЛ: Ядро Древнего ИИ уничтожено. Галактика спасена.".to_string());
            log.push("ПОБЕДА! Ядро уничтожено (+1000 кр., +25 репутации). Открыт свободный полет!".to_string());
            true
        }
        2 => {
            player.main_quest.completed = true;
            player.main_quest.ai_allied = true;
            player.sys_ai = 0;
            player.ship.credits += 500;
            player.hero.strength = (player.hero.strength + 2).min(15);
            player.hero.endurance = (player.hero.endurance + 2).min(15);
            player.hero.reaction = (player.hero.reaction + 2).min(15);
            player.hero.psi = (player.hero.psi + 2).min(15);
            player.notes.push("ФИНАЛ: Код Древнего ИИ подчинен вашей воле.".to_string());
            log.push("ПОБЕДА! Управление перехвачено (+2 ко всем статам, +500 кр.). Свободный полет!".to_string());
            true
        }
        3 => {
            player.main_quest.completed = true;
            player.ship.credits += 2000;
            player.notes.push("ФИНАЛ: Архивы технологий проданы за баснословную сумму.".to_string());
            log.push("ПОБЕДА! Чертежи проданы (+2000 кр.). Вся галактика открыта для фриплея!".to_string());
            true
        }
        _ => false,
    }
}

