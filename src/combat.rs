use crate::options::{tr_log, Lang};
use crossterm::event::KeyCode;
use crossterm::style::Color;
use crate::canvas::Canvas;
use crate::equipment::{ShipShieldKind, SuitKind};
use crate::player::{AugMode, PlayerState};
use crate::world::{Race, SeedRng};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CombatKind {
    Space,
    Personal,
    Rover,
}

pub enum CombatOutcome {
    Ongoing,
    Victory,
    Escaped,
    Defeat,
}

pub struct CombatState {
    pub kind: CombatKind,
    pub enemy_name: String,
    pub enemy_hp: i32,
    pub enemy_max_hp: i32,
    pub enemy_dmg: i32,
    pub is_unknown_ai: bool,
    pub is_en: bool,
    pub boss_tag: Option<u8>, // 1: 5-й ключ, 2: Страж Колыбели, 3: Финальный босс
    pub reward_credits: i32,
    pub combat_log: Vec<String>,
    pub rng: SeedRng,
}

impl CombatState {
    pub fn new_space(seed: u64, _sector_race: Race, ai_revealed: bool, force_ai: bool, is_horizon: bool, is_en: bool) -> Self {
        let mut rng = SeedRng::new(seed);
        let is_ai = force_ai;
        let (name, hp, dmg, reward) = if is_ai {
            let label = match (is_horizon, ai_revealed, is_en) {
                (true, true, true) => "Void Cult Raider",
                (true, false, true) => "Black Fanatic Clipper",
                (true, true, false) => "Рейдер Культа Бездны",
                (true, false, false) => "Черный клипер фанатиков",
                (false, true, true) => "Ancient AI Interceptor",
                (false, false, true) => "Unidentified Black Drone",
                (false, true, false) => "Перехватчик Древнего ИИ",
                (false, false, false) => "Неопознанный черный дрон",
            };
            (label.to_string(), rng.range(50, 80), rng.range(10, 16), rng.range(130, 210))
        } else {
            let p_name = if is_en { "Pirate Corvette «Corsair»" } else { "Пиратский корвет «Корсар»" };
            (p_name.to_string(), rng.range(40, 65), rng.range(8, 13), rng.range(90, 150))
        };

        Self {
            kind: CombatKind::Space,
            enemy_name: name.clone(),
            enemy_hp: hp,
            enemy_max_hp: hp,
            enemy_dmg: dmg,
            is_unknown_ai: is_ai,
            is_en,
            boss_tag: None,
            reward_credits: reward,
            combat_log: vec![if name.is_ascii() { format!("ALERT! Intercepting vessel: {}.", name) } else { if is_en { format!("ALERT! Intercepting vessel: {}.", name) } else { format!("ТРЕВОГА! На курс перехвата вышел: {}.", name) } }],
            rng,
        }
    }

    pub fn new_personal(seed: u64, ai_revealed: bool, is_horizon: bool, quest_completed: bool, is_en: bool) -> Self {
        let mut rng = SeedRng::new(seed);
        let is_ai = !quest_completed && rng.chance(45);
        let (name, hp, dmg, reward) = if is_ai {
            let label = match (is_horizon, ai_revealed, is_en) {
                (true, true, true) => "Void Cult Zealot Acolyte",
                (true, false, true) => "Crimson-Cloaked Cultist",
                (true, true, false) => "Фанатик-аколит Культа Бездны",
                (true, false, false) => "Сектант в багровом плаще",
                (false, true, true) => "AI Assault Synthetic",
                (false, false, true) => "Cloaked Cyber-Agent",
                (false, true, false) => "Штурмовой синтетик ИИ",
                (false, false, false) => "Неизвестный кибер-агент в плаще",
            };
            (label.to_string(), rng.range(42, 65), rng.range(9, 15), rng.range(100, 160))
        } else {
            (if is_en { "Syndicate Mercenary".to_string() } else { "Наемник синдиката".to_string() }, rng.range(35, 55), rng.range(7, 12), rng.range(70, 120))
        };

        Self {
            kind: CombatKind::Personal,
            enemy_name: name.clone(),
            enemy_hp: hp,
            enemy_max_hp: hp,
            enemy_dmg: dmg,
            is_unknown_ai: is_ai,
            is_en,
            boss_tag: None,
            reward_credits: reward,
            combat_log: vec![if is_en { format!("AMBUSH! Path blocked by: {}.", name) } else { format!("ЗАСАДА! Путь преградил: {}.", name) }],
            rng,
        }
    }

    pub fn new_rover(seed: u64, ai_revealed: bool, is_horizon: bool, quest_completed: bool, is_en: bool) -> Self {
        let mut rng = SeedRng::new(seed);
        let spawn_turret = quest_completed || rng.chance(50);
        let name = if spawn_turret {
            if is_en { "Ancient Auto-Turret Bot" } else { "Древний автоматический турель-бот" }
        } else {
            match (is_horizon, ai_revealed, is_en) {
                (true, true, true) => "Void Cult Shock Trooper",
                (true, false, true) => "Armed Cult Marauder",
                (true, true, false) => "Боевой штурмовик Культа Бездны",
                (true, false, false) => "Вооруженный мародер-культист",
                (false, true, true) => "Ancient AI Security Drone",
                (false, false, true) => "Ancient Auto-Turret Bot",
                (false, true, false) => "Охранный дрон Древнего ИИ",
                (false, false, false) => "Древний автоматический турель-бот",
            }
        };
        let hp = rng.range(38, 60);
        let dmg = rng.range(8, 14);
        let reward = rng.range(95, 155);

        Self {
            kind: CombatKind::Rover,
            enemy_name: name.to_string(),
            enemy_hp: hp,
            enemy_max_hp: hp,
            enemy_dmg: dmg,
            is_unknown_ai: !spawn_turret,
            is_en,
            boss_tag: None,
            reward_credits: reward,
            combat_log: vec![if is_en { format!("CONTACT! Emerged from the rocks: {}.", name) } else { format!("КОНТАКТ! Из-за скал вышел: {}.", name) }],
            rng,
        }
    }

    pub fn new_race_boss(seed: u64, r_idx: usize, wave: u8) -> Self {
        let rng = SeedRng::new(seed);
        match r_idx {
            0 => Self {
                kind: CombatKind::Space,
                enemy_name: format!("Пиратский фрегат эскадры ({}/3)", wave),
                enemy_hp: 65, enemy_max_hp: 65, enemy_dmg: 12,
                is_unknown_ai: false, is_en: false, boss_tag: Some(10), reward_credits: 120,
                combat_log: vec![format!("ЭСКАДРА ПИРАТОВ: В бой вступает корабль {}/3!", wave)], rng,
            },
            1 => Self {
                kind: CombatKind::Space,
                enemy_name: "Мятежный крейсер-прототип «Титан»".to_string(),
                enemy_hp: 115, enemy_max_hp: 115, enemy_dmg: 17,
                is_unknown_ai: false, is_en: false, boss_tag: Some(11), reward_credits: 350,
                combat_log: vec!["ПРОТОТИП КИБОРГОВ: Обнаружена цель, открываю огонь!".to_string()], rng,
            },
            2 => Self {
                kind: CombatKind::Personal,
                enemy_name: "Вожак наемников-предателей".to_string(),
                enemy_hp: 95, enemy_max_hp: 95, enemy_dmg: 15,
                is_unknown_ai: false, is_en: false, boss_tag: Some(12), reward_credits: 250,
                combat_log: vec!["ДУЭЛЬ РЕПТИЛОИДОВ: Докажи свою силу в бою!".to_string()], rng,
            },
            3 => Self {
                kind: CombatKind::Rover,
                enemy_name: "Тяжелый робот-терраформер".to_string(),
                enemy_hp: 55, enemy_max_hp: 55, enemy_dmg: 11,
                is_unknown_ai: false, is_en: false, boss_tag: Some(13), reward_credits: 90,
                combat_log: vec!["СБОЙНЫЙ ТЕРРАФОРМЕР: Угроза протоколу!".to_string()], rng,
            },
            _ => Self {
                kind: CombatKind::Personal,
                enemy_name: "Фантом Пустоты (Испытание Псиоников)".to_string(),
                enemy_hp: 100, enemy_max_hp: 100, enemy_dmg: 15,
                is_unknown_ai: true, is_en: false, boss_tag: Some(14), reward_credits: 250,
                combat_log: vec!["ИСПЫТАНИЕ ПУСТОТЫ: Твой разум будет проверен!".to_string()], rng,
            },
        }
    }

    pub fn new_key5_hunter(seed: u64, is_horizon: bool) -> Self {
        let rng = SeedRng::new(seed);
        Self {
            kind: CombatKind::Space,
            enemy_name: if is_horizon { "Ковчег-хранитель Культа Бездны".to_string() } else { "Флагман-охотник Древнего ИИ (Носитель 5-го ключа)".to_string() },
            enemy_hp: 90,
            enemy_max_hp: 90,
            enemy_dmg: 15,
            is_unknown_ai: true,
            is_en: false,
            boss_tag: Some(1),
            reward_credits: 300,
            combat_log: vec!["ПЕРЕХВАТ! Обнаружен носитель 5-го фрагмента памяти!".to_string()],
            rng,
        }
    }

    pub fn new_citadel_guardian(seed: u64, is_horizon: bool) -> Self {
        let rng = SeedRng::new(seed);
        Self {
            kind: CombatKind::Space,
            enemy_name: if is_horizon { "Дредноут Культа «Пожиратель» (Горизонт-0)".to_string() } else { "Крейсер-страж «Левиафан» (Орбита Колыбели)".to_string() },
            enemy_hp: 120,
            enemy_max_hp: 120,
            enemy_dmg: 18,
            is_unknown_ai: true,
            is_en: false,
            boss_tag: Some(2),
            reward_credits: 500,
            combat_log: vec!["ТРЕВОГА! Орбиту Колыбели защищает дредноут Древнего ИИ!".to_string()],
            rng,
        }
    }

    pub fn new_final_boss(seed: u64, is_horizon: bool) -> Self {
        let rng = SeedRng::new(seed);
        Self {
            kind: CombatKind::Personal,
            enemy_name: if is_horizon { "Верховный Пророк Культа Бездны".to_string() } else { "Аватар Архитектора Древнего ИИ".to_string() },
            enemy_hp: 110,
            enemy_max_hp: 110,
            enemy_dmg: 16,
            is_unknown_ai: true,
            is_en: false,
            boss_tag: Some(3),
            reward_credits: 0,
            combat_log: vec!["ЯДРО КОЛЫБЕЛИ: «Ты не остановишь пробуждение, Хранитель...»".to_string()],
            rng,
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, map_w: usize, map_h: usize, player: &PlayerState, lang: Lang) {
        let is_en = lang == Lang::En;
        let title = match self.kind {
            CombatKind::Space => if is_en { "TURN-BASED SPACE COMBAT" } else { "ПОШАГОВЫЙ КОСМИЧЕСКИЙ БОЙ" },
            CombatKind::Personal => if is_en { "PERSONAL TACTICAL FIREFIGHT" } else { "ЛИЧНАЯ ТАКТИЧЕСКАЯ СТЫЧКА" },
            CombatKind::Rover => if is_en { "SURFACE ROVER COMBAT" } else { "БОЙ ВЕЗДЕХОДА НА ПОВЕРХНОСТИ" },
        };
        canvas.draw_box(0, 0, map_w, map_h, title, Color::Red);
        let cx = (map_w as i32) / 2 + 8;
        let sy = 8;
        let logs: String = self.combat_log.iter().rev().take(2).cloned().collect::<Vec<_>>().join(" ");
        let crit = ["КРИТ","CRITICAL","РАКЕТ","MISSILE","ФОРСАЖ","OVERCHARGE"].iter().any(|k| logs.contains(k));
        let psi = logs.contains("ПСИ") || logs.contains("PSI");
        let hit = crit || psi || logs.contains("нанесли") || logs.contains("dealt");
        let shd = ["щит","оборон","маневр","shield","evasive"].iter().any(|k| logs.contains(k));

        if crit { canvas.draw_glow(cx, sy+3, 12, 0.95, 1.4); }
        else if hit { canvas.draw_glow(cx, sy+3, 9, 0.78, 1.5); }
        else if self.boss_tag.is_some() || self.is_unknown_ai { canvas.draw_glow(cx, sy+3, 8, 0.52, 1.55); }
        else { canvas.draw_glow(cx, sy+2, 5, 0.35, 1.65); }

        let pal = [
            ('W', Color::Grey),
            ('C', crate::palette::slot_color(6)),
            ('R', Color::Red),
            ('Y', crate::palette::slot_color(4)),
            ('D', Color::DarkGrey),
            ('M', crate::palette::slot_color(5)),
        ];
        let en_low = self.enemy_name.to_lowercase();
        match self.kind {
            CombatKind::Space => {
                if self.boss_tag.is_some() {
                    canvas.draw_sprite(cx-7, sy-1, &[
                        "......R.R......",
                        "....RRWWWRR....",
                        "..CCRRRRRRRCC..",
                        "RRRRRYYYYYRRRRR",
                        "R.RRRRYYYRRRR.R",
                        "R.CCRRRRRRRCC.R",
                        "..RRRRRRRRRRR..",
                        "...R.Y...Y.R...",
                        ".....Y...Y.....",
                    ], &pal);
                } else if self.is_unknown_ai {
                    canvas.draw_sprite(cx-5, sy, &[
                        ".....D.....",
                        "....DDD....",
                        "..DDDRDDD..",
                        ".DDRRRRRDD.",
                        "DD..DRD..DD",
                        "D....M....D",
                        ".....M.....",
                    ], &pal);
                } else {
                    canvas.draw_sprite(cx-5, sy, &[
                        "....C.C....",
                        "...CWWWC...",
                        ".R.CWWWC.R.",
                        "RRRWWWWWRRR",
                        "R.RRRRRRR.R",
                        "..R.Y.Y.R..",
                        "....Y.Y....",
                    ], &pal);
                }
            }
            CombatKind::Personal => {
                if self.boss_tag == Some(3) {
                    canvas.draw_sprite(cx-4, sy-1, &[
                        "....C....",
                        "...CYC...",
                        "....C....",
                        "..RRRRR..",
                        ".RDRRRDR.",
                        "RRRRWRRRR",
                        "RRRRRRRRR",
                        ".RRRRRRR.",
                        ".RRRRRRR.",
                        "RRRR.RRRR",
                        "RRR...RRR",
                    ], &pal);
                } else if en_low.contains("фантом") || en_low.contains("phantom") {
                    canvas.draw_sprite(cx-3, sy, &[
                        "..CCC..",
                        ".CMMMC.",
                        ".CYMYC.",
                        "..MMM..",
                        ".CMMMC.",
                        "CMMMMMC",
                        ".MMMMM.",
                        "..MMM..",
                        "...M...",
                    ], &pal);
                } else if en_low.contains("культ") || en_low.contains("сектант") || en_low.contains("cult") || en_low.contains("zealot") {
                    canvas.draw_sprite(cx-3, sy, &[
                        "..RRR..",
                        ".RYYYR.",
                        ".RRRRR.",
                        "RRRRRWW",
                        "RRRRRWW",
                        ".RRRRR.",
                        "RRRRRRR",
                        "RRR.RRR",
                        "RR...RR",
                    ], &pal);
                } else if en_low.contains("синтетик") || en_low.contains("кибер") || en_low.contains("synthetic") || en_low.contains("cyber") {
                    canvas.draw_sprite(cx-3, sy, &[
                        "..WWW..",
                        ".WRRRW.",
                        ".WWWWW.",
                        "WWWCWWW",
                        "WWWCWWW",
                        ".WWWWW.",
                        ".WW.WW.",
                        ".WW.WW.",
                        "DD...DD",
                    ], &pal);
                } else {
                    canvas.draw_sprite(cx-3, sy, &[
                        "..DDD..",
                        ".DCCCD.",
                        ".DDDDD.",
                        "CCDDDYY",
                        "CCDDDYY",
                        ".DDDDD.",
                        ".DD.DD.",
                        ".DD.DD.",
                        "GG...GG",
                    ], &[('D',Color::DarkGrey),('C',crate::palette::slot_color(6)),('Y',crate::palette::slot_color(4)),('G',Color::Grey)]);
                }
            }
            CombatKind::Rover => {
                if en_low.contains("турель") || en_low.contains("turret") {
                    canvas.draw_sprite(cx-4, sy, &[
                        "..CC.CC..",
                        "..CC.CC..",
                        ".DDDDDDD.",
                        "DDRRRRRDD",
                        ".DDDDDDD.",
                        "..DD.DD..",
                        "DDDD.DDDD",
                    ], &pal);
                } else if en_low.contains("культ") || en_low.contains("мародер") || en_low.contains("cult") || en_low.contains("marauder") {
                    canvas.draw_sprite(cx-4, sy, &[
                        "...YYY...",
                        "..RRRRR..",
                        ".RRYRYRR.",
                        "RRRRRRRRR",
                        "DDRRRRRDD",
                        "DD.DDD.DD",
                        "DD.....DD",
                    ], &pal);
                } else {
                    canvas.draw_sprite(cx-4, sy, &[
                        "....C....",
                        "..WWCWW..",
                        ".WWRRRWW.",
                        "CWWWWWWWC",
                        ".WW.W.WW.",
                        "WW..W..WW",
                        "DD.....DD",
                    ], &pal);
                }
            }
        }

        if psi { canvas.draw_glow(cx, sy+3, 7, 0.65, 1.5); }
        else if hit {
            let bc = if crit { crate::palette::slot_color(4) } else { crate::palette::slot_color(6) };
            for step in 0..5 {
                canvas.set_pixel(cx-3, sy+5+step, bc);
                canvas.set_pixel(cx+3, sy+5+step, bc);
                if crit { canvas.set_pixel(cx, sy+5+step, crate::palette::slot_color(7)); }
            }
        }

        canvas.draw_text(4, 3, &if is_en { format!("Enemy: {}", tr_log(&self.enemy_name, lang)) } else { format!("Противник: {}", self.enemy_name) }, Color::Red);
        canvas.draw_text(4, 4, &if is_en { format!("Hull / HP: {}/{}", self.enemy_hp.max(0), self.enemy_max_hp) } else { format!("Прочность / HP: {}/{}", self.enemy_hp.max(0), self.enemy_max_hp) }, Color::Yellow);

        let bw = 26usize;
        let ef = ((bw as f32) * (self.enemy_hp.max(0) as f32 / self.enemy_max_hp.max(1) as f32)).round() as usize;
        let ec = if self.enemy_hp * 2 > self.enemy_max_hp { crate::palette::slot_color(4) } else { Color::Red };
        for bx in 0..bw { canvas.set_pixel(4+bx as i32, 10, if bx < ef { ec } else { crate::palette::slot_color(1) }); }

        let (php, pmax, ginfo) = match self.kind {
            CombatKind::Space => (player.ship.hull, player.ship.max_hull, if is_en { format!("Dmg: {} | Shield: {}", player.ship_gear.weapon_damage(), player.ship_gear.defense()) } else { format!("Урон: {} | Щит: {}", player.ship_gear.weapon_damage(), player.ship_gear.defense()) }),
            CombatKind::Personal => (player.hero.health, player.hero.max_health, if is_en { format!("Dmg: {} | Armor: {}", player.hero_gear.total_weapon_damage()+player.hero.strength, player.hero_gear.total_defense()) } else { format!("Урон: {} | Защита: {}", player.hero_gear.total_weapon_damage()+player.hero.strength, player.hero_gear.total_defense()) }),
            CombatKind::Rover => (player.ship.rover_charge, player.ship.rover_max_charge, if is_en { format!("Dmg: {} | Shield: {}", player.rover_gear.damage(), player.rover_gear.defense()) } else { format!("Урон: {} | Щит: {}", player.rover_gear.damage(), player.rover_gear.defense()) }),
        };
        let pf = ((bw as f32) * (php.max(0) as f32 / pmax.max(1) as f32)).round() as usize;
        let pc = if php * 5 > pmax * 2 { crate::palette::slot_color(6) } else { Color::Red };
        for bx in 0..bw { canvas.set_pixel(4+bx as i32, 18, if bx < pf { pc } else { crate::palette::slot_color(1) }); }

        canvas.draw_text(4, 10, &if is_en { format!("Your status: {}/{} ({})", php, pmax, ginfo) } else { format!("Ваше состояние: {}/{} ({})", php, pmax, ginfo) }, Color::Green);
        canvas.draw_text(4, 12, if is_en { "── COMBAT LOG ─────────────────────────────" } else { "── ХОД СРАЖЕНИЯ ───────────────────────────" }, Color::DarkGrey);
        for (i, line) in self.combat_log.iter().rev().take(4).rev().enumerate() { canvas.draw_text_clipped(4, 13+i, map_w.saturating_sub(8), &tr_log(line, lang), Color::Grey); }

        let act3 = match self.kind {
            CombatKind::Space => if let (Some(m), cnt) = (player.ship_gear.missile_type, player.ship_gear.missile_count) { if cnt > 0 { if is_en { format!("[3] Fire: {} (dmg {}, left {}/3)", m.stats_lang(lang).0, m.stats_lang(lang).1, cnt) } else { format!("[3] Пуск: {} (урон {}, ост. {}/3)", m.stats().0, m.stats().1, cnt) } } else if is_en { "[3] Evasive maneuver (no missiles left)".into() } else { "[3] Противозенитный маневр (ракеты кончились)".into() } } else if is_en { "[3] Evasive maneuver (-60% damage)".into() } else { "[3] Противозенитный маневр (-60% урона)".into() },
            CombatKind::Personal => if player.hero.aug_mode == AugMode::PsiCrystals { if is_en { "[3] Psi-pulse (Psi dmg piercing armor)".into() } else { "[3] Пси-импульс (урон от Пси сквозь броню)".into() } } else if is_en { "[3] Take cover / raise shield (-60% damage)".into() } else { "[3] Глухая оборона щитом/укрытием (-60% урона)".into() },
            CombatKind::Rover => if is_en { "[3] Weapon overcharge (+40% dmg, -5% battery)".into() } else { "[3] Форсаж орудия (+40% урона, -5% заряда батареи)".into() },
        };
        canvas.draw_text(4, map_h.saturating_sub(8), if is_en { "[1] Standard volley / shot" } else { "[1] Стандартный залп / выстрел" }, Color::Cyan);
        canvas.draw_text(4, map_h.saturating_sub(6), if is_en { "[2] Aimed attack (high damage, miss risk)" } else { "[2] Прицельная атака (высокий урон, риск промаха)" }, Color::Yellow);
        canvas.draw_text(4, map_h.saturating_sub(4), &act3, Color::Magenta);
        canvas.draw_text(4, map_h.saturating_sub(2), if is_en { "[4] Attempt to retreat (depends on Reaction)" } else { "[4] Попытка выйти из боя (зависит от Реакции)" }, Color::Grey);
    }
    pub fn handle_key(
        &mut self,
        code: KeyCode,
        player: &mut PlayerState,
        turn: &mut u32,
        global_log: &mut Vec<String>,
    ) -> CombatOutcome {
        let action = match code {
            KeyCode::Char('1') => 1,
            KeyCode::Char('2') => 2,
            KeyCode::Char('3') => 3,
            KeyCode::Char('4') => 4,
            _ => return CombatOutcome::Ongoing,
        };

        *turn += 1;
        let mut defense_mult = 1.0_f32;
        let base_atk = match self.kind {
            CombatKind::Space => player.ship_gear.weapon_damage() + (player.hero.reaction / 2),
            CombatKind::Personal => player.hero_gear.total_weapon_damage() + player.hero.strength,
            CombatKind::Rover => player.rover_gear.damage() + (player.hero.reaction / 2),
        };

        match action {
            1 => {
                let dmg = (base_atk + self.rng.range(-2, 3)).max(2);
                self.enemy_hp -= dmg;
                self.combat_log.push(if self.is_en { format!("You dealt {} damage.", dmg) } else { format!("Вы нанесли {} ед. урона.", dmg) });
            }
            2 => {
                let hit_chance = (55 + player.hero.reaction * 4).min(92);
                if self.rng.chance(hit_chance) {
                    let dmg = (base_atk as f32 * 1.6) as i32;
                    self.enemy_hp -= dmg;
                    self.combat_log.push(if self.is_en { format!("CRITICAL HIT! Dealt {} damage.", dmg) } else { format!("КРИТИЧЕСКОЕ ПОПАДАНИЕ! Урон: {} ед.", dmg) });
                } else {
                    self.combat_log.push(if self.is_en { "Miss! Enemy evaded your shot.".to_string() } else { "Промах! Противник уклонился от выстрела.".to_string() });
                }
            }
            3 => match self.kind {
                CombatKind::Space => {
                    if let Some(m) = player.ship_gear.missile_type {
                        if player.ship_gear.missile_count > 0 {
                            player.ship_gear.missile_count -= 1;
                            let m_dmg = m.stats().1;
                            self.enemy_hp -= m_dmg;
                            self.combat_log.push(if self.is_en { format!("MISSILE LAUNCH! {} dealt {} damage!", m.stats_lang(Lang::En).0, m_dmg) } else { format!("ПУСК РАКЕТЫ! {} нанесла {} урона!", m.stats().0, m_dmg) });
                        } else {
                            defense_mult = 0.4;
                            self.combat_log.push(if self.is_en { "Out of missiles — performed evasive maneuver.".to_string() } else { "Ракет нет — выполнен защитный маневр.".to_string() });
                        }
                    } else {
                        defense_mult = 0.4;
                        self.combat_log.push(if self.is_en { "Performed evasive maneuver.".to_string() } else { "Выполнен противозенитный маневр.".to_string() });
                    }
                }
                CombatKind::Personal => {
                    if player.hero.aug_mode == AugMode::PsiCrystals {
                        let psi_dmg = 10 + player.hero.psi * 3;
                        self.enemy_hp -= psi_dmg;
                        self.combat_log.push(if self.is_en { format!("PSI-PULSE! Mental strike dealt {} damage.", psi_dmg) } else { format!("ПСИ-ИМПУЛЬС! Ментальный удар нанес {} урона.", psi_dmg) });
                    } else {
                        defense_mult = 0.4;
                        self.combat_log.push(if self.is_en { "You raised your shield and took cover.".to_string() } else { "Вы укрылись за щитом и заняли оборону.".to_string() });
                    }
                }
                CombatKind::Rover => {
                    if player.ship.rover_charge >= 5 {
                        player.ship.rover_charge -= 5;
                        let dmg = (base_atk as f32 * 1.4) as i32;
                        self.enemy_hp -= dmg;
                        self.combat_log.push(if self.is_en { format!("OVERCHARGE! Heavy shot dealt {} damage.", dmg) } else { format!("ФОРСАЖ ОРУДИЯ! Мощный выстрел нанес {} урона.", dmg) });
                    } else {
                        self.combat_log.push(if self.is_en { "Not enough battery charge to overcharge!".to_string() } else { "Недостаточно заряда батареи для форсажа!".to_string() });
                    }
                }
            },
            4 => {
                if self.boss_tag.unwrap_or(0) >= 10 {
                    self.combat_log.push(if self.is_en { "Retreat is impossible during a faction trial!".to_string() } else { "В спецзадании расы отступление невозможно!".to_string() });
                    return CombatOutcome::Ongoing;
                }
                let esc_chance = (40 + player.hero.reaction * 5).min(85);
                if self.rng.chance(esc_chance) {
                    global_log.push("Вам удалось выйти из боя!".to_string());
                    return CombatOutcome::Escaped;
                } else {
                    self.combat_log.push(if self.is_en { "Retreat blocked! Enemy cut off your escape.".to_string() } else { "Отступление сорвано! Враг блокирует отход.".to_string() });
                }
            }
            _ => {}
        }

        if self.enemy_hp <= 0 {
            player.ship.credits += self.reward_credits;
            let xp_gain = if self.boss_tag.is_some() { 180 } else { 65 };
            player.add_xp(xp_gain, player.hero.max_level, self.is_en, global_log);
            if self.kind == CombatKind::Space && self.boss_tag.is_none() {
                if self.is_unknown_ai {
                    player.sys_ai = player.sys_ai.saturating_sub(1);
                } else {
                    player.sys_pirates = player.sys_pirates.saturating_sub(1);
                }
            }
            global_log.push(if self.is_en { format!("VICTORY! {} destroyed (+{} cr.).", self.enemy_name, self.reward_credits) } else { format!("ПОБЕДА! {} уничтожен (+{} кр.).", self.enemy_name, self.reward_credits) });

            if let Some(pos) = player.contracts.iter().position(|c| c.title.contains("Уничтожить")) {
                let c = player.contracts.remove(pos);
                player.ship.credits += c.reward;
                global_log.push(format!("КОНТРАКТ ВЫПОЛНЕН: {} (+{} кр.)!", c.title, c.reward));
            }
if player.cargo_free() >= 1 {
    player.ship.scrap_tons += 1;
    global_log.push("В трюм собран 1 т ценного лома (можно продать на Бирже).".to_string());
}
            if self.is_unknown_ai && !player.main_quest.ai_revealed {
                player.main_quest.ai_revealed = true;
                player.notes.push(if player.main_quest.scenario == crate::options::StoryScenario::EventHorizon { "COMBAT ANALYSIS: Wreckage belongs to the Void Cult!".to_string() } else { "БОЕВОЙ АНАЛИЗ: Обломки принадлежат Древнему ИИ!".to_string() });
                global_log.push("СЮЖЕТ: В обломках найден процессор Древнего ИИ!".to_string());
            }
            match self.boss_tag {
                Some(1) => {
                    player.main_quest.keys_collected[4] = true;
                    player.notes.push("Сектор Инсектоидов: из обломков флагмана извлечен 5-й фрагмент!".to_string());
                    global_log.push(format!("СЮЖЕТ: Добыт 5-й фрагмент памяти! ({}/5)", player.main_quest.keys_count()));
                    if player.main_quest.keys_count() == 5 {
                        player.main_quest.stage = 3;
                        global_log.push("АКТ III: Все 5 фрагментов собраны! На карте открыта система 'Колыбель'!".to_string());
                    }
                }
                Some(2) => {
                    player.main_quest.guardian_defeated = true;
                    global_log.push("Орбитальная оборона Колыбели прорвана! Теперь можно высадиться на станцию [E].".to_string());
                }
                Some(3) => {
                    global_log.push("Аватар Архитектора повержен! Путь к главному терминалу Ядра открыт.".to_string());
                }
                Some(10) => {
                    player.race_quests.progress[0] += 1;
                    global_log.push(format!("ЗАДАНИЕ ЛЮДЕЙ: Уничтожен пират эскадры ({}/3)!", player.race_quests.progress[0]));
                    if player.race_quests.progress[0] >= 3 {
                        global_log.push("Эскадра разбита! Заберите щит «Эгида Терры» в Администрации Людей!".to_string());
                    }
                }
                Some(11) => {
                    player.race_quests.progress[1] = 1;
                    global_log.push("ЗАДАНИЕ КИБОРГОВ: Крейсер уничтожен! Заберите пушку «Сингулярность» в Администрации!".to_string());
                }
                Some(12) => {
                    player.race_quests.progress[2] = 1;
                    global_log.push("ЗАДАНИЕ РЕПТИЛОИДОВ: Вожак повержен! Заберите «Чешую Ящера» в Администрации!".to_string());
                }
                Some(13) => {
                    player.race_quests.progress[3] += 1;
                    global_log.push(format!("ЗАДАНИЕ ИНСЕКТОИДОВ: Уничтожен робот ({}/5)!", player.race_quests.progress[3]));
                    if player.race_quests.progress[3] >= 5 {
                        global_log.push("Планета зачищена! Заберите Гео-инкубатор в Администрации Инсектоидов!".to_string());
                    }
                }
                Some(14) => {
                    player.race_quests.progress[4] = 1;
                    global_log.push("ЗАДАНИЕ ПСИОНИКОВ: Испытание пройдено! Заберите «Пси-маяк» в Администрации!".to_string());
                }
                _ => {}
            }

            return CombatOutcome::Victory;
        }

        // Ответный удар врага с учетом щитов и скафандра
        let dodge_chance = (player.hero.reaction * 3).min(35);
        if self.rng.chance(dodge_chance) {
            self.combat_log.push(if self.enemy_name.is_ascii() { "You evaded the counter-attack!".to_string() } else { "Вы уклонились от ответной атаки!".to_string() });
        } else {
            let armor = match self.kind {
                CombatKind::Space => player.ship_gear.defense(),
                CombatKind::Personal => player.hero_gear.total_defense() + (player.hero.endurance / 2),
                CombatKind::Rover => player.rover_gear.defense(),
            };
            let raw = (self.enemy_dmg + self.rng.range(-2, 3) - armor).max(1);
            let final_dmg = ((raw as f32) * defense_mult).round().max(1.0) as i32;

            match self.kind {
                CombatKind::Space => {
                    let dmg_after_pct = if player.ship_gear.shield == Some(ShipShieldKind::TerraAegis) {
                        ((final_dmg as f32) * 0.75).round().max(1.0) as i32
                    } else {
                        final_dmg
                    };
                    player.ship.hull = (player.ship.hull - dmg_after_pct).max(0);
                    self.combat_log.push(if self.is_en { format!("Ship hit! Took {} damage (shield -{}).", final_dmg, armor) } else { format!("Попадание по кораблю! Получено {} урона (щит -{}).", final_dmg, armor) });
                    if player.ship.hull == 0 {
                        player.ship.hull = 25;
                        player.ship.credits = (player.ship.credits - 50).max(0);
                        global_log.push("КАТАСТРОФА: Корабль подбит! Спасательная капсула доставила вас в док.".to_string());
                        return CombatOutcome::Defeat;
                    }
                }
                CombatKind::Personal => {
                    player.hero.health = (player.hero.health - final_dmg).max(0);
                    if player.hero.health > 0 && player.hero_gear.suit == Some(SuitKind::AncientScale) {
                        player.hero.health = (player.hero.health + 5).min(player.hero.max_health);
                        self.combat_log.push("Чешуя Древнего Ящера восстановила +5 HP.".to_string());
                    }
                    self.combat_log.push(format!("Вы ранены (-{} HP, броня поглотила {}).", final_dmg, armor));
                    if player.hero.health == 0 {
                        player.hero.health = 30;
                        player.ship.credits = (player.ship.credits - 40).max(0);
                        global_log.push("ВЫ РАНЕНЫ: Меддроны эвакуировали вас в Космопорт (-40 кр.).".to_string());
                        return CombatOutcome::Defeat;
                    }
                }
                CombatKind::Rover => {
                    player.ship.rover_charge = (player.ship.rover_charge - final_dmg).max(0);
                    self.combat_log.push(if self.is_en { format!("Rover hit! Battery -{}% (shield -{}).", final_dmg, armor) } else { format!("Удар по вездеходу (-{}% заряда, щит -{}).", final_dmg, armor) });
                    if player.ship.rover_charge == 0 {
                        player.ship.rover_charge = player.ship.rover_max_charge;
                        player.hero.health = (player.hero.health - 15).max(1);
                        global_log.push("АВАРИЯ: Вездеход подбит! Эвакуация на корабль (-15 HP).".to_string());
                        return CombatOutcome::Defeat;
                    }
                }
            }
        }

        CombatOutcome::Ongoing
    }
}

