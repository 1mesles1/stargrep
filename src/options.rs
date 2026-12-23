use crossterm::style::Color;
use crate::canvas::Canvas;
use crate::player::{AugMode, PlayerState};
use crate::sound::beep;
use crate::world::SeedRng;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoryScenario {
    EchoProtocol, // Сюжет 1: Протокол: Эхо (Амнезия и Древний ИИ)
    EventHorizon, // Сюжет 2: Горизонт Событий (Черная дыра и Культ Бездны)
}

impl StoryScenario {
    pub fn name(self) -> &'static str {
        match self {
            Self::EchoProtocol => "Протокол: Эхо",
            Self::EventHorizon => "Горизонт Событий",
        }
    }
    pub fn toggle(self) -> Self {
        match self {
            Self::EchoProtocol => Self::EventHorizon,
            Self::EventHorizon => Self::EchoProtocol,
        }
    }
}

#[derive(Clone, Copy)]
pub struct GameOptions {
    pub sound_enabled: bool,
    pub hyper_events: bool,
    pub scenario: StoryScenario,
}

impl GameOptions {
    pub fn new() -> Self {
        Self {
            sound_enabled: true,
            hyper_events: true,
            scenario: StoryScenario::EchoProtocol,
        }
    }
}

pub fn draw_story_intro(canvas: &mut Canvas, cols: usize, rows: usize, scenario: StoryScenario) {
    let box_w = cols.saturating_sub(10).min(74);
    let box_h = 16;
    let bx = cols.saturating_sub(box_w) / 2;
    let by = rows.saturating_sub(box_h) / 2;

    for y in by..(by + box_h) {
        for x in bx..(bx + box_w) {
            canvas.set_pixel(x as i32, (y * 2) as i32, Color::Black);
            canvas.set_pixel(x as i32, (y * 2 + 1) as i32, Color::Black);
            canvas.draw_text(x, y, " ", Color::White);
        }
    }

    let (title, lines, col) = match scenario {
        StoryScenario::EchoProtocol => (
            "ПРОЛОГ: ПРОТОКОЛ «ЭХО»",
            [
                "Вы приходите в себя в кресле пилота дрейфующего корабля.",
                "Обшивка пробита неизвестным оружием, баки почти пусты,",
                "а ваша память стерта принудительным защитным импульсом.",
                "В бортовом журнале уцелел лишь один шифр — «STARGREP».",
                "Восстановите корабль, выясните правду о своем прошлом",
                "и остановите пробуждающуюся угрозу на краю галактики.",
            ],
            Color::Cyan,
        ),
        StoryScenario::EventHorizon => (
            "ПРОЛОГ: ГОРИЗОНТ СОБЫТИЙ",
            [
                "Дальние маяки зафиксировали невозможную аномалию: древняя",
                "искусственная черная дыра начала стремительно расти,",
                "угрожая поглотить весь звездный сектор. Вокруг разлома",
                "уже собираются фанатики таинственного Культа Бездны.",
                "Добудьте замеры аномалии на границе сектора и объедините",
                "пять враждующих рас для создания Стабилизатора.",
            ],
            Color::Magenta,
        ),
    };

    canvas.draw_box(bx, by, box_w, box_h, title, col);
    for (i, line) in lines.iter().enumerate() {
        canvas.draw_text_clipped(bx + 3, by + 3 + i, box_w.saturating_sub(6), line, Color::White);
    }
    canvas.draw_text(bx + 3, by + box_h - 3, "[Enter / Пробел] Приступить к полету", Color::Yellow);
}

pub fn draw_options_menu(canvas: &mut Canvas, cols: usize, rows: usize, opts: GameOptions, can_change_scenario: bool) {
    let box_w = 48;
    let box_h = 15;
    let bx = cols.saturating_sub(box_w) / 2;
    let by = rows.saturating_sub(box_h) / 2;

    for y in by..(by + box_h) {
        for x in bx..(bx + box_w) {
            canvas.set_pixel(x as i32, (y * 2) as i32, Color::Black);
            canvas.set_pixel(x as i32, (y * 2 + 1) as i32, Color::Black);
            canvas.draw_text(x, y, " ", Color::White);
        }
    }

    canvas.draw_box(bx, by, box_w, box_h, "ОПЦИИ ИГРЫ", Color::Cyan);

    let snd_txt = if opts.sound_enabled { "[1] Звук терминала (BEL): ВКЛ" } else { "[1] Звук терминала (BEL): ВЫКЛ" };
    let evt_txt = if opts.hyper_events { "[2] Случайные события в прыжке: ВКЛ" } else { "[2] Случайные события в прыжке: ВЫКЛ" };

    canvas.draw_text(bx + 4, by + 3, snd_txt, if opts.sound_enabled { Color::Green } else { Color::DarkGrey });
    canvas.draw_text(bx + 4, by + 5, evt_txt, if opts.hyper_events { Color::Green } else { Color::DarkGrey });
    let (sc_txt, sc_col) = if can_change_scenario {
        (format!("[3] Сюжет: {}", opts.scenario.name()), Color::Magenta)
    } else {
        (format!("[-] Сюжет: {} (в новой игре)", opts.scenario.name()), Color::DarkGrey)
    };
    canvas.draw_text(bx + 4, by + 7, &sc_txt, sc_col);
    canvas.draw_text(bx + 4, by + 10, "[4 / Esc] Назад в меню", Color::Yellow);
}

/// Случайные события при гиперпрыжке (работают, если включены в Опциях)
pub fn trigger_hyperspace_event(seed: u64, player: &mut PlayerState, log: &mut Vec<String>, opts: GameOptions) {
    if !opts.hyper_events {
        return;
    }
    let mut rng = SeedRng::new(seed);
    if !rng.chance(35) {
        return;
    }

    match rng.range(0, 5) {
        0 => {
            let fuel_found = rng.range(8, 16);
            player.ship.fuel = (player.ship.fuel + fuel_found).min(player.ship.max_fuel);
            log.push(format!("ГИПЕР-СОБЫТИЕ: В коридоре прыжка подобран дрейфующий бак (+{} топлива)!", fuel_found));
            beep(opts.sound_enabled);
        }
        1 => {
            if player.hero.aug_mode == AugMode::PsiCrystals {
                log.push("ГИПЕР-СОБЫТИЕ: Пси-кристаллы заранее предупредили о гравитационном вихре — урон предотвращен!".to_string());
            } else {
                let dmg = rng.range(4, 10);
                player.ship.hull = (player.ship.hull - dmg).max(1);
                log.push(format!("ГИПЕР-СОБЫТИЕ: Корабль задел гравитационный шторм в подпространстве (-{} HP)!", dmg));
                beep(opts.sound_enabled);
            }
        }
        2 => {
            if player.cargo_free() >= 1 {
                player.ship.scrap_tons += 1;
                log.push("ГИПЕР-СОБЫТИЕ: Из вихря выбросило обломок древнего зонда (+1 т лома в трюм).".to_string());
                beep(opts.sound_enabled);
            } else {
                let creds = rng.range(35, 75);
                player.ship.credits += creds;
                log.push(format!("ГИПЕР-СОБЫТИЕ: Перехвачен забытый кредитный чип (+{} кр.).", creds));
                beep(opts.sound_enabled);
            }
        }
        3 => {
            let charge = rng.range(10, 25);
            player.ship.rover_charge = (player.ship.rover_charge + charge).min(100);
            log.push(format!("ГИПЕР-СОБЫТИЕ: Статический разряд гипертуннеля подзарядил вездеход (+{}%).", charge));
        }
        _ => {
            let msgs = [
                "ЭХО ПУСТОТЫ: На частоте 404 зафиксирован сигнал «STARGREP... ЖДЕМ...».",
                "ПЕРЕХВАТ: Торговый конвой Киборгов сообщает о пиратах на окраинах сектора.",
                "АНОМАЛИЯ: Датчики засекли силуэт огромного корабля на параллельном курсе.",
            ];
            log.push(msgs[(rng.next_u64() as usize) % msgs.len()].to_string());
        }
    }
}
