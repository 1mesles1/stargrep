mod canvas;
mod city_actions;
mod combat;
mod equipment;
mod player;
mod render_views;
mod options;
mod save;
mod sound;
mod surface;
mod ui;
mod world;
mod contracts;
mod palette;

use std::io::stdout;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use crossterm::{
    cursor::{Hide, Show},
    event::{poll, read, Event, KeyCode, KeyEventKind},
    execute,
    style::Color,
    terminal::{disable_raw_mode, enable_raw_mode, size, EnterAlternateScreen, LeaveAlternateScreen},
};
use canvas::Canvas;
use city_actions::{BuildingActionResult, BuildingMenu};
use combat::{CombatOutcome, CombatState};
use player::{PlayerState, RightTab};
use render_views::{draw_city_view, draw_galaxy_view, draw_system_view, find_nearest_system, galaxy_star_pos, planet_screen_pos, system_matches_query};
use options::{draw_options_menu, draw_story_intro, trigger_hyperspace_event, GameOptions, Lang, StoryScenario};
use save::{apply_ending_choice, draw_ending_choice, draw_main_menu, draw_slot_menu, draw_space_backdrop, load_game_slot, save_game_slot, SavedLocation};
use ui::{draw_bottom_panel, draw_right_panel, BOTTOM_PANEL_H, RIGHT_PANEL_W};
use world::{BuildingKind, CityPlan, Galaxy};
use contracts::ContractKind;
use surface::{SurfacePlan, SurfaceStepResult};

const MIN_COLS: usize = 100;
const MIN_ROWS: usize = 28;

enum ScreenMode {
    System,
    GalaxyMap {
        cursor_x: i32,
        cursor_y: i32,
        search_query: String,
        search_active: bool,
    },
    City {
        planet_idx: usize,
        px: usize,
        py: usize,
        plan: CityPlan,
        active_building: Option<BuildingMenu>,
    },
    Surface(SurfacePlan),
    Combat {
        battle: CombatState,
        return_to: Box<ScreenMode>,
    },
    EndingChoice,
    GameOver,
}

fn new_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() ^ (d.subsec_nanos() as u64))
        .unwrap_or(42_007)
}

fn main() -> std::io::Result<()> {
    let mut stdout = stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, Hide)?;

    sound::start_music_thread();
    let palette_guard = palette::TtyPaletteGuard::new();
    let _ = palette_guard.apply(&palette::TtyTheme::DEEP_SPACE);
    let mut active_theme_id: u8 = 0;
    let (init_cols, init_rows) = size()?;
    let mut canvas = Canvas::new(init_cols as usize, init_rows as usize);

    let mut galaxy = Galaxy::generate(new_seed());
    let mut player = PlayerState::new(0, &galaxy);
    let mut mode = ScreenMode::System;
    let mut menu_open = true;
    let mut levelup_open = false;
    let mut options_open = false;
    let mut slot_menu_mode: Option<bool> = None;
    let mut intro_open = false;
    let mut intro_open = false;
    let mut is_start_screen = true;
    let mut opts = GameOptions::new();
    player.hero.max_level = opts.max_level;
    player.main_quest.scenario = opts.scenario;
    let mut menu_status = String::new();
    let mut turn: u32 = 1;
    let mut log_messages = vec![
        format!("Галактика сгенерирована (зерно: {}). Систем: 120.", galaxy.seed),
        match (opts.scenario, opts.lang == Lang::En) {
                                    (StoryScenario::EventHorizon, true) => "Event Horizon protocol: gravity anomaly detected! Deploy probe in local ruins (Ω).".to_string(),
                                    (StoryScenario::EventHorizon, false) => "Протокол «Горизонт Событий»: зафиксирована грави-аномалия! Установите зонд в руинах (Ω).".to_string(),
                                    (StoryScenario::EchoProtocol, true) => "Emergency protocol: hull damaged (32%), memory wiped.".to_string(),
                                    (StoryScenario::EchoProtocol, false) => "Аварийный протокол: корпус поврежден (32%), память стерта.".to_string(),
                                },
        "Подлетите к обитаемой планете [Зеленая] и нажмите [E] для посадки.".to_string(),
    ];

    loop {
        let (cols_u16, rows_u16) = size()?;
        let cols = cols_u16 as usize;
        let rows = rows_u16 as usize;
        canvas.resize(cols, rows);
        canvas.clear();
        sound::set_enabled(opts.sound_enabled);

        if cols < MIN_COLS || rows < MIN_ROWS {
            canvas.draw_box(0, 0, cols, rows, if opts.lang == Lang::En { "RESOLUTION ERROR" } else { "ОШИБКА РАЗРЕШЕНИЯ" }, Color::Red);
            canvas.draw_text(2, 2, &if opts.lang == Lang::En { format!("Screen {}x{}, minimum required {}x{}", cols, rows, MIN_COLS, MIN_ROWS) } else { format!("Экран {}x{}, нужно минимум {}x{}", cols, rows, MIN_COLS, MIN_ROWS) }, Color::Yellow);
            canvas.render(&mut stdout)?;
            if poll(Duration::from_millis(50))? {
                if let Event::Key(k) = read()? {
                    if k.kind == KeyEventKind::Press && matches!(k.code, KeyCode::Char('q') | KeyCode::Char('й') | KeyCode::Esc) {
                        break;
                    }
                }
            }
            continue;
        }

        let map_w = cols - RIGHT_PANEL_W;
        let map_h = rows - BOTTOM_PANEL_H;
        let map_pix_w = map_w as i32;
        let map_pix_h = (map_h * 2) as i32;

        if is_start_screen {
            draw_space_backdrop(&mut canvas, cols, rows);
            if options_open {
                draw_options_menu(&mut canvas, cols, rows, opts, is_start_screen);
            } else if let Some(is_saving) = slot_menu_mode {
                draw_slot_menu(&mut canvas, cols, rows, is_saving, opts.lang, &menu_status);
            } else {
                draw_main_menu(&mut canvas, cols, rows, true, opts.lang, &menu_status);
            }
        } else {
            let sys = &galaxy.systems[player.ship.system_id];
            sound::set_mood(match &mode { ScreenMode::Combat { .. } => sound::MusicMood::Combat, ScreenMode::System | ScreenMode::GalaxyMap { .. } | ScreenMode::City { .. } | ScreenMode::Surface(_) => sound::MusicMood::Explore, _ => sound::MusicMood::Menu });
            let desired_theme_id: u8 = match &mode {
                ScreenMode::Surface(_) => 2,
                ScreenMode::System | ScreenMode::GalaxyMap { .. } => {
                    if galaxy.systems[player.ship.system_id].is_citadel { 1 } else { 0 }
                }
                _ => 0,
            };
            if desired_theme_id != active_theme_id {
                active_theme_id = desired_theme_id;
                let theme = match active_theme_id {
                    1 => &palette::TtyTheme::VOID_RIFT,
                    2 => &palette::TtyTheme::BARREN_ICE,
                    _ => &palette::TtyTheme::DEEP_SPACE,
                };
                let _ = palette_guard.apply(theme);
            }
            let hint = match &mut mode {
                ScreenMode::System => {
                    player.ship.x = player.ship.x.clamp(4, map_pix_w - 4);
                    player.ship.y = player.ship.y.clamp(4, map_pix_h - 4);
                    draw_system_view(&mut canvas, map_w, map_h, &player, &galaxy, opts.lang);
                    if opts.lang == Lang::En { "[WASD] Fly | [E] Land | [M] Map | [Tab/1-5] Tabs | [Esc] Menu" } else { "[WASD] Полет | [E] Посадка | [M] Карта | [Tab/1-5] Вкладки | [Esc] Меню" }
                }
                ScreenMode::GalaxyMap { cursor_x, cursor_y, search_query, search_active } => {
    *cursor_x = (*cursor_x).clamp(3, map_pix_w - 4);
    *cursor_y = (*cursor_y).clamp(4, map_pix_h - 5);
    draw_galaxy_view(&mut canvas, map_w, map_h, *cursor_x, *cursor_y, search_query, *search_active, &player, &galaxy, opts.lang);
    if *search_active {
        if opts.lang == Lang::En { "Type star/planet name | [Enter] Go to match | [Esc] Cancel search" } else { "Введите имя звезды/планеты | [Enter] Перейти к найденной | [Esc] Отмена поиска" }
    } else {
        if opts.lang == Lang::En { "[WASD] Cursor | [/] Search | [Enter] Jump | [Q / M] System" } else { "[WASD] Крестик | [/] Поиск | [Enter] Прыжок | [Q / M] В систему" }
    }
}

                ScreenMode::City { planet_idx, px, py, plan, active_building } => {
    *px = (*px).clamp(2, map_w.saturating_sub(3));
    *py = (*py).clamp(2, map_h.saturating_sub(3));
    let p_name = &sys.planets[*planet_idx].name;
    draw_city_view(&mut canvas, map_w, map_h, p_name, *px, *py, plan, active_building, &player, &galaxy, opts.lang);
    if active_building.is_some() {
        if opts.lang == Lang::En { "[1-6] Select | [R] Refresh | [Q] Exit building | [Esc] Menu" } else { "[1-6] Выбрать | [R] Обновить | [Q] Выйти из здания | [Esc] Меню" }
    } else {
        if opts.lang == Lang::En { "[WASD] Walk | [E] Enter | [Q] Launch (at Spaceport) | [Esc] Menu" } else { "[WASD] Идти | [E] Войти в здание | [Q] Взлететь (у Космопорта) | [Esc] Меню" }
    }
}
                ScreenMode::Surface(surf) => {
                    surf.draw(&mut canvas, map_w, map_h);
                    if opts.lang == Lang::En { "[WASD] Drive | [E] Mine | [Q] Board ship | ♦ Fuel * Ore Ω Ruins ? Scan # Crate" } else { "[WASD] Ехать | [E] Добыть | [Q] На корабль | ♦ Топл * Руда Ω Руины ? Аном # Груз" }
                }
ScreenMode::GameOver => {
                    let is_en = opts.lang == Lang::En;
                    canvas.draw_box(0, 0, map_w, map_h, if is_en { "GAME OVER" } else { "ПОРАЖЕНИЕ" }, Color::Red);
                    canvas.draw_text(4, 4, if is_en { "Your ship was destroyed or your pilot fell in battle." } else { "Ваш корабль уничтожен или пилот погиб в бою." }, Color::Red);
                    canvas.draw_text(4, 6, if is_en { "Press [Enter] or [Esc] to return to Main Menu." } else { "Нажмите [Enter] или [Esc] для выхода в Главное меню." }, Color::Yellow);
                    if is_en { "[Enter / Esc] Main Menu" } else { "[Enter / Esc] Главное меню" }
                }
                ScreenMode::EndingChoice => {
    draw_ending_choice(&mut canvas, map_w, map_h, player.main_quest.scenario == StoryScenario::EventHorizon, opts.lang == Lang::En);
    if opts.lang == Lang::En { "[1] Execute Option 1 | [2] Execute Option 2 | [3] Execute Option 3" } else { "[1] Уничтожить Ядро | [2] Перехватить управление | [3] Скачать чертежи и уйти" }
}
                ScreenMode::Combat { battle, .. } => {
                    battle.draw(&mut canvas, map_w, map_h, &player, opts.lang);
                    if opts.lang == Lang::En { "[1] Fire | [2] Aimed Shot | [3] Special / Missile | [4] Retreat" } else { "[1] Залп | [2] Прицельно | [3] Спецприем / Ракета | [4] Отступить" }
                }
            };

            draw_right_panel(&mut canvas, map_w, map_h, turn, &player, &galaxy, cols, rows, opts.lang, opts.max_level);
            draw_bottom_panel(&mut canvas, map_h, cols, rows, &log_messages, hint, opts.lang);

            if intro_open {
                draw_story_intro(&mut canvas, cols, rows, player.main_quest.scenario, opts.lang);
            } else if menu_open {
                if options_open {
                    draw_options_menu(&mut canvas, cols, rows, opts, is_start_screen);
                } else if let Some(is_saving) = slot_menu_mode {
                    draw_slot_menu(&mut canvas, cols, rows, is_saving, opts.lang, &menu_status);
                } else {
                    draw_main_menu(&mut canvas, cols, rows, false, opts.lang, &menu_status);
                }
            } else if levelup_open {
                let is_en = opts.lang == Lang::En;
                let bw = 54.min(cols.saturating_sub(4));
                let bh = 15.min(rows.saturating_sub(4));
                let bx = (cols.saturating_sub(bw)) / 2;
                let by = (rows.saturating_sub(bh)) / 2;
                let title = if is_en { "PILOT UPGRADE — SPEND STAT POINTS" } else { "ПОВЫШЕНИЕ УРОВНЯ — ХАРАКТЕРИСТИКИ" };
                for y in by..(by + bh) {
                    for x in bx..(bx + bw) {
                        canvas.set_pixel(x as i32, (y * 2) as i32, Color::Black);
                        canvas.set_pixel(x as i32, (y * 2 + 1) as i32, Color::Black);
                        canvas.draw_text(x, y, " ", Color::White);
                    }
                }
                canvas.draw_box(bx, by, bw, bh, title, Color::Yellow);
                let sub = if is_en {
                    format!("Level: {}/{} | XP: {}/300 | Free points: {} (Cap: 15)", player.hero.level, opts.max_level, player.hero.xp, player.hero.stat_points)
                } else {
                    format!("Уровень: {}/{} | XP: {}/300 | Свободно очков: {} (Макс: 15)", player.hero.level, opts.max_level, player.hero.xp, player.hero.stat_points)
                };
                canvas.draw_text_clipped(bx + 2, by + 2, bw - 4, &sub, Color::Cyan);
                let lines = if is_en {
                    [
                        format!("[1] Strength (STR):   {}/15  (Melee/Gun bonus)", player.hero.strength),
                        format!("[2] Endurance (END):  {}/15  (Damage resistance)", player.hero.endurance),
                        format!("[3] Reaction (REA):   {}/15  (Aim, Dodge, Ship/Rover)", player.hero.reaction),
                        format!("[4] Psionics (PSI):   {}/15  (Psi-pulse damage)", player.hero.psi),
                    ]
                } else {
                    [
                        format!("[1] Сила (STR):         {}/15  (Урон в личном бою)", player.hero.strength),
                        format!("[2] Выносливость (END): {}/15  (Снижение урона)", player.hero.endurance),
                        format!("[3] Реакция (REA):      {}/15  (Меткость, побег, урон)", player.hero.reaction),
                        format!("[4] Псионика (PSI):     {}/15  (Урон пси-импульса)", player.hero.psi),
                    ]
                };
                for (idx, l) in lines.iter().enumerate() {
                    canvas.draw_text_clipped(bx + 3, by + 4 + idx * 2, bw - 6, l, Color::White);
                }
                let foot = if is_en { "[1-4] Upgrade stat | [U / Esc / Q] Close" } else { "[1-4] Повысить навык | [U / Esc / Q] Закрыть" };
                canvas.draw_text_clipped(bx + 2, by + bh - 2, bw - 4, foot, Color::Yellow);
            }
        }
        canvas.render(&mut stdout)?;

        if poll(Duration::from_millis(50))? {
            if let Event::Key(key) = read()? {
                if key.kind != KeyEventKind::Press { continue; }

                if intro_open {
                    if matches!(key.code, KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Char('й') | KeyCode::Char('Й')) {
                        intro_open = false;
                        sound::beep(opts.sound_enabled);
                    }
                    continue;
                }
                if levelup_open {
                    let is_en = opts.lang == Lang::En;
                    match key.code {
                        KeyCode::Char('1') | KeyCode::Char('2') | KeyCode::Char('3') | KeyCode::Char('4') => {
                            let idx = match key.code {
                                KeyCode::Char('1') => 0,
                                KeyCode::Char('2') => 1,
                                KeyCode::Char('3') => 2,
                                _ => 3,
                            };
                            if player.spend_stat_point(idx) {
                                sound::beep(opts.sound_enabled);
                                log_messages.push(if is_en {
                                    "Stat upgraded! (+1)".to_string()
                                } else {
                                    "Характеристика повышена! (+1)".to_string()
                                });
                            } else {
                                log_messages.push(if is_en {
                                    "No stat points available or stat is already at 15!".to_string()
                                } else {
                                    "Нет свободных очков или характеристика уже 15!".to_string()
                                });
                            }
                        }
                        KeyCode::Char('u') | KeyCode::Char('U') | KeyCode::Char('г') | KeyCode::Char('Г') | KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => {
                            levelup_open = false;
                        }
                        _ => {}
                    }
                    continue;
                }

                if matches!(key.code, KeyCode::Char('u') | KeyCode::Char('U') | KeyCode::Char('г') | KeyCode::Char('Г')) && !menu_open && !intro_open && !matches!(mode, ScreenMode::GalaxyMap { search_active: true, .. }) {
                    levelup_open = true;
                    continue;
                }

                if matches!(mode, ScreenMode::GameOver) {
                    if matches!(key.code, KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Esc) {
                        mode = ScreenMode::System;
                        is_start_screen = true;
                        menu_open = true;
                        menu_status.clear();
                    }
                    continue;
                }
                if menu_open {
                    if let Some(is_saving) = slot_menu_mode {
                        let slot_pick = match key.code {
                            KeyCode::Char('1') => Some(1),
                            KeyCode::Char('2') => Some(2),
                            KeyCode::Char('3') => Some(3),
                            _ => None,
                        };
                        if let Some(slot) = slot_pick {
                            let is_en = opts.lang == Lang::En;
                            if is_saving {
                                let cur_loc = match &mode {
                                    ScreenMode::City { planet_idx, px, py, .. } => SavedLocation::City { planet_idx: *planet_idx, px: *px, py: *py },
                                    ScreenMode::Surface(surf) => SavedLocation::Surface { planet_idx: surf.planet_idx, rx: surf.rx, ry: surf.ry },
                                    ScreenMode::Combat { return_to, .. } => match return_to.as_ref() {
                                        ScreenMode::City { planet_idx, px, py, .. } => SavedLocation::City { planet_idx: *planet_idx, px: *px, py: *py },
                                        ScreenMode::Surface(surf) => SavedLocation::Surface { planet_idx: surf.planet_idx, rx: surf.rx, ry: surf.ry },
                                        _ => SavedLocation::Space,
                                    },
                                    _ => SavedLocation::Space,
                                };
                                if let SavedLocation::City { planet_idx, .. } | SavedLocation::Surface { planet_idx, .. } = cur_loc {
                                    let sys = &galaxy.systems[player.ship.system_id];
                                    if let Some(pl) = sys.planets.get(planet_idx) {
                                        let (ox, oy) = render_views::planet_screen_pos(pl.orbit_radius, pl.angle_deg, map_pix_w / 2, map_pix_h / 2);
                                        player.ship.x = ox;
                                        player.ship.y = oy;
                                    }
                                }
                                match save_game_slot(slot, &galaxy, &player, turn, cur_loc) {
                                    Ok(()) => {
                                        slot_menu_mode = None;
                                        menu_status = if is_en {
                                            format!("Saved to Slot {}!", slot)
                                        } else {
                                            format!("Сохранено в Слот {}!", slot)
                                        };
                                        log_messages.push(if is_en {
                                            format!("Progress saved to Slot {} (~/.config/stargrep/stargrep_save_{}.txt).", slot, slot)
                                        } else {
                                            format!("Прогресс сохранён в Слот {} (~/.config/stargrep/stargrep_save_{}.txt).", slot, slot)
                                        });
                                        sound::beep(opts.sound_enabled);
                                    }
                                    Err(e) => menu_status = e,
                                }
                            } else {
                                match load_game_slot(slot, is_en) {
                                    Ok((g, p, t, saved_loc)) => {
                                        opts.scenario = p.main_quest.scenario;
                                        if p.hero.level > opts.max_level {
                                            opts.max_level = p.hero.level.clamp(10, 30);
                                        }
                                        galaxy = g;
                                        player = p;
                                        player.hero.max_level = opts.max_level;
                                        turn = t;
                                        mode = match saved_loc {
                                            SavedLocation::City { planet_idx, px, py } => {
                                                let sys = &galaxy.systems[player.ship.system_id];
                                                if let Some(pl) = sys.planets.get(planet_idx) {
                                                    let is_col = player.race_quests.colony == Some((sys.id, planet_idx));
                                                    let plan = if is_col { pl.generate_colony_plan(map_w, map_h, player.race_quests.colony_trees) } else { pl.generate_city_plan(map_w, map_h) };
                                                    ScreenMode::City {
                                                        planet_idx,
                                                        px: px.clamp(2, map_w.saturating_sub(3)),
                                                        py: py.clamp(2, map_h.saturating_sub(3)),
                                                        plan,
                                                        active_building: None,
                                                    }
                                                } else {
                                                    ScreenMode::System
                                                }
                                            }
                                            SavedLocation::Surface { planet_idx, rx, ry } => {
                                                let sys = &galaxy.systems[player.ship.system_id];
                                                if let Some(pl) = sys.planets.get(planet_idx) {
                                                    let mut surf = SurfacePlan::generate(pl, planet_idx, map_w, map_h, &player);
                                                    surf.rx = rx.clamp(2, map_w.saturating_sub(3));
                                                    surf.ry = ry.clamp(2, map_h.saturating_sub(3));
                                                    ScreenMode::Surface(surf)
                                                } else {
                                                    ScreenMode::System
                                                }
                                            }
                                            SavedLocation::Space => ScreenMode::System,
                                        };
                                        slot_menu_mode = None;
                                        menu_open = false;
                                        is_start_screen = false;
                                        menu_status.clear();
                                        log_messages.push(if is_en {
                                            format!("Loaded Slot {} (seed: {}, turn: {}).", slot, galaxy.seed, turn)
                                        } else {
                                            format!("Загружен Слот {} (зерно: {}, ход: {}).", slot, galaxy.seed, turn)
                                        });
                                        sound::beep(opts.sound_enabled);
                                    }
                                    Err(e) => menu_status = e,
                                }
                            }
                        } else if matches!(key.code, KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Char('й') | KeyCode::Char('Й')) {
                            slot_menu_mode = None;
                            menu_status.clear();
                        }
                        continue;
                    }
                    if options_open {
                        match key.code {
                            KeyCode::Char('1') => {
                                opts.sound_enabled = !opts.sound_enabled;
                                sound::beep(opts.sound_enabled);
                            }
                            KeyCode::Char('2') => {
                                opts.hyper_events = !opts.hyper_events;
                                sound::beep(opts.sound_enabled);
                            }
                            KeyCode::Char('3') if is_start_screen => {
                                opts.scenario = opts.scenario.toggle();
                                sound::beep(opts.sound_enabled);
                            }
                            KeyCode::Char('4') => { opts.lang = opts.lang.toggle(); sound::beep(opts.sound_enabled); }
                            KeyCode::Char('5') | KeyCode::Right => {
                                opts.max_level = if opts.max_level >= 30 { 10 } else { opts.max_level + 1 };
                                player.hero.max_level = opts.max_level;
                                sound::beep(opts.sound_enabled);
                            }
                            KeyCode::Left => {
                                opts.max_level = if opts.max_level <= 10 { 30 } else { opts.max_level - 1 };
                                player.hero.max_level = opts.max_level;
                                sound::beep(opts.sound_enabled);
                            }
                            KeyCode::Char('6') | KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Char('й') | KeyCode::Char('Й') => {
                                options_open = false;
                            }
                            _ => {}
                        }
                        opts.save();
                        continue;
                    }
                    match key.code {
                        KeyCode::Char('1') => {
                            if !is_start_screen {
                                is_start_screen = true;
                                menu_status.clear();
                                continue;
                            }
                            let is_hz = opts.scenario == StoryScenario::EventHorizon;
                            galaxy = Galaxy::generate_full(new_seed(), is_hz, opts.lang == Lang::En);
                            player = PlayerState::new_full(0, &galaxy, opts.scenario, opts.lang == Lang::En);
                            player.hero.max_level = opts.max_level;
                            mode = ScreenMode::System;
                            turn = 1;
                            menu_open = false;
                            is_start_screen = false;
                            intro_open = true;
                            menu_status.clear();
                            log_messages = vec![
                                if opts.lang == Lang::En { format!("New galaxy (seed: {}). Systems: 120.", galaxy.seed) } else { format!("Новая галактика (зерно: {}). Систем: 120.", galaxy.seed) },
                                match (opts.scenario, opts.lang == Lang::En) {
    (StoryScenario::EventHorizon, true) => "Event Horizon: gravity anomaly detected! Deploy probe in local ruins (Ω).".to_string(),
    (StoryScenario::EventHorizon, false) => "Горизонт Событий: зафиксирована аномалия! Установите зонд в руинах (Ω).".to_string(),
    (StoryScenario::EchoProtocol, true) => "Emergency protocol: hull damaged (32%), memory wiped.".to_string(),
    (StoryScenario::EchoProtocol, false) => "Аварийный протокол: корпус поврежден (32%), память стерта.".to_string(),
},
                            ];
                        }
                        KeyCode::Char('2') => {
                            slot_menu_mode = Some(false);
                            menu_status.clear();
                        }
                        KeyCode::Char('3') if !is_start_screen => {
                            slot_menu_mode = Some(true);
                            menu_status.clear();
                        }
                        KeyCode::Char('4') => { options_open = true; menu_status.clear(); }
                        KeyCode::Char('5') => break,
                        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Char('й') | KeyCode::Char('Й') if !is_start_screen => {
                            menu_open = false;
                            menu_status.clear();
                        }
                        _ => {}
                    }
                    continue;
                }

                let typing_search = matches!(mode, ScreenMode::GalaxyMap { search_active: true, .. });
                if typing_search {
                    handle_mode_input(key.code, &mut mode, &mut player, &galaxy, &mut turn, &mut log_messages, map_w, map_h, opts);
                    continue;
                }

                let block_tabs = matches!(mode, ScreenMode::City { active_building: Some(_), .. } | ScreenMode::Combat { .. } | ScreenMode::EndingChoice);
                match key.code {
                    KeyCode::Esc => {
                        menu_open = true;
                        menu_status.clear();
                    }
                    KeyCode::Tab => player.active_tab = player.active_tab.next(),
                    KeyCode::Char('1') if !block_tabs => player.active_tab = RightTab::Main,
                    KeyCode::Char('2') if !block_tabs => player.active_tab = RightTab::MainQuest,
                    KeyCode::Char('3') if !block_tabs => player.active_tab = RightTab::Contracts,
                    KeyCode::Char('4') if !block_tabs => player.active_tab = RightTab::Notes,
                    KeyCode::Char('5') if !block_tabs => player.active_tab = RightTab::Factions,
                    KeyCode::Char('6') if !block_tabs => {}
                    _ => handle_mode_input(key.code, &mut mode, &mut player, &galaxy, &mut turn, &mut log_messages, map_w, map_h, opts),
                }

            }
        }
    }

    execute!(stdout, Show, LeaveAlternateScreen)?;
    disable_raw_mode()?;
    Ok(())
}


fn handle_mode_input(
    code: KeyCode,
    mode: &mut ScreenMode,
    player: &mut PlayerState,
    galaxy: &Galaxy,
    turn: &mut u32,
    log: &mut Vec<String>,
    map_w: usize,
    map_h: usize,
    opts: GameOptions,
) {
    let sys = &galaxy.systems[player.ship.system_id];
    match mode {
        ScreenMode::System => {
            let mut moved = false;
            match code {
                KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('ц') => { player.ship.y -= 2; moved = true; }
                KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('ы') => { player.ship.y += 2; moved = true; }
                KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('ф') => { player.ship.x -= 2; moved = true; }
                KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('в') => { player.ship.x += 2; moved = true; }
                KeyCode::Char('t') | KeyCode::Char('T') | KeyCode::Char('е') | KeyCode::Char('Е') => {
                    if !player.race_quests.has_psi_beacon {
                        log.push("Нет Пси-маяка Бездны (награда Псиоников при 100 реп.).".to_string());
                    } else if *turn < player.race_quests.teleport_last_turn + 50 && player.race_quests.teleport_last_turn > 0 {
                        let left = (player.race_quests.teleport_last_turn + 50) - *turn;
                        log.push(format!("Пси-маяк перезаряжается! Осталось {} ходов.", left));
                    } else {
                        player.race_quests.teleport_last_turn = *turn;
                        let dest_id = if let Some((col_sys, _)) = player.race_quests.colony {
                            col_sys
                        } else {
                            galaxy.systems.iter().filter(|s| !s.is_citadel && s.race == world::Race::Psionics)
                                .min_by_key(|s| (s.gx - sys.gx).pow(2) + (s.gy - sys.gy).pow(2))
                                .map(|s| s.id).unwrap_or(0)
                        };
                        player.ship.system_id = dest_id;
                        log.push(format!("ПСИ-ТЕЛЕПОРТ: Мгновенный перенос в систему {} (без расхода топлива)!", galaxy.systems[dest_id].name));
                    }
                }
                KeyCode::Char('m') | KeyCode::Char('ь') => {
                    let (cx, cy) = galaxy_star_pos(sys.gx, sys.gy, map_w as i32, (map_h * 2) as i32);
                    *mode = ScreenMode::GalaxyMap { cursor_x: cx, cursor_y: cy, search_query: String::new(), search_active: false };
                }
                KeyCode::Char('e') | KeyCode::Char('у') => {
                    if let Some(pos) = player.contracts.iter().position(|c| c.kind == ContractKind::LostBeacon && c.system_id == sys.id) {
                        let c = player.contracts.remove(pos);
                        player.ship.credits += c.reward;
                    player.add_xp(80, opts.max_level, opts.lang == Lang::En, log);
                        log.push(format!("МАЯК SOS ПОДОБРАН! Контракт выполнен (+{} кр.)!", c.reward));
                        return;
                    }

                    let (sx, sy) = ((map_w as i32) / 2, (map_h as i32));
                    if let Some((idx, p)) = sys.planets.iter().enumerate().find(|(_, p)| {
                        let (px, py) = planet_screen_pos(p.orbit_radius, p.angle_deg, sx, sy);
                        (((player.ship.x - px).pow(2) + (player.ship.y - py).pow(2)) as f32).sqrt() < 7.0
                    }) {
                        if sys.is_citadel && !player.main_quest.completed {
                            if !player.main_quest.guardian_defeated {
                                log.push("Орбита заблокирована! Сначала уничтожьте Крейсер-страж!".to_string());
                            } else {
                                log.push("Высадка в Ядро «Колыбели»! Путь преграждает Аватар ИИ!".to_string());
                                let battle = CombatState::new_final_boss(galaxy.seed, player.main_quest.scenario == StoryScenario::EventHorizon);
                                let prev = std::mem::replace(mode, ScreenMode::System);
                                sound::beep(opts.sound_enabled);
                                *mode = ScreenMode::Combat { battle, return_to: Box::new(prev) };
                            }
                        } else if player.race_quests.colony == Some((sys.id, idx)) {
                            let plan = p.generate_colony_plan(map_w, map_h, player.race_quests.colony_trees);
                            let (bx, by) = (plan.spawn_x, plan.spawn_y);
                            log.push(format!("Посадка в Космопорт вашей колонии {}.", p.name));
                            *mode = ScreenMode::City { planet_idx: idx, px: bx, py: by, plan, active_building: None };
                        } else if p.inhabited {
                            let mut delivered = Vec::new();
                            for (ci, c) in player.contracts.iter().enumerate() {
                                if matches!(c.kind, ContractKind::Freight | ContractKind::Courier) && c.target_name == p.name {
                                    delivered.push(ci);
                                }
                            }
                            for ci in delivered.into_iter().rev() {
                                let c = player.contracts.remove(ci);
                                player.ship.credits += c.reward;
                    player.add_xp(80, opts.max_level, opts.lang == Lang::En, log);
                                log.push(format!("ГРУЗ СДАН в Космопорту {}: {} (+{} кр.)!", p.name, c.title, c.reward));
                            }

                            let plan = p.generate_city_plan(map_w, map_h);
                            let (bx, by) = (plan.spawn_x, plan.spawn_y);
                            log.push(if opts.lang == Lang::En { format!("Landed at Spaceport of {}.", p.name) } else { format!("Посадка в Космопорт планеты {}.", p.name) });
                            *mode = ScreenMode::City { planet_idx: idx, px: bx, py: by, plan, active_building: None };
                        } else {
                            let surf = SurfacePlan::generate(p, idx, map_w, map_h, player);
                            log.push(if opts.lang == Lang::En { format!("Deploying rover onto {}. Battery: {}%.", p.name, player.ship.rover_charge) } else { format!("Высадка вездехода на планету {}. Заряд: {}%.", p.name, player.ship.rover_charge) });
                            *mode = ScreenMode::Surface(surf);
                        }
                    } else {
                        log.push("Подлетите ближе к планете для посадки.".to_string());
                    }
                }
                _ => {}
            }
            if moved {
                *turn += 1;
                let mut rng = world::SeedRng::new((*turn as u64).wrapping_mul(7919) ^ galaxy.seed);
                if let Some(pos) = player.contracts.iter().position(|c| c.kind == ContractKind::OrbitBounty && c.system_id == sys.id) {
                    if rng.chance(25) {
                        let c = player.contracts.remove(pos);
                        player.ship.credits += c.reward;
                    player.add_xp(80, opts.max_level, opts.lang == Lang::En, log);
                        log.push(format!("ЦЕЛЬ ОБНАРУЖЕНА! Бой за контракт '{}' (+{} кр. при победе)!", c.title, c.reward));
                        let battle = CombatState::new_space(rng.next_u64(), sys.race, player.main_quest.ai_revealed, false, player.main_quest.scenario == StoryScenario::EventHorizon, opts.lang == Lang::En);
                        let prev = std::mem::replace(mode, ScreenMode::System);
                        sound::beep(opts.sound_enabled);
                    *mode = ScreenMode::Combat { battle, return_to: Box::new(prev) };
                        return;
                    }
                }

                for r_idx in [0usize, 1, 4] {
                    let done = if r_idx == 0 { player.race_quests.progress[0] >= 3 } else { player.race_quests.progress[r_idx] >= 1 };
                    if player.race_quests.status[r_idx] == 1 && sys.id == player.race_quests.target_sys[r_idx] && !done && rng.chance(30) {
                        let wave = player.race_quests.progress[0] + 1;
                        let battle = CombatState::new_race_boss(rng.next_u64(), r_idx, wave);
                        let prev = std::mem::replace(mode, ScreenMode::System);
                        sound::beep(opts.sound_enabled);
                    *mode = ScreenMode::Combat { battle, return_to: Box::new(prev) };
                        return;
                    }
                }
                if sys.is_citadel && !player.main_quest.guardian_defeated && !player.main_quest.completed {
                    let battle = CombatState::new_citadel_guardian(rng.next_u64(), player.main_quest.scenario == StoryScenario::EventHorizon);
                    let prev = std::mem::replace(mode, ScreenMode::System);
                    sound::beep(opts.sound_enabled);
                    *mode = ScreenMode::Combat { battle, return_to: Box::new(prev) };
                } else if player.main_quest.stage == 2
                    && sys.id == player.main_quest.target_systems[4]
                    && !player.main_quest.keys_collected[4]
                    && rng.chance(25)
                {
                    let battle = CombatState::new_key5_hunter(rng.next_u64(), player.main_quest.scenario == StoryScenario::EventHorizon);
                    let prev = std::mem::replace(mode, ScreenMode::System);
                    sound::beep(opts.sound_enabled);
                    *mode = ScreenMode::Combat { battle, return_to: Box::new(prev) };
                } else if (player.sys_pirates > 0 || (!player.main_quest.ai_allied && !player.main_quest.completed && player.sys_ai > 0)) && rng.chance(4) {
                    let force_ai = if player.main_quest.ai_allied || player.main_quest.completed {
                        false
                    } else if player.sys_pirates == 0 {
                        true
                    } else if player.sys_ai == 0 {
                        false
                    } else {
                        sys.race == world::Race::AncientAI || rng.chance(45)
                    };
                    let battle = CombatState::new_space(rng.next_u64(), sys.race, player.main_quest.ai_revealed, force_ai, player.main_quest.scenario == StoryScenario::EventHorizon, opts.lang == Lang::En);
                    let prev = std::mem::replace(mode, ScreenMode::System);
                    sound::beep(opts.sound_enabled);
                    *mode = ScreenMode::Combat { battle, return_to: Box::new(prev) };
                }
            }
        }
        ScreenMode::GalaxyMap { cursor_x, cursor_y, search_query, search_active } => {
            let map_pix_w = map_w as i32;
            let map_pix_h = (map_h * 2) as i32;
            if *search_active {
                match code {
                    KeyCode::Esc => { *search_active = false; search_query.clear(); }
                    KeyCode::Backspace => { search_query.pop(); }
                    KeyCode::Enter => {
                        *search_active = false;
                        if let Some(found) = galaxy.systems.iter().find(|s| system_matches_query(s, search_query, player.main_quest.stage >= 3)) {
                            let (fx, fy) = galaxy_star_pos(found.gx, found.gy, map_pix_w, map_pix_h);
                            *cursor_x = fx;
                            *cursor_y = fy;
                            log.push(format!("stargrep: найдена система {}.", found.name));
                        } else {
                            log.push(format!("stargrep: совпадений для '{}' не найдено.", search_query));
                        }
                    }
                    KeyCode::Char(c) => {
                        if search_query.chars().count() < 20 { search_query.push(c); }
                    }
                    _ => {}
                }
            } else {
                match code {
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Char('й') | KeyCode::Char('Й') => {
                        if !search_query.is_empty() { search_query.clear(); } else { *mode = ScreenMode::System; }
                    }
                    KeyCode::Char('m') | KeyCode::Char('ь') => *mode = ScreenMode::System,
                    KeyCode::Char('/') | KeyCode::Char('.') | KeyCode::Char('f') | KeyCode::Char('а') => {
                        *search_active = true;
                        search_query.clear();
                    }
                    KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('ц') => *cursor_y -= 2,
                    KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('ы') => *cursor_y += 2,
                    KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('ф') => *cursor_x -= 2,
                    KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('в') => *cursor_x += 2,
                    KeyCode::Enter => {
                        if let Some(target_idx) = find_nearest_system(*cursor_x, *cursor_y, map_pix_w, map_pix_h, galaxy, player.main_quest.stage >= 3) {
                            let target = &galaxy.systems[target_idx];
                            let dist = (((target.gx - sys.gx).pow(2) + (target.gy - sys.gy).pow(2)) as f32).sqrt() as i32;
                            let cost = ((dist * 200) / 325).max(10);
                            if target_idx == player.ship.system_id {
                                *mode = ScreenMode::System;
                            } else if player.ship.fuel >= cost {
                                player.ship.fuel -= cost;
                                player.ship.system_id = target_idx;
                                let mut j_rng = world::SeedRng::new((*turn as u64).wrapping_mul(8191) ^ galaxy.seed ^ (target_idx as u64));
                                player.sys_pirates = j_rng.range(5, 11) as u8;
                                player.sys_ai = j_rng.range(5, 11) as u8;
                                *turn += 5;
                                sound::beep(opts.sound_enabled);
                                log.push(format!("Гиперпрыжок в систему {} (-{} топлива).", target.name, cost));
                                let hyper_ambush = trigger_hyperspace_event(galaxy.seed, *turn, target_idx, player, log, opts);
                                if player.ship.bank_debt > 0 { player.ship.bank_debt += 5; log.push(format!("Банк начислил проценты по кредиту (+5 кр., долг: {} кр.).", player.ship.bank_debt)); }
                                if player.contracts.iter().any(|c| c.kind == ContractKind::LostBeacon && c.system_id == target_idx) {
                                    log.push("СИГНАЛ SOS: В этой системе обнаружен пропавший маяк! Нажмите [E] для подбора.".to_string());
                                }
                                if hyper_ambush {
                                    let battle = CombatState::new_space(j_rng.next_u64(), target.race, player.main_quest.ai_revealed, false, player.main_quest.scenario == StoryScenario::EventHorizon, opts.lang == Lang::En);
                                    *mode = ScreenMode::Combat { battle, return_to: Box::new(ScreenMode::System) };
                                } else {
                                    *mode = ScreenMode::System;
                                }
                            } else {
                                log.push(format!("Недостаточно топлива! Нужно {} ед.", cost));
                            }
                        } else {
                            log.push("Наведите крестик на звезду для гиперпрыжка.".to_string());
                        }
                    }
                    _ => {}
                }
            }
        }
        ScreenMode::City { planet_idx, px, py, plan, active_building } => {
            let mut launch = false;
            let mut start_ambush = false;
            if let Some(menu) = active_building {
                let prev_trees = player.race_quests.colony_trees;
                let res = menu.handle_key(code, player, galaxy, log, opts.lang);
                if player.race_quests.colony_trees != prev_trees && player.race_quests.colony == Some((sys.id, *planet_idx)) {
                    *plan = sys.planets[*planet_idx].generate_colony_plan(map_w, map_h, player.race_quests.colony_trees);
                }
                match res {
                    BuildingActionResult::Stay => {}
                    BuildingActionResult::CloseBuilding => {
                        *active_building = None;
                        let mut rng = world::SeedRng::new((*turn as u64).wrapping_mul(3571) ^ galaxy.seed);
                        if rng.chance(15) { start_ambush = true; }
                    }
                    BuildingActionResult::LaunchToOrbit => launch = true,
                    BuildingActionResult::TriggerAmbush => {
                        *active_building = None;
                        start_ambush = true;
                    }
                }
            } else {
                let (mut nx, mut ny) = (*px, *py);
                match code {
                    KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('ц') => ny = ny.saturating_sub(1),
                    KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('ы') => ny += 1,
                    KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('ф') => nx = nx.saturating_sub(1),
                    KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('в') => nx += 1,
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Char('й') | KeyCode::Char('Й') => {
                        if plan.buildings.iter().any(|b| b.kind == BuildingKind::Spaceport && nx + 2 >= b.x && nx <= b.x + b.w + 1 && ny + 2 >= b.y && ny <= b.y + b.h + 1) {
                            log.push(if opts.lang == Lang::En { "Launched from spaceport into orbit.".to_string() } else { "Взлет с космодрома на орбиту.".to_string() });
                            launch = true;
                        } else {
                            log.push("Взлет возможен только из Космопорта!".to_string());
                        }
                    }
                    KeyCode::Char('e') | KeyCode::Char('у') => {
                        if let Some(b) = plan.buildings.iter().find(|b| nx + 1 >= b.x && nx <= b.x + b.w && ny + 1 >= b.y && ny <= b.y + b.h) {
                            if b.kind == BuildingKind::BlackMarket
                                && player.race_quests.status[2] == 1
                                && sys.id == player.race_quests.target_sys[2]
                                && player.race_quests.progress[2] == 0
                            {
                                log.push("ДУЭЛЬ РЕПТИЛОИДОВ: Вожак наемников принимает вызов!".to_string());
                                let battle = CombatState::new_race_boss(galaxy.seed, 2, 1);
                                let prev = std::mem::replace(mode, ScreenMode::System);
                                sound::beep(opts.sound_enabled);
                    *mode = ScreenMode::Combat { battle, return_to: Box::new(prev) };
                                return;
                            }
                            let is_col = player.race_quests.colony == Some((sys.id, *planet_idx));
                            *active_building = Some(BuildingMenu::new(b.kind, sys.planets[*planet_idx].name.clone(), sys.race, is_col));
                        } else {
                            log.push("Подойдите вплотную к зданию и нажмите [E].".to_string());
                        }
                    }
                    _ => {}
                }
                let inside = plan.buildings.iter().any(|b| nx > b.x && nx < b.x + b.w - 1 && ny > b.y && ny < b.y + b.h - 1);
                if !inside && (nx != *px || ny != *py) {
                    *px = nx;
                    *py = ny;
                    *turn += 1;
                }
            }
            if launch {
                *mode = ScreenMode::System;
            } else if start_ambush {
                let seed = (*turn as u64).wrapping_mul(9137) ^ galaxy.seed;
                let battle = CombatState::new_personal(seed, player.main_quest.ai_revealed, player.main_quest.scenario == StoryScenario::EventHorizon, player.main_quest.completed, opts.lang == Lang::En);
                let prev = std::mem::replace(mode, ScreenMode::System);
                sound::beep(opts.sound_enabled);
                    *mode = ScreenMode::Combat { battle, return_to: Box::new(prev) };
            }
        }
        ScreenMode::Surface(surf) => {
            match surf.handle_key(code, map_w, map_h, player, turn, log) {
                SurfaceStepResult::LaunchToOrbit => {
                    *mode = ScreenMode::System;
                }
                SurfaceStepResult::StartRobotCombat => {
                    let seed = (*turn as u64).wrapping_mul(8831) ^ galaxy.seed;
                    let battle = CombatState::new_rover(seed, player.main_quest.ai_revealed, player.main_quest.scenario == StoryScenario::EventHorizon, player.main_quest.completed, opts.lang == Lang::En);
                    let prev = std::mem::replace(mode, ScreenMode::System);
                    sound::beep(opts.sound_enabled);
                    *mode = ScreenMode::Combat { battle, return_to: Box::new(prev) };
                }
                SurfaceStepResult::StartRaceRobotCombat => {
                    let seed = (*turn as u64).wrapping_mul(8831) ^ galaxy.seed;
                    let battle = CombatState::new_race_boss(seed, 3, 1);
                    let prev = std::mem::replace(mode, ScreenMode::System);
                    sound::beep(opts.sound_enabled);
                    *mode = ScreenMode::Combat { battle, return_to: Box::new(prev) };
                }
                SurfaceStepResult::TerraformPlanet => {
                    let p_idx = surf.planet_idx;
                    player.race_quests.has_terraformer = false;
                    player.race_quests.colony = Some((sys.id, p_idx));
                    let p = &sys.planets[p_idx];
                    let plan = p.generate_colony_plan(map_w, map_h, 0);
                    let (bx, by) = (plan.spawn_x, plan.spawn_y);
                    log.push(format!("ТЕРРАФОРМИРОВАНИЕ ЗАВЕРШЕНО! Планета {} теперь ваша столица!", p.name));
                    *mode = ScreenMode::City { planet_idx: p_idx, px: bx, py: by, plan, active_building: None };
                }
                SurfaceStepResult::Stay => {
                    if matches!(code, KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right | KeyCode::Char('w' | 'a' | 's' | 'd' | 'ц' | 'ф' | 'ы' | 'в')) {
                        let mut rng = world::SeedRng::new((*turn as u64).wrapping_mul(6151) ^ galaxy.seed);
                        if player.ship.rover_charge > 25 && rng.chance(4) {
                            let battle = CombatState::new_rover(rng.next_u64(), player.main_quest.ai_revealed, player.main_quest.scenario == StoryScenario::EventHorizon, player.main_quest.completed, opts.lang == Lang::En);
                            let prev = std::mem::replace(mode, ScreenMode::System);
                            sound::beep(opts.sound_enabled);
                    *mode = ScreenMode::Combat { battle, return_to: Box::new(prev) };
                        }
                    }
                }
            }
        }
        ScreenMode::Combat { battle, return_to } => {
            match battle.handle_key(code, player, turn, log) {
                CombatOutcome::Ongoing => {}
                CombatOutcome::Victory => {
                    sound::beep(opts.sound_enabled);
                    if battle.boss_tag == Some(3) {
                        *mode = ScreenMode::EndingChoice;
                    } else if battle.boss_tag == Some(10) && player.race_quests.progress[0] < 3 {
                        let wave = player.race_quests.progress[0] + 1;
                        *battle = CombatState::new_race_boss(galaxy.seed ^ (wave as u64 * 991), 0, wave);
                    } else {
                        let prev = std::mem::replace(return_to.as_mut(), ScreenMode::System);
                        *mode = prev;
                    }
                }
                CombatOutcome::Escaped => {
                    let prev = std::mem::replace(return_to.as_mut(), ScreenMode::System);
                    *mode = prev;
                }
                CombatOutcome::Defeat => {
                    *mode = ScreenMode::GameOver;
                }
            }
        }
        ScreenMode::GameOver => {}
        ScreenMode::EndingChoice => {
            let ch = match code {
                KeyCode::Char('1') => 1,
                KeyCode::Char('2') => 2,
                KeyCode::Char('3') => 3,
                _ => 0,
            };
            if apply_ending_choice(ch, player, log) {
                *mode = ScreenMode::System;
            }
        }
    }
}

