use crossterm::style::Color;
use crate::canvas::Canvas;
use crate::options::{tr_log, Lang, StoryScenario};
use crate::player::{AugMode, PlayerState, RightTab};
use crate::world::{Galaxy, Race};

pub const RIGHT_PANEL_W: usize = 47;
pub const BOTTOM_PANEL_H: usize = 7;

pub fn draw_right_panel(
    canvas: &mut Canvas,
    map_w: usize,
    map_h: usize,
    turn: u32,
    player: &PlayerState,
    galaxy: &Galaxy,
    cols: usize,
    rows: usize,
    lang: Lang,
    max_level: u8,
) {
    canvas.draw_box(map_w, 0, RIGHT_PANEL_W, map_h, if lang == Lang::En { "ONBOARD COMPUTER" } else { "БОРТОВОЙ КОМПЬЮТЕР" }, Color::DarkCyan);
    let rx = map_w + 2;
    let text_w = RIGHT_PANEL_W - 4; // 43 символа внутри рамки

    let tabs = [
        (RightTab::Main, if lang == Lang::En { "[1]Ship" } else { "[1]Борт" }),
        (RightTab::MainQuest, if lang == Lang::En { "[2]Story" } else { "[2]Сюжет" }),
        (RightTab::Contracts, if lang == Lang::En { "[3]Jobs" } else { "[3]Контр" }),
        (RightTab::Notes, if lang == Lang::En { "[4]Notes" } else { "[4]Записи" }),
        (RightTab::Factions, if lang == Lang::En { "[5]Races" } else { "[5]Расы" }),
    ];

    let mut tx = rx;
    for (tab, label) in tabs {
        let color = if player.active_tab == tab { Color::Yellow } else { Color::DarkGrey };
        canvas.draw_text(tx, 1, label, color);
        tx += label.chars().count() + 1;
    }
    canvas.draw_text(rx, 2, "───────────────────────────────────────────", Color::DarkGrey);

    let sys = &galaxy.systems[player.ship.system_id];

    match player.active_tab {
        RightTab::Main => {
            canvas.draw_text(rx, 3, &if lang == Lang::En { format!("Turn: {:<5} Credits: {} cr.", turn, player.ship.credits) } else { format!("Ход: {:<6} Кредиты: {} кр.", turn, player.ship.credits) }, Color::Yellow);

            canvas.draw_text(rx, 4, if lang == Lang::En { "── SHIP & ROVER ───────────────────────────" } else { "── КОРАБЛЬ И ВЕЗДЕХОД ─────────────────────" }, Color::DarkGrey);
            let hull_col = if player.ship.hull < 50 { Color::Red } else { Color::Green };
            canvas.draw_text(
                rx,
                5,
                &if lang == Lang::En { format!("Hull: {}/{}    Fuel: {}/{}", player.ship.hull, player.ship.max_hull, player.ship.fuel, player.ship.max_fuel) } else { format!("Корпус: {}/{}  Топл: {}/{}", player.ship.hull, player.ship.max_hull, player.ship.fuel, player.ship.max_fuel) },
                hull_col,
            );
            let none_s = if lang == Lang::En { "None" } else { "Нет" };
            let s_wpn = player.ship_gear.weapon.map(|w| {
                let star = if w == crate::equipment::ShipWeaponKind::Singularity { "★ " } else { "" };
                format!("{}{} ({})", star, w.stats_lang(lang).0, w.stats_lang(lang).1)
            }).unwrap_or_else(|| none_s.to_string());
            let s_shd = player.ship_gear.shield.map(|s| {
                let star = if s == crate::equipment::ShipShieldKind::TerraAegis { "★ " } else { "" };
                format!("{}{} ({})", star, s.stats_lang(lang).0, s.stats_lang(lang).1)
            }).unwrap_or_else(|| none_s.to_string());
            canvas.draw_text_clipped(rx, 6, text_w, &if lang == Lang::En { format!("Weapon: {}", s_wpn) } else { format!("Орудие: {}", s_wpn) }, Color::Cyan);
            canvas.draw_text_clipped(rx, 7, text_w, &if lang == Lang::En { format!("Shield: {}", s_shd) } else { format!("Щит: {}", s_shd) }, Color::Cyan);

            let msl_str = match (player.ship_gear.missile_type, player.ship_gear.missile_count) {
                (Some(m), cnt) if cnt > 0 => format!("{} ({}/3)", m.stats_lang(lang).0, cnt),
                _ => if lang == Lang::En { "Empty (0/3)".to_string() } else { "Пусто (0/3)".to_string() },
            };
            canvas.draw_text_clipped(rx, 8, text_w, &if lang == Lang::En { format!("Cargo: {}/{}t (Ore:{}t Scrap:{}t)", player.cargo_used(), player.ship.cargo_max, player.ship.ore_tons, player.ship.scrap_tons) } else { format!("Трюм: {}/{} т (Руда:{}т Лом:{}т)", player.cargo_used(), player.ship.cargo_max, player.ship.ore_tons, player.ship.scrap_tons) }, Color::Yellow);
            let debt_str = if player.ship.bank_debt > 0 { if lang == Lang::En { format!(" | Debt: {} cr.", player.ship.bank_debt) } else { format!(" | Долг: {} кр.", player.ship.bank_debt) } } else { String::new() };
            canvas.draw_text_clipped(rx, 9, text_w, &if lang == Lang::En { format!("Rover: {}/{}% (Dmg:{} Def:{})", player.ship.rover_charge, player.ship.rover_max_charge, player.rover_gear.damage(), player.rover_gear.defense()) } else { format!("Вездеход: {}/{}% (Урон:{} Защ:{})", player.ship.rover_charge, player.ship.rover_max_charge, player.rover_gear.damage(), player.rover_gear.defense()) }, Color::White);
            canvas.draw_text_clipped(rx, 10, text_w, &if lang == Lang::En { format!("Missiles: {}{}", msl_str, debt_str) } else { format!("Ракеты: {}{}", msl_str, debt_str) }, if player.ship.bank_debt > 0 { Color::Red } else { Color::Grey });

            canvas.draw_text(rx, 11, if lang == Lang::En { "── PILOT & GEAR ───────────────────────────" } else { "── ПИЛОТ И СНАРЯЖЕНИЕ ─────────────────────" }, Color::DarkGrey);
            canvas.draw_text(rx, 12, &if lang == Lang::En { format!("HP: {}/{}  STR:{} END:{} REA:{} PSI:{}", player.hero.health, player.hero.max_health, player.hero.strength, player.hero.endurance, player.hero.reaction, player.hero.psi) } else { format!("Здор: {}/{}  Сил:{} Вын:{} Реак:{} Пси:{}", player.hero.health, player.hero.max_health, player.hero.strength, player.hero.endurance, player.hero.reaction, player.hero.psi) }, Color::Green);
            let no_suit = if lang == Lang::En { "No suit" } else { "Без скафандра" };
            let suit_star = if player.hero_gear.suit == Some(crate::equipment::SuitKind::AncientScale) { "★ " } else { "" };
            let suit_name = player.hero_gear.suit.map(|s| s.stats_lang(lang).0).unwrap_or(no_suit);
            canvas.draw_text_clipped(rx, 13, text_w, &if lang == Lang::En { format!("Armor: {}{} (Total Def: {})", suit_star, suit_name, player.hero_gear.total_defense()) } else { format!("Броня: {}{} (Общ. защ: {})", suit_star, suit_name, player.hero_gear.total_defense()) }, Color::White);

            let empty_h = if lang == Lang::En { "Empty".to_string() } else { "Пусто".to_string() };
            let fmt_slot = |item: Option<crate::equipment::HandItem>| -> String {
                match item {
                    None => empty_h.clone(),
                    Some(crate::equipment::HandItem::Weapon(w)) => {
                        let st = w.stats_lang(lang);
                        if st.1 == 2 { if lang == Lang::En { format!("{} [2H, Dmg {}]", st.0, st.2) } else { format!("{} [2р, Урон {}]", st.0, st.2) } }
                        else if lang == Lang::En { format!("{} (Dmg {})", st.0, st.2) } else { format!("{} (Урон {})", st.0, st.2) }
                    }
                    Some(crate::equipment::HandItem::Shield(s)) => if lang == Lang::En { format!("{} (Def +{})", s.stats_lang(lang).0, s.stats_lang(lang).1) } else { format!("{} (Защ +{})", s.stats_lang(lang).0, s.stats_lang(lang).1) },
                }
            };
            let left_str = if lang == Lang::En { format!("Left hand: {}", fmt_slot(player.hero_gear.left_hand)) } else { format!("Левая рука: {}", fmt_slot(player.hero_gear.left_hand)) };
            let right_str = if matches!(player.hero_gear.left_hand, Some(crate::equipment::HandItem::Weapon(w)) if w.stats().1 == 2) {
                if lang == Lang::En { "Right hand: [Occupied by 2H]".to_string() } else { "Правая рука: [Занята 2р]".to_string() }
            } else if lang == Lang::En { format!("Right hand: {}", fmt_slot(player.hero_gear.right_hand)) } else { format!("Правая рука: {}", fmt_slot(player.hero_gear.right_hand)) };
            let tot_dmg = if lang == Lang::En { format!("Total hands dmg: {} (+{} STR)", player.hero_gear.total_weapon_damage(), player.hero.strength) } else { format!("Общий урон рук: {} (+{} Сил)", player.hero_gear.total_weapon_damage(), player.hero.strength) };
            canvas.draw_text_clipped(rx, 14, text_w, &left_str, Color::Yellow);
            canvas.draw_text_clipped(rx, 15, text_w, &right_str, Color::Yellow);
            canvas.draw_text_clipped(rx, 16, text_w, &tot_dmg, Color::Cyan);

            let slots = player.hero.installed_augs.len();
            let full_mod = if player.hero.stat_points > 0 {
                if lang == Lang::En { format!("Lv:{}/{} [U: +{} PTS!] | Slots: {}/3", player.hero.level, max_level, player.hero.stat_points, slots) } else { format!("Ур:{}/{} [U: +{} ОЧКО!] | Слоты: {}/3", player.hero.level, max_level, player.hero.stat_points, slots) }
            } else if lang == Lang::En { format!("Lv:{}/{} (XP:{}/300) | Slots: {}/3", player.hero.level, max_level, player.hero.xp, slots) } else { format!("Ур:{}/{} (XP:{}/300) | Слоты: {}/3", player.hero.level, max_level, player.hero.xp, slots) };
            canvas.draw_text_clipped(rx, 17, text_w, &full_mod, if player.hero.stat_points > 0 { Color::Yellow } else { Color::Magenta });

            let mut relics: Vec<String> = Vec::new();
            if player.race_quests.has_terraformer {
                relics.push(if lang == Lang::En { "★ Geo-Incubator -> [T] on barren planet".to_string() } else { "★ Гео-инкубатор -> [T] на мёртвой планете".to_string() });
            } else if player.race_quests.colony.is_some() {
                relics.push(if lang == Lang::En { "★ Swarm Colony Established [Active]".to_string() } else { "★ Колония Роя основана [Активно]".to_string() });
            }
            if player.race_quests.has_psi_beacon {
                let cd_txt = if turn < player.race_quests.teleport_last_turn + 50 && player.race_quests.teleport_last_turn > 0 {
                    let left = (player.race_quests.teleport_last_turn + 50) - turn;
                    if lang == Lang::En { format!("CD {}t", left) } else { format!("КД {}х", left) }
                } else if lang == Lang::En { "Ready".to_string() } else { "Готов".to_string() };
                relics.push(if lang == Lang::En { format!("★ Void Psi-Beacon -> [T] in space ({})", cd_txt) } else { format!("★ Пси-маяк Бездны -> [T] в космосе ({})", cd_txt) });
            }

            let mut cur_y = 18;
            if !relics.is_empty() {
                canvas.draw_text(rx, cur_y, if lang == Lang::En { "── UNIQUE RELICS ──────────────────────────" } else { "── УНИКАЛЬНЫЕ РЕЛИКВИИ ────────────────────" }, Color::Yellow);
                cur_y += 1;
                for r_line in relics {
                    if cur_y >= map_h - 3 { break; }
                    canvas.draw_text_clipped(rx, cur_y, text_w, &r_line, Color::Cyan);
                    cur_y += 1;
                }
            }

            if cur_y < map_h - 2 {
                canvas.draw_text(rx, cur_y, if lang == Lang::En { "── SYSTEM PLANETS ─────────────────────────" } else { "── ПЛАНЕТЫ СИСТЕМЫ ────────────────────────" }, Color::DarkGrey);
                cur_y += 1;
                for (idx, p) in sys.planets.iter().enumerate() {
                    if cur_y + idx >= map_h - 1 { break; }
                    let kind_txt = if p.inhabited { if lang == Lang::En { "City" } else { "Город" } } else if lang == Lang::En { "Barren" } else { "Необитаема" };
                    let p_col = if p.inhabited { Color::Green } else { Color::Grey };
                    canvas.draw_text_clipped(rx, cur_y + idx, text_w, &format!("• {} [{}]", p.name, kind_txt), p_col);
                }
            }

        }

        RightTab::MainQuest => {
            let is_hz = player.main_quest.scenario == StoryScenario::EventHorizon;
            let q_title = match (player.main_quest.scenario, player.main_quest.completed, player.main_quest.stage, lang == Lang::En) {
                (StoryScenario::EchoProtocol, true, _, true) => "PROTOCOL ECHO (COMPLETED)",
                (StoryScenario::EchoProtocol, false, 1, true) => "WHO AM I? (Act I)",
                (StoryScenario::EchoProtocol, false, 2, true) => "MEMORY SHARDS (Act II)",
                (StoryScenario::EchoProtocol, false, _, true) => "CRADLE OF SILENCE (Act III)",
                (StoryScenario::EventHorizon, true, _, true) => "EVENT HORIZON (COMPLETED)",
                (StoryScenario::EventHorizon, false, 1, true) => "FIRST WAVE (Act I)",
                (StoryScenario::EventHorizon, false, 2, true) => "PACT OF FIVE (Act II)",
                (StoryScenario::EventHorizon, false, _, true) => "POINT OF NO RETURN (Act III)",
                _ => player.main_quest.title(),
            };
            canvas.draw_text(rx, 3, q_title, Color::Yellow);
            let status = if player.main_quest.completed { if lang == Lang::En { "Status: COMPLETED (Free Flight)" } else { "Статус: ЗАВЕРШЕНО (Свободный полет)" } } else if lang == Lang::En { "Status: IN PROGRESS" } else { "Статус: В ПРОЦЕССЕ" };
            canvas.draw_text(rx, 4, status, Color::Cyan);
            canvas.draw_text(rx, 6, if lang == Lang::En { "── CLUES & OBJECTIVES ─────────────────────" } else { "── ЗАЦЕПКИ И ПОДСКАЗКИ ────────────────────" }, Color::DarkGrey);
            let mut row = 7;
            let t = player.main_quest.target_systems;

            if player.main_quest.stage == 1 {
                if is_hz {
                    let s1 = if lang == Lang::En {
                        if player.main_quest.brain_scanned { "[+] Gravity probe placed in rift (Ω)".to_string() } else { format!("[ ] Place probe in ruins (Ω): {}", galaxy.systems[t[0]].name) }
                    } else if player.main_quest.brain_scanned { "[+] Грави-зонд установлен в разломе (Ω)".to_string() } else { format!("[ ] Поставить зонд в руинах (Ω): {}", galaxy.systems[t[0]].name) };
                    let s2 = if lang == Lang::En { "[ ] Submit readings at Science Center" } else { "[ ] Передать замеры в Научный центр" };
                    let desc = if lang == Lang::En { "An artificial black hole is expanding. Collect gravity readings from the surface." } else { "Искусственная черная дыра растет. Нужны замеры аномалии с поверхности." };
                    canvas.draw_text_clipped(rx, row, text_w, &s1, if player.main_quest.brain_scanned { Color::Green } else { Color::White });
                    canvas.draw_text_clipped(rx, row + 1, text_w, s2, Color::Grey);
                    row += 3;
                    row += canvas.draw_text_wrapped(rx, row, text_w, desc, Color::DarkGrey) + 1;
                } else {
                    let s1 = if lang == Lang::En {
                        if player.main_quest.ship_repaired { "[+] Ship hull repaired" } else { "[ ] Repair hull at Spaceport (>=60%)" }
                    } else if player.main_quest.ship_repaired { "[+] Корпус корабля восстановлен" } else { "[ ] Починить корпус в Космопорте (>=60%)" };
                    let s2 = if lang == Lang::En {
                        if player.main_quest.brain_scanned { "[+] Neural scan completed" } else { "[ ] Scan memory at Medbay / Psi-Hall" }
                    } else if player.main_quest.brain_scanned { "[+] Нейросканирование проведено" } else { "[ ] Проверить память в Медблоке / Пси-зале" };
                    let s3 = if lang == Lang::En { "[ ] Decrypt black box at Science Center" } else { "[ ] Расшифровать черный ящик в Науке" };
                    canvas.draw_text_clipped(rx, row, text_w, s1, if player.main_quest.ship_repaired { Color::Green } else { Color::White });
                    canvas.draw_text_clipped(rx, row + 1, text_w, s2, if player.main_quest.brain_scanned { Color::Green } else { Color::White });
                    canvas.draw_text_clipped(rx, row + 2, text_w, s3, Color::Grey);
                    row += 4;
                    canvas.draw_text_wrapped(rx, row, text_w, if lang == Lang::En { "Only the cipher 'STARGREP' and plasma burn marks remain in memory." } else { "В памяти уцелел только код 'STARGREP' и следы вражеского обстрела." }, Color::DarkGrey);
                }
            } else if player.main_quest.stage == 2 {
                let lbl = match (is_hz, lang == Lang::En) {
                    (true, true) => format!("Stabilizer Components: {}/5", player.main_quest.keys_count()),
                    (true, false) => format!("Компоненты Стабилизатора: {}/5", player.main_quest.keys_count()),
                    (false, true) => format!("Memory Shards Collected: {}/5", player.main_quest.keys_count()),
                    (false, false) => format!("Собрано фрагментов: {}/5", player.main_quest.keys_count()),
                };
                canvas.draw_text(rx, row, &lbl, Color::Magenta);
                row += 2;
                let hints = match (is_hz, lang == Lang::En) {
                    (true, true) => [
                        format!("1. Reactor (barren planet): {}", galaxy.systems[t[0]].name),
                        format!("2. Core (Cyborgs, Science): {}", galaxy.systems[t[1]].name),
                        format!("3. Alloy (Reptilians, B.Market): {}", galaxy.systems[t[2]].name),
                        format!("4. Neutralizer (Psionics): {}", galaxy.systems[t[3]].name),
                        format!("5. Focuser (Insectoids): {}", galaxy.systems[t[4]].name),
                    ],
                    (true, false) => [
                        format!("1. Реактор (мертвая пл.): {}", galaxy.systems[t[0]].name),
                        format!("2. Ядро (Киборги, Наука): {}", galaxy.systems[t[1]].name),
                        format!("3. Сплав (Рептилоиды, Ч.рынок): {}", galaxy.systems[t[2]].name),
                        format!("4. Нейтрализатор (Псионики): {}", galaxy.systems[t[3]].name),
                        format!("5. Фокусировщик (Инсектоиды): {}", galaxy.systems[t[4]].name),
                    ],
                    (false, true) => [
                        format!("1. Ruins on barren planet: {}", galaxy.systems[t[0]].name),
                        format!("2. Cyborg Archive: {}", galaxy.systems[t[1]].name),
                        format!("3. Black Market (Reptilians): {}", galaxy.systems[t[2]].name),
                        format!("4. Capsule (Psionics, Science): {}", galaxy.systems[t[3]].name),
                        format!("5. Interceptor (Insectoids): {}", galaxy.systems[t[4]].name),
                    ],
                    (false, false) => [
                        format!("1. Руины на мертвой планете: {}", galaxy.systems[t[0]].name),
                        format!("2. Архив Киборгов: {}", galaxy.systems[t[1]].name),
                        format!("3. Черный рынок (Рептилоиды): {}", galaxy.systems[t[2]].name),
                        format!("4. Капсула (Псионики, Наука): {}", galaxy.systems[t[3]].name),
                        format!("5. Перехватчик (Инсектоиды): {}", galaxy.systems[t[4]].name),
                    ],
                };
                for (idx, h) in hints.iter().enumerate() {
                    let done = player.main_quest.keys_collected[idx];
                    let col = if done { Color::Green } else { Color::White };
                    let mark = if done { "[+]" } else { "[ ]" };
                    canvas.draw_text_clipped(rx, row + idx, text_w, &format!("{} {}", mark, h), col);
                }
                row += 6;
            } else {
                let goal = if player.main_quest.completed {
                    if lang == Lang::En { "Threat eliminated. The entire galaxy is open for free flight." } else { "Угроза устранена. Вся галактика открыта для свободного полета." }
                } else if is_hz {
                    if lang == Lang::En { "Search [/] for system 'Horizon-0' and activate the Stabilizer." } else { "Найдите через поиск [/] систему 'Горизонт-0' и запустите Стабилизатор." }
                } else {
                    if lang == Lang::En { "Search [/] for system 'Cradle' and stop the Ancient AI." } else { "Найдите через поиск [/] систему 'Колыбель' и остановите Древний ИИ." }
                };
                row += canvas.draw_text_wrapped(rx, row, text_w, goal, Color::White) + 1;
            }

            if player.main_quest.ai_revealed && row + 2 < map_h - 3 {
                let (enemy_txt, enemy_col) = if player.main_quest.ai_allied {
                    (if lang == Lang::En { "Ally: Ancient AI (Subjugated)" } else { "Союзник: Древний ИИ (Подчинён)" }, Color::Green)
                } else if player.main_quest.completed {
                    (if lang == Lang::En { "Threat: Neutralized" } else { "Угроза: Устранена" }, Color::Green)
                } else {
                    let t = match (is_hz, lang == Lang::En) {
                        (true, true) => "Enemy: Void Cult (Fanatics)",
                        (true, false) => "Враг: Культ Бездны (Фанатики)",
                        (false, true) => "Enemy: Ancient AI (6th Faction)",
                        (false, false) => "Враг: Древний ИИ (6-я фракция)",
                    };
                    (t, Color::Red)
                };
                canvas.draw_text(rx, row, enemy_txt, enemy_col);
                row += 2;
            }

            let active_rq: Vec<usize> = (0..5).filter(|&i| player.race_quests.status[i] == 1).collect();
            if !active_rq.is_empty() && row + 2 < map_h - 3 {
                canvas.draw_text(rx, row, if lang == Lang::En { "── FACTION TRIALS (100% REPUTATION) ───────" } else { "── ПОРУЧЕНИЯ РАС (100% РЕПУТАЦИИ) ─────────" }, Color::DarkGrey);
                row += 1;
                let r_names = ["Люди", "Киборги", "Рептилоиды", "Инсектоиды", "Псионики"];
                for r_idx in active_rq {
                    if row >= map_h - 3 { break; }
                    let s_id = player.race_quests.target_sys[r_idx];
                    let t_sys = &galaxy.systems[s_id];
                    let place = if matches!(r_idx, 2 | 3) {
                        t_sys.planets.get(player.race_quests.target_planet[r_idx]).map(|p| p.name.as_str()).unwrap_or(&t_sys.name)
                    } else {
                        &t_sys.name
                    };
                    let done = match r_idx {
                        0 => player.race_quests.progress[0] >= 3,
                        3 => player.race_quests.progress[3] >= 5,
                        _ => player.race_quests.progress[r_idx] >= 1,
                    };
                    let (line, col) = if done {
                        (format!("• {} - Зайти в Администрацию", r_names[r_idx]), Color::Green)
                    } else {
                        let prog = match r_idx {
                            0 => format!(" ({}/3)", player.race_quests.progress[0]),
                            3 => format!(" ({}/5)", player.race_quests.progress[3]),
                            _ => String::new(),
                        };
                        (format!("• {} - {}{}", r_names[r_idx], place, prog), Color::Yellow)
                    };
                    canvas.draw_text_clipped(rx, row, text_w, &line, col);
                    row += 1;
                }
            }
        }

        RightTab::Contracts => {
            canvas.draw_text(
                rx,
                3,
                &if lang == Lang::En { format!("── CONTRACTS ({}/4) | CARGO: {}/{}t ────────", player.contracts.len(), player.cargo_used(), player.ship.cargo_max) } else { format!("── КОНТРАКТЫ ({}/4) | ТРЮМ: {}/{} т ────────", player.contracts.len(), player.cargo_used(), player.ship.cargo_max) },
                Color::DarkGrey,
            );
            if player.contracts.is_empty() {
                canvas.draw_text(rx, 5, if lang == Lang::En { "No active contracts. Visit a Bar." } else { "Нет активных контрактов. Зайдите в Бар." }, Color::Grey);
            } else {
                let mut row = 5;
                for (i, c) in player.contracts.iter().enumerate() {
                    if row + 2 >= map_h - 4 {
                        break;
                    }
                    let used = canvas.draw_text_wrapped(rx, row, text_w, &format!("{}. [{}] {}", i + 1, c.kind_tag(), c.title), Color::White);
                    canvas.draw_text(
                        rx,
                        row + used,
                        &if lang == Lang::En { format!("   Reward: {} cr. | Cancel penalty: {} cr.", c.reward, c.penalty()) } else { format!("   Награда: {} кр. | Штраф отказа: {} кр.", c.reward, c.penalty()) },
                        Color::Yellow,
                    );
                    row += used + 2;
                }
                if row < map_h - 3 {
                    canvas.draw_text_clipped(rx, row, text_w, if lang == Lang::En { "Cancel with penalty: at City Administration." } else { "Отмена со штрафом: в Администрации города." }, Color::DarkGrey);
                }
            }
        }

        RightTab::Notes => {
            canvas.draw_text(rx, 3, if lang == Lang::En { "── SHIP LOG & NOTES ───────────────────────" } else { "── БОРТОВЫЕ ЗАПИСИ ────────────────────────" }, Color::DarkGrey);
            let mut row = 5;
            for note in &player.notes {
                if row >= map_h - 3 {
                    break;
                }
                let used = canvas.draw_text_wrapped(rx, row, text_w, &format!("• {}", tr_log(note, lang)), Color::Grey);
                row += used + 1;
            }
        }

        RightTab::Factions => {
            let sys_race_name = if sys.race == Race::AncientAI && !player.main_quest.ai_revealed {
                if lang == Lang::En { "Unknown Threat" } else { "Неизвестная угроза" }
            } else {
                sys.race.name_lang(lang)
            };
            canvas.draw_text(rx, 3, &if lang == Lang::En { format!("Sector: {} ({})", sys.name, sys_race_name) } else { format!("Сектор: {} ({})", sys.name, sys_race_name) }, sys.race.color());

            canvas.draw_text(rx, 5, if lang == Lang::En { "── FACTION RELATIONS ──────────────────────" } else { "── ОТНОШЕНИЯ С РАСАМИ ─────────────────────" }, Color::DarkGrey);
            let main_races = [
                Race::Humans,
                Race::Cyborgs,
                Race::Reptilians,
                Race::Insectoids,
                Race::Psionics,
            ];
            for (i, race) in main_races.iter().enumerate() {
                let rep = player.reputation[i];
                let rep_col = if rep > 15 {
                    Color::Green
                } else if rep < -15 {
                    Color::Red
                } else {
                    Color::Yellow
                };
                canvas.draw_text(rx, 7 + i * 2, &format!("{:<14}: {:+4}", race.name_lang(lang), rep), rep_col);
            }

            canvas.draw_text(rx, 17, if lang == Lang::En { "── THREAT LEVEL ───────────────────────────" } else { "── УГРОЗА ─────────────────────────────────" }, Color::DarkGrey);
            let pir_col = if player.sys_pirates > 0 { Color::Yellow } else { Color::Green };
            canvas.draw_text(rx, 18, &if lang == Lang::En { format!("Sector Pirates: {} ships", player.sys_pirates) } else { format!("Пираты сектора: {} кор.", player.sys_pirates) }, pir_col);

            let (anom_lbl, anom_col) = if player.main_quest.ai_allied {
                (if lang == Lang::En { "AI Status: Subjugated (Allied)".to_string() } else { "Статус ИИ: Подчинён (Союзник)".to_string() }, Color::Green)
            } else if player.main_quest.completed {
                (if lang == Lang::En { "Anomalous Threat: Neutralized".to_string() } else { "Аномальная угроза: Устранена".to_string() }, Color::Green)
            } else if player.main_quest.scenario == StoryScenario::EventHorizon {
                let col = if player.sys_ai > 0 { Color::Red } else { Color::DarkGreen };
                let lbl = if lang == Lang::En {
                    format!("Sector Cultists: {} ships", player.sys_ai)
                } else {
                    format!("Культисты сектора: {} кор.", player.sys_ai)
                };
                (lbl, col)
            } else {
                let col = if player.sys_ai > 0 { Color::Red } else { Color::DarkGreen };
                let lbl = if player.main_quest.ai_revealed {
                    if lang == Lang::En { "Anomalous Threat: Ancient AI".to_string() } else { "Аномальная угроза: Древний ИИ".to_string() }
                } else {
                    if lang == Lang::En { "Anomalous Threat: ???".to_string() } else { "Аномальная угроза: ???".to_string() }
                };
                (lbl, col)
            };
            canvas.draw_text(rx, 19, &anom_lbl, anom_col);
        }
    }

    canvas.draw_text(
        rx,
        map_h - 2,
        &if lang == Lang::En { format!("TTY: {}x{} | [Tab / 1-5] Tabs", cols, rows) } else { format!("TTY: {}x{} | [Tab / 1-5] Вкладки", cols, rows) },
        Color::DarkGreen,
    );
}

pub fn draw_bottom_panel(
    canvas: &mut Canvas,
    map_h: usize,
    cols: usize,
    rows: usize,
    log_messages: &[String],
    controls_hint: &str,
    lang: Lang,
) {
    canvas.draw_box(0, map_h, cols, BOTTOM_PANEL_H, if lang == Lang::En { "SHIP LOG & CONTROLS" } else { "БОРТОВОЙ ЖУРНАЛ И УПРАВЛЕНИЕ" }, Color::DarkGrey);
    let log_lines_count = BOTTOM_PANEL_H.saturating_sub(4);
    for (idx, raw_msg) in log_messages.iter().rev().take(log_lines_count).rev().enumerate() {
        let color = if idx + 1 == log_lines_count {
            Color::White
        } else {
            Color::Grey
        };
        canvas.draw_text_clipped(2, map_h + 1 + idx, cols.saturating_sub(4), &format!("> {}", tr_log(raw_msg, lang)), color);
    }
    canvas.draw_text_clipped(2, rows - 2, cols.saturating_sub(4), controls_hint, Color::Yellow);
}

