use crossterm::style::Color;
use crate::canvas::Canvas;
use crate::options::StoryScenario;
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
) {
    canvas.draw_box(map_w, 0, RIGHT_PANEL_W, map_h, "БОРТОВОЙ КОМПЬЮТЕР", Color::DarkCyan);
    let rx = map_w + 2;
    let text_w = RIGHT_PANEL_W - 4; // 43 символа внутри рамки

    let tabs = [
        (RightTab::Main, "[1]Борт"),
        (RightTab::MainQuest, "[2]Сюжет"),
        (RightTab::Contracts, "[3]Контр"),
        (RightTab::Notes, "[4]Записи"),
        (RightTab::Factions, "[5]Расы"),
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
            canvas.draw_text(rx, 3, &format!("Ход: {:<6} Кредиты: {} кр.", turn, player.ship.credits), Color::Yellow);

            canvas.draw_text(rx, 5, "── КОРАБЛЬ И ВЕЗДЕХОД ─────────────────────", Color::DarkGrey);
            let hull_col = if player.ship.hull < 50 { Color::Red } else { Color::Green };
            canvas.draw_text(
                rx,
                6,
                &format!("Корпус: {}/{}  Топл: {}/{}", player.ship.hull, player.ship.max_hull, player.ship.fuel, player.ship.max_fuel),
                hull_col,
            );
            let s_wpn = player.ship_gear.weapon.map(|w| w.stats().0).unwrap_or("Нет");
            let s_shd = player.ship_gear.shield.map(|s| s.stats().0).unwrap_or("Нет");
            canvas.draw_text_clipped(rx, 7, text_w, &format!("Орудие: {} | Щит: {}", s_wpn, s_shd), Color::Cyan);

            let msl_str = match (player.ship_gear.missile_type, player.ship_gear.missile_count) {
                (Some(m), cnt) if cnt > 0 => format!("{} ({}/3)", m.stats().0, cnt),
                _ => "Пусто (0/3)".to_string(),
            };
            canvas.draw_text_clipped(
                rx,
                8,
                text_w,
                &format!("Трюм: {}/{} т (Руда:{}т Лом:{}т)", player.cargo_used(), player.ship.cargo_max, player.ship.ore_tons, player.ship.scrap_tons),
                Color::Yellow,
            );

            let debt_str = if player.ship.bank_debt > 0 {
                format!(" | Долг: {} кр.", player.ship.bank_debt)
            } else {
                String::new()
            };
            canvas.draw_text_clipped(
                rx,
                9,
                text_w,
                &format!("Вездеход: {}% | Рак: {}{}", player.ship.rover_charge, msl_str, debt_str),
                if player.ship.bank_debt > 0 { Color::Red } else { Color::Grey },
            );


            canvas.draw_text(rx, 11, "── ПИЛОТ И СНАРЯЖЕНИЕ ─────────────────────", Color::DarkGrey);
            canvas.draw_text(
                rx,
                12,
                &format!("Здор: {}/{}  Сил:{} Вын:{} Реак:{} Пси:{}",
                    player.hero.health, player.hero.max_health,
                    player.hero.strength, player.hero.endurance, player.hero.reaction, player.hero.psi
                ),
                Color::Green,
            );
            let suit_name = player.hero_gear.suit.map(|s| s.stats().0).unwrap_or("Без скафандра");
            canvas.draw_text_clipped(
                rx,
                13,
                text_w,
                &format!("Броня: {} (Защ: {})", suit_name, player.hero_gear.total_defense()),
                Color::White,
            );
            canvas.draw_text_clipped(
                rx,
                14,
                text_w,
                &format!("Руки (Урон {}): {}", player.hero_gear.total_weapon_damage(), player.hero_gear.summary()),
                Color::Yellow,
            );

            let aug_str = match player.hero.aug_mode {
                AugMode::None => "Моды: Не выбраны (Импланты / Пси)",
                AugMode::Implants => "Моды: Кибер-импланты (Пси закрыто)",
                AugMode::PsiCrystals => "Моды: Пси-кристаллы (Импланты закрыты)",
            };
            canvas.draw_text_clipped(rx, 15, text_w, aug_str, Color::Magenta);

            canvas.draw_text(rx, 17, "── ПЛАНЕТЫ СИСТЕМЫ ────────────────────────", Color::DarkGrey);
            for (idx, p) in sys.planets.iter().enumerate() {
                if 18 + idx >= map_h - 3 {
                    break;
                }
                let kind_txt = if p.inhabited { "Город" } else { "Необитаема" };
                let p_col = if p.inhabited { Color::Green } else { Color::Grey };
                canvas.draw_text(rx, 18 + idx, &format!("• {} [{}]", p.name, kind_txt), p_col);
            }
        }

        RightTab::MainQuest => {
            let is_hz = player.main_quest.scenario == StoryScenario::EventHorizon;
            canvas.draw_text(rx, 3, player.main_quest.title(), Color::Yellow);
            let status = if player.main_quest.completed { "Статус: ЗАВЕРШЕНО (Свободный полет)" } else { "Статус: В ПРОЦЕССЕ" };
            canvas.draw_text(rx, 4, status, Color::Cyan);
            canvas.draw_text(rx, 6, "── ЗАЦЕПКИ И ПОДСКАЗКИ ────────────────────", Color::DarkGrey);
            let mut row = 7;
            let t = player.main_quest.target_systems;

            if player.main_quest.stage == 1 {
                if is_hz {
                    let s1 = if player.main_quest.brain_scanned { "[+] Грави-зонд установлен в разломе (Ω)" } else { &format!("[ ] Поставить зонд в руинах (Ω): {}", galaxy.systems[t[0]].name) };
                    let s2 = "[ ] Передать замеры в Научный центр";
                    canvas.draw_text_clipped(rx, row, text_w, s1, if player.main_quest.brain_scanned { Color::Green } else { Color::White });
                    canvas.draw_text_clipped(rx, row + 1, text_w, s2, Color::Grey);
                    row += 3;
                    canvas.draw_text_wrapped(rx, row, text_w, "Искусственная черная дыра растет. Нужны замеры аномалии с поверхности.", Color::DarkGrey);
                } else {
                    let s1 = if player.main_quest.ship_repaired { "[+] Корпус корабля восстановлен" } else { "[ ] Починить корпус в Космопорте (>=60%)" };
                    let s2 = if player.main_quest.brain_scanned { "[+] Нейросканирование проведено" } else { "[ ] Проверить память в Медблоке / Пси-зале" };
                    let s3 = "[ ] Расшифровать черный ящик в Науке";
                    canvas.draw_text_clipped(rx, row, text_w, s1, if player.main_quest.ship_repaired { Color::Green } else { Color::White });
                    canvas.draw_text_clipped(rx, row + 1, text_w, s2, if player.main_quest.brain_scanned { Color::Green } else { Color::White });
                    canvas.draw_text_clipped(rx, row + 2, text_w, s3, Color::Grey);
                    row += 4;
                    canvas.draw_text_wrapped(rx, row, text_w, "В памяти уцелел только код 'STARGREP' и следы вражеского обстрела.", Color::DarkGrey);
                }
            } else if player.main_quest.stage == 2 {
                let lbl = if is_hz { format!("Компоненты Стабилизатора: {}/5", player.main_quest.keys_count()) } else { format!("Собрано фрагментов: {}/5", player.main_quest.keys_count()) };
                canvas.draw_text(rx, row, &lbl, Color::Magenta);
                row += 2;
                let hints = if is_hz {
                    [
                        format!("1. Реактор (мертвая пл.): {}", galaxy.systems[t[0]].name),
                        format!("2. Ядро (Киборги, Наука): {}", galaxy.systems[t[1]].name),
                        format!("3. Сплав (Рептилоиды, Ч.рынок): {}", galaxy.systems[t[2]].name),
                        format!("4. Нейтрализатор (Псионики): {}", galaxy.systems[t[3]].name),
                        format!("5. Фокусировщик (Инсектоиды): {}", galaxy.systems[t[4]].name),
                    ]
                } else {
                    [
                        format!("1. Руины на мертвой планете: {}", galaxy.systems[t[0]].name),
                        format!("2. Архив Киборгов: {}", galaxy.systems[t[1]].name),
                        format!("3. Черный рынок (Рептилоиды): {}", galaxy.systems[t[2]].name),
                        format!("4. Капсула (Псионики): {}", galaxy.systems[t[3]].name),
                        format!("5. Перехватчик (Инсектоиды): {}", galaxy.systems[t[4]].name),
                    ]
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
                    "Угроза устранена. Вся галактика открыта для свободного полета."
                } else if is_hz {
                    "Найдите через поиск [/] систему 'Горизонт-0' и запустите Стабилизатор."
                } else {
                    "Найдите через поиск [/] систему 'Колыбель' и остановите Древний ИИ."
                };
                row += canvas.draw_text_wrapped(rx, row, text_w, goal, Color::White) + 1;
            }

            if player.main_quest.ai_revealed && row + 2 < map_h - 3 {
                let enemy_txt = if is_hz { "Враг: Культ Бездны (Фанатики)" } else { "Враг: Древний ИИ (6-я фракция)" };
                canvas.draw_text(rx, row, enemy_txt, Color::Red);
                row += 2;
            }

            let active_rq: Vec<usize> = (0..5).filter(|&i| player.race_quests.status[i] == 1).collect();
            if !active_rq.is_empty() && row + 2 < map_h - 3 {
                canvas.draw_text(rx, row, "── ПОРУЧЕНИЯ РАС (100% РЕПУТАЦИИ) ─────────", Color::DarkGrey);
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
                &format!("── КОНТРАКТЫ ({}/4) | ТРЮМ: {}/{} т ────────", player.contracts.len(), player.cargo_used(), player.ship.cargo_max),
                Color::DarkGrey,
            );
            if player.contracts.is_empty() {
                canvas.draw_text(rx, 5, "Нет активных контрактов. Зайдите в Бар.", Color::Grey);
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
                        &format!("   Награда: {} кр. | Штраф отказа: {} кр.", c.reward, c.penalty()),
                        Color::Yellow,
                    );
                    row += used + 2;
                }
                if row < map_h - 3 {
                    canvas.draw_text_clipped(rx, row, text_w, "Отмена со штрафом: в Администрации города.", Color::DarkGrey);
                }
            }
        }

        RightTab::Notes => {
            canvas.draw_text(rx, 3, "── БОРТОВЫЕ ЗАПИСИ ────────────────────────", Color::DarkGrey);
            let mut row = 5;
            for note in &player.notes {
                if row >= map_h - 3 {
                    break;
                }
                let used = canvas.draw_text_wrapped(rx, row, text_w, &format!("• {}", note), Color::Grey);
                row += used + 1;
            }
        }

        RightTab::Factions => {
            let sys_race_name = if sys.race == Race::AncientAI && !player.main_quest.ai_revealed {
                "Неизвестная угроза"
            } else {
                sys.race.name()
            };
            canvas.draw_text(rx, 3, &format!("Сектор: {} ({})", sys.name, sys_race_name), sys.race.color());

            canvas.draw_text(rx, 5, "── ОТНОШЕНИЯ С РАСАМИ ─────────────────────", Color::DarkGrey);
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
                canvas.draw_text(rx, 7 + i * 2, &format!("{:<14}: {:+4}", race.name(), rep), rep_col);
            }

            canvas.draw_text(rx, 17, "── УГРОЗА ─────────────────────────────────", Color::DarkGrey);
            let pir_col = if player.sys_pirates > 0 { Color::Yellow } else { Color::Green };
            canvas.draw_text(rx, 18, &format!("Пираты сектора: {} кор.", player.sys_pirates), pir_col);

            let anom_col = if player.sys_ai > 0 { Color::Red } else { Color::DarkGreen };
            let anom_lbl = if player.main_quest.ai_revealed {
                if player.main_quest.scenario == StoryScenario::EventHorizon {
                    "Аномальная угроза: Культ Бездны"
                } else {
                    "Аномальная угроза: Древний ИИ"
                }
            } else {
                "Аномальная угроза: ???"
            };
            canvas.draw_text(rx, 19, anom_lbl, anom_col);
        }
    }

    canvas.draw_text(
        rx,
        map_h - 2,
        &format!("TTY: {}x{} | [Tab / 1-5] Вкладки", cols, rows),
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
) {
    canvas.draw_box(0, map_h, cols, BOTTOM_PANEL_H, "БОРТОВОЙ ЖУРНАЛ И УПРАВЛЕНИЕ", Color::DarkGrey);
    let log_lines_count = BOTTOM_PANEL_H.saturating_sub(4);
    for (idx, msg) in log_messages.iter().rev().take(log_lines_count).rev().enumerate() {
        let color = if idx + 1 == log_lines_count {
            Color::White
        } else {
            Color::Grey
        };
        canvas.draw_text_clipped(2, map_h + 1 + idx, cols.saturating_sub(4), &format!("> {}", msg), color);
    }
    canvas.draw_text_clipped(2, rows - 2, cols.saturating_sub(4), controls_hint, Color::Yellow);
}

