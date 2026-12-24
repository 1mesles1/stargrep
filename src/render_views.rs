use crossterm::style::Color;
use crate::canvas::Canvas;
use crate::city_actions::BuildingMenu;
use crate::options::Lang;
use crate::player::PlayerState;
use crate::world::{CityPlan, DecorKind, Galaxy, Race, SeedRng};

pub fn planet_screen_pos(orbit_r: i32, angle_deg: i32, star_x: i32, star_y: i32) -> (i32, i32) {
    let rad = (angle_deg as f32).to_radians();
    let px = star_x + ((orbit_r as f32) * 1.4 * rad.cos()) as i32;
    let py = star_y + ((orbit_r as f32) * 0.85 * rad.sin()) as i32;
    (px, py)
}

pub fn draw_system_view(
    canvas: &mut Canvas,
    map_w: usize,
    map_h: usize,
    player: &PlayerState,
    galaxy: &Galaxy,
    lang: Lang,
) {
    let map_pix_w = map_w as i32;
    let map_pix_h = (map_h * 2) as i32;
    let sys = &galaxy.systems[player.ship.system_id];

    let mut star_rng = SeedRng::from_parts(galaxy.seed, sys.id, 99);
    for _ in 0..25 {
        canvas.set_pixel(star_rng.range(2, map_pix_w - 3), star_rng.range(4, map_pix_h - 4), Color::DarkGrey);
    }

    // Звезда с короткими лучами (выступ на 1 клетку)
    let star_x = map_pix_w / 2;
    let star_y = map_pix_h / 2;
    canvas.fill_circle(star_x, star_y, 5, sys.star_color);
    canvas.set_pixel(star_x - 6, star_y, sys.star_color);
    canvas.set_pixel(star_x + 6, star_y, sys.star_color);
    canvas.set_pixel(star_x, star_y - 6, sys.star_color);
    canvas.set_pixel(star_x, star_y + 6, sys.star_color);
    for d in 4..=5 {
        canvas.set_pixel(star_x - d, star_y - d, sys.star_color);
        canvas.set_pixel(star_x + d, star_y - d, sys.star_color);
        canvas.set_pixel(star_x - d, star_y + d, sys.star_color);
        canvas.set_pixel(star_x + d, star_y + d, sys.star_color);
    }

    // Планеты — ровные квадраты прежнего размера
    for p in &sys.planets {
        let (px, py) = planet_screen_pos(p.orbit_radius, p.angle_deg, star_x, star_y);
        let is_col = player.race_quests.colony == Some((sys.id, p.id));
        let half = if p.inhabited || is_col { 2 } else { 1 };
        for dy in -half..=half {
            for dx in -half..=half {
                canvas.set_pixel(px + dx, py + dy, p.color);
            }
        }
        let lx = (px as usize).saturating_sub(4);
        let ly = ((py / 2) as usize).saturating_sub(2);
        let tag = if is_col { if lang == Lang::En { format!("{} [Colony]", p.name) } else { format!("{} [Колония]", p.name) } } else if p.inhabited { if lang == Lang::En { format!("{} [City]", p.name) } else { format!("{} [Город]", p.name) } } else { p.name.clone() };
        canvas.draw_text_clipped(lx, ly, map_w.saturating_sub(lx + 1), &tag, p.color);
    }

    // Компактный корабль 3x3
    let ship_sprite = [".W.", "CWC", "R.R"];
    let ship_palette = [('W', Color::White), ('C', Color::Cyan), ('R', Color::DarkRed)];
    canvas.draw_sprite(player.ship.x - 1, player.ship.y - 1, &ship_sprite, &ship_palette);

    let sys_race = if sys.race == Race::AncientAI && !player.main_quest.ai_revealed {
        if lang == Lang::En { "Unknown Threat" } else { "Неизвестная угроза" }
    } else {
        sys.race.name_lang(lang)
    };
    canvas.draw_box(0, 0, map_w, map_h, &if lang == Lang::En { format!("SYSTEM: {} ({})", sys.name, sys_race) } else { format!("СИСТЕМА: {} ({})", sys.name, sys_race) }, sys.race.color());
}

pub fn galaxy_star_pos(gx: i32, gy: i32, map_pix_w: i32, map_pix_h: i32) -> (i32, i32) {
    let sx = 4 + ((gx * (map_pix_w - 8)) / 1000);
    let sy = 6 + ((gy * (map_pix_h - 12)) / 1000);
    (sx, sy)
}

pub fn find_nearest_system(
    cx: i32,
    cy: i32,
    map_pix_w: i32,
    map_pix_h: i32,
    galaxy: &Galaxy,
    citadel_unlocked: bool,
) -> Option<usize> {
    let mut best_idx = None;
    let mut best_dist_sq = 25;
    for (i, s) in galaxy.systems.iter().enumerate() {
        if s.is_citadel && !citadel_unlocked {
            continue;
        }
        let (sx, sy) = galaxy_star_pos(s.gx, s.gy, map_pix_w, map_pix_h);
        let d2 = (sx - cx).pow(2) + (sy - cy).pow(2);
        if d2 <= best_dist_sq {
            best_dist_sq = d2;
            best_idx = Some(i);
        }
    }
    best_idx
}

pub fn system_matches_query(s: &crate::world::StarSystem, query: &str, citadel_unlocked: bool) -> bool {
    if s.is_citadel && !citadel_unlocked {
        return false;
    }
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return false;
    }
    if s.is_citadel && citadel_unlocked && (q == "горизонт-0" || q == "horizon-0" || q == "горизонт" || q == "horizon" || q == "колыбель" || q == "cradle") {
        return true;
    }
    if s.name.to_lowercase().contains(&q) {
        return true;
    }
    s.planets.iter().any(|p| p.name.to_lowercase().contains(&q))
}

pub fn draw_galaxy_view(
    canvas: &mut Canvas,
    map_w: usize,
    map_h: usize,
    cursor_x: i32,
    cursor_y: i32,
    search_query: &str,
    search_active: bool,
    player: &PlayerState,
    galaxy: &Galaxy,
    lang: Lang,
) {
    let map_pix_w = map_w as i32;
    let map_pix_h = (map_h * 2) as i32;
    let cur_sys = &galaxy.systems[player.ship.system_id];
    let unlocked = player.main_quest.stage >= 3;
    let locked = find_nearest_system(cursor_x, cursor_y, map_pix_w, map_pix_h, galaxy, unlocked);
    let has_query = !search_query.trim().is_empty();

    for (i, s) in galaxy.systems.iter().enumerate() {
        if s.is_citadel && !unlocked {
            continue;
        }
        let (sx, sy) = galaxy_star_pos(s.gx, s.gy, map_pix_w, map_pix_h);
        let matched = has_query && system_matches_query(s, search_query, unlocked);

        let col = if has_query {
            if matched { Color::Yellow } else { Color::DarkGrey }
        } else if s.race == Race::AncientAI && !player.main_quest.ai_revealed {
            Color::DarkGrey
        } else {
            s.race.color()
        };
        canvas.set_pixel(sx, sy, col);

        if matched {
            canvas.set_pixel(sx - 1, sy, Color::White);
            canvas.set_pixel(sx + 1, sy, Color::White);
        }

        if i == player.ship.system_id {
            canvas.set_pixel(sx - 2, sy, Color::White);
            canvas.set_pixel(sx + 2, sy, Color::White);
        }
    }

    let cross_col = if locked.is_some() { Color::Yellow } else { Color::White };
    canvas.set_pixel(cursor_x - 2, cursor_y, cross_col);
    canvas.set_pixel(cursor_x - 1, cursor_y, cross_col);
    canvas.set_pixel(cursor_x + 1, cursor_y, cross_col);
    canvas.set_pixel(cursor_x + 2, cursor_y, cross_col);
    canvas.set_pixel(cursor_x, cursor_y - 2, cross_col);
    canvas.set_pixel(cursor_x, cursor_y - 1, cross_col);
    canvas.set_pixel(cursor_x, cursor_y + 1, cross_col);
    canvas.set_pixel(cursor_x, cursor_y + 2, cross_col);

    let title = if let Some(idx) = locked {
        let sel = &galaxy.systems[idx];
        let (sx, sy) = galaxy_star_pos(sel.gx, sel.gy, map_pix_w, map_pix_h);
        let dist = (((sel.gx - cur_sys.gx).pow(2) + (sel.gy - cur_sys.gy).pow(2)) as f32).sqrt() as i32;
        let fuel_cost = if idx == player.ship.system_id { 0 } else { ((dist * 200) / 325).max(10) };
        let inh_count = sel.planets.iter().filter(|p| p.inhabited).count();
        let sel_race = if sel.race == Race::AncientAI && !player.main_quest.ai_revealed {
            if lang == Lang::En { "Unknown" } else { "Неизвестно" }
        } else {
            sel.race.name()
        };

        let lx = (sx as usize + 2).min(map_w.saturating_sub(18));
        let ly = ((sy / 2) as usize).saturating_sub(1).max(1);
        canvas.draw_text_clipped(lx, ly, map_w.saturating_sub(lx + 1), &sel.name, Color::Yellow);

        if lang == Lang::En {
            format!("{} | {} ({}) | Planets: {} (city: {}) | Fuel: {}", galaxy.name.to_uppercase(), sel.name, sel.race.name_lang(lang), sel.planets.len(), inh_count, fuel_cost)
        } else {
            format!("{} | {} ({}) | Планет: {} (гор: {}) | Топливо: {}", galaxy.name.to_uppercase(), sel.name, sel.race.name_lang(lang), sel.planets.len(), inh_count, fuel_cost)
        }
    } else if lang == Lang::En {
        format!("{} | Move cursor or press [/] to search", galaxy.name.to_uppercase())
    } else {
        format!("{} | Наведите крестик или нажмите [/] для поиска", galaxy.name.to_uppercase())
    };

    canvas.draw_box(0, 0, map_w, map_h, &title, Color::Cyan);

    if search_active || has_query {
        let prompt = if search_active {
            format!(" stargrep: {}_ ", search_query)
        } else {
            if lang == Lang::En { format!(" stargrep: {} (press [/] or [Esc]) ", search_query) } else { format!(" stargrep: {} (нажмите [/] или [Esc]) ", search_query) }
        };
        canvas.draw_text_clipped(2, 1, map_w.saturating_sub(4), &prompt, Color::Yellow);
    }
}


pub fn draw_city_view(
    canvas: &mut Canvas,
    map_w: usize,
    map_h: usize,
    planet_name: &str,
    px: usize,
    py: usize,
    plan: &CityPlan,
    active_building: &Option<BuildingMenu>,
    player: &PlayerState,
    galaxy: &Galaxy,
    lang: Lang,
) {
    if let Some(menu) = active_building {
        menu.draw(canvas, map_w, map_h, player, galaxy, lang);
        return;
    }

    for &(rx, ry) in &plan.road_points {
        let in_b = plan.buildings.iter().any(|b| rx >= b.x && rx < b.x + b.w && ry >= b.y && ry < b.y + b.h);
        if !in_b {
            canvas.draw_text(rx, ry, "·", Color::DarkGrey);
        }
    }

    for d in &plan.decors {
        let (ch, col) = match d.kind {
            DecorKind::Tree => ("♣", Color::DarkGreen),
            DecorKind::Water => ("≈", Color::Blue),
            DecorKind::Rock => ("▲", Color::Grey),
        };
        canvas.draw_text(d.x, d.y, ch, col);
    }

    for b in &plan.buildings {
        let (short, _, col) = b.kind.label_lang(lang);
        canvas.draw_box(b.x, b.y, b.w, b.h, "", col);
        canvas.draw_text_clipped(b.x + 1, b.y + (b.h / 2), b.w.saturating_sub(2), short, col);
        canvas.draw_text(b.x + b.w / 2, b.y + b.h - 1, "▒", Color::White);
    }

    // Герой — два разноцветных квадратика
    canvas.set_pixel(px as i32, (py * 2) as i32, Color::Yellow);
    canvas.set_pixel(px as i32, (py * 2 + 1) as i32, Color::Cyan);

    canvas.draw_box(0, 0, map_w, map_h, &if lang == Lang::En { format!("CITY: {} (Launch only from Spaceport)", planet_name) } else { format!("ГОРОД: {} (Вылет только из Космопорта)", planet_name) }, Color::Green);
}

