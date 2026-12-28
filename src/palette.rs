use crossterm::style::Color;
use std::env;
use std::io::{self, Write};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

static IS_LINUX_TTY: OnceLock<bool> = OnceLock::new();
static ACTIVE_THEME: AtomicU8 = AtomicU8::new(0);

fn is_tty() -> bool {
    *IS_LINUX_TTY.get_or_init(|| env::var("TERM").map(|t| t == "linux").unwrap_or(false))
}

pub struct TtyTheme {
    pub id: u8,
    pub colors: [&'static str; 8],
    pub rgb: [(u8, u8, u8); 8],
}

impl TtyTheme {
    /// Классический глубокий космос (жёлто-оранжевая звезда, тёмно-синяя туманность)
    pub const DEEP_SPACE: Self = Self {
        id: 0,
        colors: ["05060a", "101d3b", "6e230b", "cc521b", "f2ad29", "19526b", "4dd0e1", "f2f5f7"],
        rgb: [
            (5, 6, 10),
            (16, 29, 59),
            (110, 35, 11),
            (204, 82, 27),
            (242, 173, 41),
            (25, 82, 107),
            (77, 208, 225),
            (242, 245, 247),
        ],
    };

    /// Сектор с разломом Культа Бездны
    pub const VOID_RIFT: Self = Self {
        id: 1,
        colors: ["07040a", "220c30", "570a1c", "b01c36", "f55856", "442240", "c77dff", "f5eef8"],
        rgb: [
            (7, 4, 10),
            (34, 12, 48),
            (87, 10, 28),
            (176, 28, 54),
            (245, 88, 86),
            (68, 34, 64),
            (199, 125, 255),
            (245, 238, 248),
        ],
    };

    /// Поверхность планеты
    pub const BARREN_ICE: Self = Self {
        id: 2,
        colors: ["04080d", "0c1e30", "174363", "287a9c", "6bc4d1", "1b3236", "56cfe1", "eef8fa"],
        rgb: [
            (4, 8, 13),
            (12, 30, 48),
            (23, 67, 99),
            (40, 122, 156),
            (107, 196, 209),
            (27, 50, 54),
            (86, 207, 225),
            (238, 248, 250),
        ],
    };

    fn by_id(id: u8) -> &'static Self {
        match id {
            1 => &Self::VOID_RIFT,
            2 => &Self::BARREN_ICE,
            _ => &Self::DEEP_SPACE,
        }
    }
}

pub struct TtyPaletteGuard {
    is_linux_tty: bool,
}

impl TtyPaletteGuard {
    pub fn new() -> Self {
        Self { is_linux_tty: is_tty() }
    }

    pub fn apply(&self, theme: &TtyTheme) -> io::Result<()> {
        ACTIVE_THEME.store(theme.id, Ordering::Relaxed);
        if !self.is_linux_tty {
            return Ok(());
        }
        let mut stdout = io::stdout().lock();
        for (idx, hex) in theme.colors.iter().enumerate() {
            write!(stdout, "\x1b]P{}{}", idx, hex)?;
        }
        stdout.flush()
    }
}

impl Drop for TtyPaletteGuard {
    fn drop(&mut self) {
        if self.is_linux_tty {
            let mut stdout = io::stdout().lock();
            let _ = write!(stdout, "\x1b]R");
            let _ = stdout.flush();
        }
    }
}

#[inline]
pub fn slot_color(idx: u8) -> Color {
    let slot = (idx as usize).min(7);
    if is_tty() {
        match slot {
            0 => Color::Black,
            1 => Color::DarkRed,
            2 => Color::DarkGreen,
            3 => Color::DarkYellow,
            4 => Color::DarkBlue,
            5 => Color::DarkMagenta,
            6 => Color::DarkCyan,
            _ => Color::Grey,
        }
    } else {
        let theme = TtyTheme::by_id(ACTIVE_THEME.load(Ordering::Relaxed));
        let (r, g, b) = theme.rgb[slot];
        Color::Rgb { r, g, b }
    }
}

const LIGHT_GRADIENT: &[u8] = &[0, 1, 2, 3, 4, 7];

#[inline]
pub fn dither_light(x: usize, y: usize, intensity: f32) -> Color {
    let clamped = intensity.clamp(0.0, 0.999);
    let max_idx = LIGHT_GRADIENT.len() - 1;
    let scaled = clamped * (max_idx as f32);
    let idx = scaled as usize;
    let frac = scaled - (idx as f32);

    let bayer = (((x & 1) * 2 + (y & 1)) as f32) * 0.25;
    let palette_slot = if frac > bayer && idx < max_idx {
        LIGHT_GRADIENT[idx + 1]
    } else {
        LIGHT_GRADIENT[idx]
    };

    slot_color(palette_slot)
}

