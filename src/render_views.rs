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

    // 2. Фоновые звёзды разной яркости
    let mut star_rng = SeedRng::from_parts(galaxy.seed, sys.id, 99);
    for i in 0..38 {
        let sx = star_rng.range(2, map_pix_w - 3);
        let sy = star_rng.range(4, map_pix_h - 4);
        let brightness = if i % 6 == 0 {
            0.85
        } else if i % 3 == 0 {
            0.55
        } else {
            0.32
        };
        canvas.set_pixel_lit(sx, sy, brightness);
    }

    // 3. Звезда в центре с многослойным свечением и короной
    let star_x = map_pix_w / 2;
    let star_y = map_pix_h / 2;
    canvas.draw_glow(star_x, star_y, 9, 0.98, 1.45);
    canvas.fill_circle(star_x, star_y, 3, sys.star_color);
    canvas.fill_circle(star_x, star_y, 2, Color::Grey);

    // Тонкие лучи короны
    for d in 4..=8 {
        let fade = 1.0 - ((d - 4) as f32 / 5.0);
        canvas.set_pixel_lit(star_x - d, star_y, fade * 0.75);
        canvas.set_pixel_lit(star_x + d, star_y, fade * 0.75);
        canvas.set_pixel_lit(star_x, star_y - d, fade * 0.75);
        canvas.set_pixel_lit(star_x, star_y + d, fade * 0.75);
    }

    // 4. Аккуратные цельные планеты (адаптировано под 8-цветную палитру TTY)
    for p in &sys.planets {
        let (px, py) = planet_screen_pos(p.orbit_radius, p.angle_deg, star_x, star_y);
        let is_col = player.race_quests.colony == Some((sys.id, p.id));
        let r: i32 = if p.inhabited || is_col { 3 } else { 2 };

        let to_star_x = (star_x - px) as f32;
        let to_star_y = (star_y - py) as f32;
        let len = (to_star_x * to_star_x + to_star_y * to_star_y).sqrt().max(1.0);
        let nx = to_star_x / len;
        let ny = to_star_y / len;

        // Подбираем чистый контрастный цвет из нашей 8-цветной палитры
        let body_col = if is_col || p.inhabited {
            crate::palette::slot_color(6) // Яркий циан для обитаемых планет и колоний
        } else if p.id % 3 == 0 {
            crate::palette::slot_color(4) // Золотистый для газовых/пустынных
        } else if p.id % 3 == 1 {
            crate::palette::slot_color(5) // Глубокий морской для ледяных/водных
        } else {
            crate::palette::slot_color(7) // Светлый для каменных
        };
        let shadow_col = crate::palette::slot_color(1); // Глубокий тёмно-синий для тени (не светло-серый!)
        let highlight_col = crate::palette::slot_color(7); // Яркий блик

        // Задняя часть кольца
        let has_ring = r >= 3 && (p.id % 2 == 1);
        if has_ring {
            for rx in -(r + 3)..=(r + 3) {
                if rx.abs() > r {
                    let ry = rx / 3;
                    canvas.set_pixel(px + rx, py + ry, shadow_col);
                }
            }
        }

        // Цельный круглый диск планеты
        let r_f = r as f32 + 0.25;
        for dy in -r..=r {
            for dx in -(r + 1)..=(r + 1) {
                let adj_x = (dx as f32) * 0.85;
                let dist = (adj_x * adj_x + (dy as f32) * (dy as f32)).sqrt();
                if dist > r_f {
                    continue;
                }

                let dot = (adj_x * nx + (dy as f32) * ny) / r_f;
                let col = if dot > 0.65 && body_col != highlight_col {
                    highlight_col
                } else if dot > -0.35 {
                    body_col
                } else {
                    shadow_col
                };
                canvas.set_pixel(px + dx, py + dy, col);
            }
        }

        // Передняя тонкая линия кольца
        if has_ring {
            for rx in -(r + 2)..=(r + 2) {
                let ry = rx / 3;
                canvas.set_pixel(px + rx, py + ry, highlight_col);
            }
        }
        let lx = (px as usize).saturating_sub(4);
        let ly = ((py / 2) as usize).saturating_sub(2);
        let tag = if is_col {
            if lang == Lang::En { format!("{} [Colony]", p.name) } else { format!("{} [Колония]", p.name) }
        } else if p.inhabited {
            if lang == Lang::En { format!("{} [City]", p.name) } else { format!("{} [Город]", p.name) }
        } else {
            p.name.clone()
        };
        let draw_x = if px < star_x { (px as usize).saturating_sub(tag.chars().count().saturating_sub(1)) } else { lx };
        canvas.draw_text_clipped(draw_x, ly, map_w.saturating_sub(draw_x + 1), &tag, body_col);
    }

    let ship_sprite = [".W.", "CWC", "R.R"];
    let ship_palette = [('W', Color::Grey), ('C', Color::DarkCyan), ('R', Color::DarkRed)];
    canvas.draw_sprite(player.ship.x - 1, player.ship.y - 1, &ship_sprite, &ship_palette);

    let sys_race = if sys.race == Race::AncientAI && !player.main_quest.ai_revealed {
        if lang == Lang::En { "Unknown Threat" } else { "Неизвестная угроза" }
    } else {
        sys.race.name_lang(lang)
    };
    canvas.draw_box(
        0,
        0,
        map_w,
        map_h,
        &if lang == Lang::En {
            format!("SYSTEM: {} ({})", sys.name, sys_race)
        } else {
            format!("СИСТЕМА: {} ({})", sys.name, sys_race)
        },
        sys.race.color(),
    );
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
    if s.is_citadel
        && citadel_unlocked
        && (q == "горизонт-0"
            || q == "horizon-0"
            || q == "горизонт"
            || q == "horizon"
            || q == "колыбель"
            || q == "cradle")
    {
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

    // Подсветка выбранной и текущей систем мягким свечением
    if let Some(idx) = locked {
        let sel = &galaxy.systems[idx];
        let (sx, sy) = galaxy_star_pos(sel.gx, sel.gy, map_pix_w, map_pix_h);
        canvas.draw_glow(sx, sy, 6, 0.72, 1.5);
    }
    let (cur_sx, cur_sy) = galaxy_star_pos(cur_sys.gx, cur_sys.gy, map_pix_w, map_pix_h);
    canvas.draw_glow(cur_sx, cur_sy, 4, 0.55, 1.6);

    for (i, s) in galaxy.systems.iter().enumerate() {
        if s.is_citadel && !unlocked {
            continue;
        }
        let (sx, sy) = galaxy_star_pos(s.gx, s.gy, map_pix_w, map_pix_h);
        let matched = has_query && system_matches_query(s, search_query, unlocked);

        if matched {
            canvas.draw_glow(sx, sy, 4, 0.75, 1.5);
        }

        let col = if has_query {
            if matched { Color::DarkYellow } else { Color::DarkRed }
        } else if s.race == Race::AncientAI && !player.main_quest.ai_revealed {
            Color::DarkRed
        } else {
            s.race.color()
        };
        canvas.set_pixel(sx, sy, col);

        if matched {
            canvas.set_pixel(sx - 1, sy, Color::Grey);
            canvas.set_pixel(sx + 1, sy, Color::Grey);
        }

        if i == player.ship.system_id {
            canvas.set_pixel(sx - 2, sy, Color::Grey);
            canvas.set_pixel(sx + 2, sy, Color::Grey);
        }
    }

    let cross_col = if locked.is_some() { Color::DarkYellow } else { Color::Grey };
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
        let _sel_race = if sel.race == Race::AncientAI && !player.main_quest.ai_revealed {
            if lang == Lang::En { "Unknown" } else { "Неизвестно" }
        } else {
            sel.race.name()
        };

        let lx = (sx as usize + 2).min(map_w.saturating_sub(18));
        let ly = ((sy / 2) as usize).saturating_sub(1).max(1);
        canvas.draw_text_clipped(lx, ly, map_w.saturating_sub(lx + 1), &sel.name, Color::Grey);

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

    canvas.draw_box(0, 0, map_w, map_h, &title, Color::DarkCyan);

    if search_active || has_query {
        let prompt = if search_active {
            format!(" stargrep: {}_ ", search_query)
        } else if lang == Lang::En {
            format!(" stargrep: {} (press [/] or [Esc]) ", search_query)
        } else {
            format!(" stargrep: {} (нажмите [/] или [Esc]) ", search_query)
        };
        canvas.draw_text_clipped(2, 1, map_w.saturating_sub(4), &prompt, Color::Grey);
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
            canvas.draw_text(rx, ry, "·", Color::DarkRed);
        }
    }

    for d in &plan.decors {
        let (ch, col) = match d.kind {
            DecorKind::Tree => ("♣", Color::DarkGreen),
            DecorKind::Water => ("≈", Color::DarkBlue),
            DecorKind::Rock => ("▲", Color::Grey),
        };
        canvas.draw_text(d.x, d.y, ch, col);
    }

    for b in &plan.buildings {
        let (short, _, col) = b.kind.label_lang(lang);
        canvas.draw_box(b.x, b.y, b.w, b.h, "", col);
        canvas.draw_text_clipped(b.x + 1, b.y + (b.h / 2), b.w.saturating_sub(2), short, col);
        canvas.draw_text(b.x + b.w / 2, b.y + b.h - 1, "▒", Color::Grey);
    }

    // Ореол вокруг героя и сам герой
    canvas.set_pixel(px as i32, (py * 2) as i32, Color::DarkYellow);
    canvas.set_pixel(px as i32, (py * 2 + 1) as i32, Color::DarkCyan);

    canvas.draw_box(
        0,
        0,
        map_w,
        map_h,
        &if lang == Lang::En {
            format!("CITY: {} (Launch only from Spaceport)", planet_name)
        } else {
            format!("ГОРОД: {} (Вылет только из Космопорта)", planet_name)
        },
        Color::DarkCyan,
    );
}

