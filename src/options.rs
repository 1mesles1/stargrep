use crossterm::style::Color;
use crate::canvas::Canvas;
use crate::player::{AugMode, PlayerState};
use crate::sound::beep;
use crate::world::SeedRng;

#[derive(Clone, Copy)]
pub struct GameOptions {
    pub sound_enabled: bool,
    pub hyper_events: bool,
}

impl GameOptions {
    pub fn new() -> Self {
        Self {
            sound_enabled: true,
            hyper_events: true,
        }
    }
}

pub fn draw_options_menu(canvas: &mut Canvas, cols: usize, rows: usize, opts: GameOptions) {
    let box_w = 48;
    let box_h = 13;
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
    canvas.draw_text(bx + 4, by + 8, "[3 / Esc] Назад в меню", Color::Yellow);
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
