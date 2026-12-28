use std::io::{Stdout, Write};
use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
};
use crate::palette;

/// Динамический буфер экрана:
/// - pixels: сетка width x (height * 2) для графики через символы '▄'
/// - text: сетка width x height для наложения кириллицы и рамок поверх графики
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pixels: Vec<Color>,
    text: Vec<Option<(char, Color)>>,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        let w = width.max(1);
        let h = height.max(1);
        Self {
            width: w,
            height: h,
            pixels: vec![Color::Black; w * (h * 2)],
            text: vec![None; w * h],
        }
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        let w = width.max(1);
        let h = height.max(1);
        if self.width != w || self.height != h {
            self.width = w;
            self.height = h;
            self.pixels = vec![Color::Black; w * (h * 2)];
            self.text = vec![None; w * h];
        }
    }

    pub fn pix_width(&self) -> usize {
        self.width
    }

    pub fn pix_height(&self) -> usize {
        self.height * 2
    }

    pub fn clear(&mut self) {
        self.pixels.fill(Color::Black);
        self.text.fill(None);
    }

    /// Установить псевдопиксель
    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color) {
        let pw = self.pix_width() as i32;
        let ph = self.pix_height() as i32;
        if x >= 0 && x < pw && y >= 0 && y < ph {
            self.pixels[y as usize * self.width + x as usize] = color;
        }
    }

    /// Установить псевдопиксель с дизерингом по яркости (0.0 .. 1.0)
    pub fn set_pixel_lit(&mut self, x: i32, y: i32, intensity: f32) {
        let pw = self.pix_width() as i32;
        let ph = self.pix_height() as i32;
        if x >= 1 && x < pw - 1 && y >= 2 && y < ph - 2 {
            let color = palette::dither_light(x as usize, y as usize, intensity);
            self.pixels[y as usize * self.width + x as usize] = color;
        }
    }

    /// Нарисовать заполненный круг в псевдопикселях
    pub fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, color: Color) {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    self.set_pixel(cx + dx, cy + dy, color);
                }
            }
        }
    }

    /// Мягкое радиальное свечение с дизерингом (для звёзд, двигателей, взрывов, маяков)
    /// max_intensity: яркость в центре (обычно 0.6 .. 1.0)
    /// falloff: резкость затухания (1.3 — мягкое свечение, 2.0 — компактное)
    pub fn draw_glow(&mut self, cx: i32, cy: i32, radius: i32, max_intensity: f32, falloff: f32) {
        if radius <= 0 {
            return;
        }
        let r_f = radius as f32;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let dist = ((dx * dx + dy * dy) as f32).sqrt();
                if dist <= r_f {
                    let norm = (1.0 - dist / r_f).max(0.0);
                    let intensity = norm.powf(falloff) * max_intensity;
                    if intensity > 0.04 {
                        self.set_pixel_lit(cx + dx, cy + dy, intensity);
                    }
                }
            }
        }
    }

    /// Процедурная фоновая туманность строго внутри окна карты (с отступом от рамок)
    pub fn draw_nebula(&mut self, map_w: usize, map_h: usize, seed: u64, max_intensity: f32) {
        let max_x = map_w.saturating_sub(1).min(self.pix_width());
        let max_y = (map_h * 2).saturating_sub(2).min(self.pix_height());
        let s1 = ((seed & 0xFF) as f32) * 0.05;
        let s2 = (((seed >> 8) & 0xFF) as f32) * 0.05;

        for y in 2..max_y {
            for x in 1..max_x {
                let fx = (x as f32) * 0.04 + s1;
                let fy = (y as f32) * 0.04 + s2;
                let cloud = ((fx + fy * 0.7).sin() * (fy - fx * 0.5).cos()) * 0.5 + 0.5;
                // Детерминированный шум по координатам, убирающий полосы дизеринга
                let hash = ((x as u64).wrapping_mul(374761393) ^ (y as u64).wrapping_mul(668265263) ^ seed) & 0xFF;
                let noise = (hash as f32) / 255.0;
                if cloud > 0.58 && noise < (cloud - 0.58) * max_intensity * 3.0 {
                    let color = palette::slot_color(1);
                    self.pixels[y * self.width + x] = color;
                }
            }
        }
    }

    /// Нарисовать спрайт из строкового шаблона ('.' - прозрачный)
    pub fn draw_sprite(&mut self, x: i32, y: i32, sprite: &[&str], palette: &[(char, Color)]) {
        for (row_idx, row) in sprite.iter().enumerate() {
            for (col_idx, ch) in row.chars().enumerate() {
                if ch == '.' {
                    continue;
                }
                if let Some((_, color)) = palette.iter().find(|(k, _)| *k == ch) {
                    self.set_pixel(x + col_idx as i32, y + row_idx as i32, *color);
                }
            }
        }
    }

    /// Вывести строку текста с автоматической обрезкой по ширине экрана
    pub fn draw_text(&mut self, cx: usize, cy: usize, text: &str, color: Color) {
        if cy >= self.height {
            return;
        }
        for (i, ch) in text.chars().enumerate() {
            let x = cx + i;
            if x >= self.width {
                break;
            }
            self.text[cy * self.width + x] = Some((ch, color));
        }
    }

    /// Вывести текст с ограничением по максимальной длине (чтобы не вылезать за правую рамку)
    pub fn draw_text_clipped(&mut self, cx: usize, cy: usize, max_len: usize, text: &str, color: Color) {
        if cy >= self.height || max_len == 0 {
            return;
        }
        for (i, ch) in text.chars().take(max_len).enumerate() {
            let x = cx + i;
            if x >= self.width {
                break;
            }
            self.text[cy * self.width + x] = Some((ch, color));
        }
    }

    /// Вывести текст с переносом по словам (возвращает количество занятых строк)
    pub fn draw_text_wrapped(&mut self, cx: usize, cy: usize, max_w: usize, text: &str, color: Color) -> usize {
        if max_w == 0 || cy >= self.height {
            return 0;
        }
        let mut line = String::new();
        let mut row = cy;
        let mut lines_used = 0;

        for word in text.split_whitespace() {
            let w_len = word.chars().count();
            let cur_len = line.chars().count();
            if cur_len == 0 {
                line.push_str(word);
            } else if cur_len + 1 + w_len <= max_w {
                line.push(' ');
                line.push_str(word);
            } else {
                self.draw_text(cx, row, &line, color);
                row += 1;
                lines_used += 1;
                if row >= self.height {
                    return lines_used;
                }
                line.clear();
                line.push_str(word);
            }
        }
        if !line.is_empty() && row < self.height {
            self.draw_text(cx, row, &line, color);
            lines_used += 1;
        }
        lines_used
    }

    /// Нарисовать рамку в символьных координатах
    pub fn draw_box(&mut self, x: usize, y: usize, w: usize, h: usize, title: &str, color: Color) {
        if w < 2 || h < 2 {
            return;
        }
        self.draw_text(x, y, "┌", color);
        self.draw_text(x + w - 1, y, "┐", color);
        self.draw_text(x, y + h - 1, "└", color);
        self.draw_text(x + w - 1, y + h - 1, "┘", color);

        for i in 1..(w - 1) {
            self.draw_text(x + i, y, "─", color);
            self.draw_text(x + i, y + h - 1, "─", color);
        }
        for j in 1..(h - 1) {
            self.draw_text(x, y + j, "│", color);
            self.draw_text(x + w - 1, y + j, "│", color);
        }
        if !title.is_empty() && w > title.chars().count() + 4 {
            self.draw_text(x + 2, y, &format!(" {} ", title), color);
        }
    }

    /// Сборка кадра и отправка в TTY
    pub fn render(&self, stdout: &mut Stdout) -> std::io::Result<()> {
        let mut last_fg = Color::Reset;
        let mut last_bg = Color::Reset;

        for row in 0..self.height {
            queue!(stdout, MoveTo(0, row as u16))?;
            for col in 0..self.width {
                let top_pix = self.pixels[(row * 2) * self.width + col];
                let bot_pix = self.pixels[(row * 2 + 1) * self.width + col];

                let (ch, fg, bg) = if let Some((text_ch, text_color)) = self.text[row * self.width + col] {
                    (text_ch, text_color, top_pix)
                } else if top_pix == bot_pix {
                    (' ', top_pix, top_pix)
                } else {
                    ('▄', bot_pix, top_pix)
                };

                if fg != last_fg {
                    queue!(stdout, SetForegroundColor(fg))?;
                    last_fg = fg;
                }
                if bg != last_bg {
                    queue!(stdout, SetBackgroundColor(bg))?;
                    last_bg = bg;
                }
                queue!(stdout, Print(ch))?;
            }
        }
        queue!(stdout, ResetColor)?;
        stdout.flush()
    }
}

