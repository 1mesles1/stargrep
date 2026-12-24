use crossterm::style::Color;
use crate::options::Lang;

pub const SYSTEM_COUNT: usize = 120;

#[derive(Clone)]
pub struct SeedRng {
    state: u64,
}

impl SeedRng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed.wrapping_add(0x9E3779B97F4A7C15) }
    }

    pub fn from_parts(base_seed: u64, id1: usize, id2: usize) -> Self {
        let mixed = base_seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add((id1 as u64).wrapping_mul(1442695040888963407))
            .wrapping_add(id2 as u64);
        Self::new(mixed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    pub fn range(&mut self, min: i32, max_inclusive: i32) -> i32 {
        if min >= max_inclusive {
            return min;
        }
        let span = (max_inclusive - min + 1) as u64;
        min + (self.next_u64() % span) as i32
    }

    pub fn chance(&mut self, percent: i32) -> bool {
        self.range(1, 100) <= percent
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Race {
    Humans,
    Cyborgs,
    Reptilians,
    Insectoids,
    Psionics,
    AncientAI,
}

impl Race {
    pub fn name(self) -> &'static str {
        match self {
            Race::Humans => "Люди",
            Race::Cyborgs => "Киборги",
            Race::Reptilians => "Рептилоиды",
            Race::Insectoids => "Инсектоиды",
            Race::Psionics => "Псионики",
            Race::AncientAI => "Древний ИИ",
        }
    }

    pub fn name_lang(self, lang: Lang) -> &'static str {
        if lang == Lang::Ru { return self.name(); }
        match self {
            Race::Humans => "Humans",
            Race::Cyborgs => "Cyborgs",
            Race::Reptilians => "Reptilians",
            Race::Insectoids => "Insectoids",
            Race::Psionics => "Psionics",
            Race::AncientAI => "Ancient AI",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Race::Humans => Color::Cyan,
            Race::Cyborgs => Color::Blue,
            Race::Reptilians => Color::Green,
            Race::Insectoids => Color::Yellow,
            Race::Psionics => Color::Magenta,
            Race::AncientAI => Color::Red,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuildingKind {
    Spaceport,
    Shipyard,
    Armory,
    Bar,
    Exchange,
    Medbay,
    PsiSanctum,
    Hotel,
    Admin,
    SciCenter,
    BlackMarket,
    Bank,
    Palace,
}

impl BuildingKind {
    pub fn all() -> [BuildingKind; 12] {
        [
            BuildingKind::Spaceport,
            BuildingKind::Shipyard,
            BuildingKind::Armory,
            BuildingKind::Bar,
            BuildingKind::Exchange,
            BuildingKind::Medbay,
            BuildingKind::PsiSanctum,
            BuildingKind::Hotel,
            BuildingKind::Admin,
            BuildingKind::SciCenter,
            BuildingKind::BlackMarket,
            BuildingKind::Bank,
        ]
    }

    pub fn label_lang(self, lang: Lang) -> (&'static str, &'static str, Color) {
        if lang == Lang::Ru { return self.label(); }
        match self {
            BuildingKind::Spaceport => ("SPACEPORT", "Spaceport", Color::Cyan),
            BuildingKind::Shipyard => ("SHIPYARD", "Shipyard", Color::Blue),
            BuildingKind::Armory => ("ARMORY", "Armory", Color::Red),
            BuildingKind::SciCenter => ("SCIENCE", "Science Center", Color::Magenta),
            BuildingKind::Bar => ("BAR", "Space Bar", Color::Yellow),
            BuildingKind::Exchange => ("EXCHANGE", "Trade Exchange", Color::Green),
            BuildingKind::Medbay => ("MEDBAY", "Medbay (Implants)", Color::White),
            BuildingKind::PsiSanctum => ("PSI-HALL", "Psi Sanctum", Color::DarkMagenta),
            BuildingKind::Hotel => ("HOTEL", "Hotel", Color::DarkCyan),
            BuildingKind::Admin => ("ADMIN", "Administration", Color::Grey),
            BuildingKind::BlackMarket => ("B.MARKET", "Black Market", Color::DarkRed),
            BuildingKind::Bank => ("BANK", "Bank", Color::DarkGreen),
            BuildingKind::Palace => ("PALACE", "Personal Palace", Color::Yellow),
        }
    }

    pub fn label(self) -> (&'static str, &'static str, Color) {
        match self {
            BuildingKind::Spaceport => ("КОСМОПОРТ", "Космопорт", Color::Cyan),
            BuildingKind::Shipyard => ("ВЕРФЬ", "Верфь", Color::Blue),
            BuildingKind::Armory => ("ОРУЖИЕ", "Оружейная", Color::DarkYellow),
            BuildingKind::Bar => ("БАР", "Бар", Color::Yellow),
            BuildingKind::Exchange => ("БИРЖА", "Биржа", Color::Green),
            BuildingKind::Medbay => ("МЕДБЛОК", "Медблок (Импланты)", Color::Red),
            BuildingKind::PsiSanctum => ("ПСИ-ЗАЛ", "Пси-зал (Кристаллы)", Color::Magenta),
            BuildingKind::Hotel => ("ОТЕЛЬ", "Отель", Color::White),
            BuildingKind::Admin => ("АДМИН", "Администрация", Color::Grey),
            BuildingKind::SciCenter => ("НАУКА", "Научный центр", Color::Cyan),
            BuildingKind::BlackMarket => ("Ч.РЫНОК", "Черный рынок", Color::DarkRed),
            BuildingKind::Bank => ("БАНК", "Банк", Color::DarkGreen),
            BuildingKind::Palace => ("ДВОРЕЦ", "Личный Дворец", Color::Yellow),
        }
    }
}

pub struct CityBuilding {
    pub kind: BuildingKind,
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

pub enum DecorKind {
    Tree,
    Water,
    Rock,
}

pub struct CityDecor {
    pub x: usize,
    pub y: usize,
    pub kind: DecorKind,
}

pub struct CityPlan {
    pub buildings: Vec<CityBuilding>,
    pub road_points: Vec<(usize, usize)>,
    pub decors: Vec<CityDecor>,
    pub spawn_x: usize,
    pub spawn_y: usize,
}

pub struct Planet {
    pub id: usize,
    pub name: String,
    pub inhabited: bool,
    pub orbit_radius: i32,
    pub angle_deg: i32,
    pub color: Color,
    pub fuel_richness: i32,
    pub city_seed: u64,
}

impl Planet {
    pub fn generate_colony_plan(&self, map_w: usize, map_h: usize, extra_trees: usize) -> CityPlan {
        let mut rng = SeedRng::new(self.city_seed ^ 0x7777_AAAA);
        let kinds = [
            BuildingKind::Palace, BuildingKind::Spaceport, BuildingKind::Medbay, BuildingKind::SciCenter,
            BuildingKind::BlackMarket, BuildingKind::Bar, BuildingKind::Armory, BuildingKind::Shipyard,
            BuildingKind::Exchange, BuildingKind::Bank,
        ];
        let mut buildings: Vec<CityBuilding> = Vec::with_capacity(kinds.len());
        let (mut spawn_x, mut spawn_y) = (10, 6);

        for kind in kinds {
            let (short, _, _) = kind.label();
            let bw = (short.chars().count() + 2).max(8);
            let bh = if kind == BuildingKind::Palace { 4 } else { 3 };
            let mut bx = rng.range(4, map_w.saturating_sub(bw + 4) as i32) as usize;
            let mut by = rng.range(3, map_h.saturating_sub(bh + 4) as i32) as usize;
            for _ in 0..80 {
                let overlap = buildings.iter().any(|b| bx + bw + 3 > b.x && b.x + b.w + 3 > bx && by + bh + 2 > b.y && b.y + b.h + 2 > by);
                if !overlap { break; }
                bx = rng.range(4, map_w.saturating_sub(bw + 4) as i32) as usize;
                by = rng.range(3, map_h.saturating_sub(bh + 4) as i32) as usize;
            }
            if kind == BuildingKind::Spaceport {
                spawn_x = bx + bw / 2;
                spawn_y = (by + bh).min(map_h.saturating_sub(3));
            }
            buildings.push(CityBuilding { kind, x: bx, y: by, w: bw, h: bh });
        }

        let mut road_points = Vec::new();
        for b in &buildings {
            if b.kind == BuildingKind::Spaceport { continue; }
            let (mut cx, mut cy) = (spawn_x, spawn_y);
            let (tx, ty) = (b.x + b.w / 2, b.y + b.h);
            while cx != tx { road_points.push((cx, cy)); if cx < tx { cx += 1; } else { cx -= 1; } }
            while cy != ty { road_points.push((cx, cy)); if cy < ty { cy += 1; } else { cy -= 1; } }
        }

        let mut decors = Vec::new();
        let tree_target = 25 + extra_trees;
        for _ in 0..(tree_target * 8) {
            if decors.len() >= tree_target { break; }
            let dx = rng.range(2, map_w.saturating_sub(3) as i32) as usize;
            let dy = rng.range(2, map_h.saturating_sub(3) as i32) as usize;
            let on_road = road_points.iter().any(|&(rx, ry)| rx == dx && ry == dy);
            let in_b = buildings.iter().any(|b| dx + 1 >= b.x && dx <= b.x + b.w && dy + 1 >= b.y && dy <= b.y + b.h);
            let on_tree = decors.iter().any(|d: &CityDecor| d.x == dx && d.y == dy);
            if !on_road && !in_b && !on_tree { decors.push(CityDecor { x: dx, y: dy, kind: DecorKind::Tree }); }
        }
        CityPlan { buildings, road_points, decors, spawn_x, spawn_y }
    }

    /// Органичная генерация города по зерну планеты (без табличной сетки)
    pub fn generate_city_plan(&self, map_w: usize, map_h: usize) -> CityPlan {
        let mut rng = SeedRng::new(self.city_seed);
        let mut kinds = BuildingKind::all().to_vec();
        for i in (1..kinds.len()).rev() {
            let j = (rng.next_u64() as usize) % (i + 1);
            kinds.swap(i, j);
        }

        let mut buildings: Vec<CityBuilding> = Vec::with_capacity(12);
        let mut spawn_x = 10;
        let mut spawn_y = 6;

        for kind in kinds {
            let (short, _, _) = kind.label();
            let bw = (short.chars().count() + 2).max(8);
            let bh = if rng.chance(40) { 4 } else { 3 };

            let mut bx = rng.range(4, map_w.saturating_sub(bw + 4) as i32) as usize;
            let mut by = rng.range(3, map_h.saturating_sub(bh + 4) as i32) as usize;

            // Ищем свободное место с отступом минимум 3 клетки от других зданий
            for _ in 0..80 {
                let overlap = buildings.iter().any(|b| {
                    bx + bw + 3 > b.x && b.x + b.w + 3 > bx && by + bh + 2 > b.y && b.y + b.h + 2 > by
                });
                if !overlap {
                    break;
                }
                bx = rng.range(4, map_w.saturating_sub(bw + 4) as i32) as usize;
                by = rng.range(3, map_h.saturating_sub(bh + 4) as i32) as usize;
            }

            if kind == BuildingKind::Spaceport {
                spawn_x = bx + bw / 2;
                spawn_y = (by + bh).min(map_h.saturating_sub(3));
            }
            buildings.push(CityBuilding { kind, x: bx, y: by, w: bw, h: bh });
        }

        // Прокладываем дорожки от двери Космопорта к дверям остальных зданий
        let mut road_points = Vec::new();
        for b in &buildings {
            if b.kind == BuildingKind::Spaceport {
                continue;
            }
            let mut cx = spawn_x;
            let mut cy = spawn_y;
            let tx = b.x + b.w / 2;
            let ty = b.y + b.h;

            while cx != tx {
                road_points.push((cx, cy));
                if cx < tx { cx += 1; } else { cx -= 1; }
            }
            while cy != ty {
                road_points.push((cx, cy));
                if cy < ty { cy += 1; } else { cy -= 1; }
            }
        }

        // Природа и рельеф (рощи деревьев, водоемы, скалы)
        let mut decors = Vec::new();
        for _ in 0..65 {
            let dx = rng.range(2, map_w.saturating_sub(3) as i32) as usize;
            let dy = rng.range(2, map_h.saturating_sub(3) as i32) as usize;

            let on_road = road_points.iter().any(|&(rx, ry)| rx == dx && ry == dy);
            let in_building = buildings.iter().any(|b| {
                dx + 1 >= b.x && dx <= b.x + b.w && dy + 1 >= b.y && dy <= b.y + b.h
            });

            if !on_road && !in_building {
                let kind = if rng.chance(68) {
                    DecorKind::Tree
                } else if rng.chance(55) {
                    DecorKind::Water
                } else {
                    DecorKind::Rock
                };
                decors.push(CityDecor { x: dx, y: dy, kind });
            }
        }

        CityPlan { buildings, road_points, decors, spawn_x, spawn_y }
    }
}

pub struct StarSystem {
    pub id: usize,
    pub name: String,
    pub gx: i32,
    pub gy: i32,
    pub race: Race,
    pub star_color: Color,
    pub ai_threat_level: u8,
    pub is_citadel: bool,
    pub planets: Vec<Planet>,
}

pub struct Galaxy {
    pub seed: u64,
    pub name: String,
    pub systems: Vec<StarSystem>,
}

const STAR_NAMES_EN: [&str; 120] = [
    "Sol", "Sirius", "Vega", "Altair", "Rigel", "Betelgeuse", "Antares", "Aldebaran", "Spica", "Pollux",
    "Castor", "Deneb", "Regulus", "Procyon", "Capella", "Arcturus", "Canopus", "Achernar", "Hadar", "Acrux",
    "Mimosa", "Bellatrix", "Elnath", "Alnilam", "Alnitak", "Saiph", "Mintaka", "Mirfak", "Algol", "Almach",
    "Hamal", "Sheratan", "Mesarthim", "Menkar", "Mira", "Diphda", "Baten", "Acamar", "Zaurak", "Rana",
    "Cursa", "Arneb", "Nihal", "Phact", "Wazn", "Naos", "Suhail", "Avior", "Miaplacidus", "Aspidiske",
    "Regor", "Alsephina", "Tureis", "Asmidiske", "Markab", "Scheat", "Algenib", "Enif", "Homam", "Matar",
    "Biham", "Sadalmelik", "Sadalsuud", "Sadachbia", "Ancha", "Skat", "Fomalhaut", "Ankaa", "Alnair", "Peacock",
    "Atria", "Shaula", "Lesath", "Sargas", "Dschubba", "Acrab", "Sabik", "Rasalhague", "Cebalrai", "Yed",
    "Kornephoros", "Rasalgethi", "Sarin", "Maasym", "Unukalhai", "Alyah", "Alphecca", "Nusakan", "Gemma", "Izar",
    "Muphrid", "Seginus", "Nekkar", "Alkalurops", "Thuban", "Edasich", "Rastaban", "Eltanin", "Altais", "Aldhibah",
    "Kochab", "Pherkad", "Yildun", "Polaris", "Errai", "Alfirk", "Alderamin", "Kurhah", "Alwaid", "Kuma",
    "Gianfar", "Arrakis", "Grumium", "Tyl", "Nodus", "Athebyne", "Dziban", "Alruba", "Fafnir", "Cradle",
];

const STAR_NAMES: [&str; 120] = [
    "Альфа", "Вега", "Сириус", "Альтаир", "Ригель", "Бетельгейзе", "Арктур", "Капелла",
    "Процион", "Ахернар", "Хадар", "Акрукс", "Антарес", "Спика", "Поллукс", "Фомальгаут",
    "Денеб", "Мимоза", "Регул", "Адара", "Кастор", "Гакрукс", "Шаула", "Беллатрикс",
    "Эльнат", "Миаплацидус", "Альнилам", "Альнаир", "Алиот", "Мирфак", "Дубхе", "Везен",
    "Каус", "Авиор", "Алькаид", "Менкалинан", "Атрия", "Альхена", "Пикок", "Мирцам",
    "Альфард", "Хамаль", "Дифда", "Нунки", "Менкент", "Альферац", "Мирах", "Аламак",
    "Расальхаг", "Алголь", "Денебола", "Наос", "Аспидиске", "Суалоцин", "Ротанев", "Садр",
    "Этамин", "Растабан", "Кума", "Грумиум", "Альдамин", "Эрраи", "Альфирк", "Альдебаран",
    "Электра", "Майя", "Меропа", "Тайгета", "Плейона", "Атлас", "Целено", "Астеропа",
    "Зубен", "Унукальхай", "Корнефорос", "Саргас", "Акраб", "Джаббах", "Лезат", "Альназл",
    "Асцелла", "Теребеллум", "Альбали", "Садальмелик", "Садальсууд", "Скат", "Эниф", "Хомам",
    "Матар", "Шеат", "Маркаб", "Альгениб", "Кайтос", "Батен", "Менкар", "Заурак",
    "Курса", "Арнеб", "Нихал", "Факт", "Вазн", "Мулифен", "Фуруд", "Алудра",
    "Гомейса", "Тегмин", "Акубенс", "Альгенуби", "Зосма", "Хорт", "Альджеба", "Адхафера",
    "Расалас", "Субха", "Поррима", "Виндемиатрикс", "Завийява", "Заниах", "Хезе", "Сирма",
];

impl Galaxy {
    pub fn generate_full(seed: u64, is_horizon: bool, is_en: bool) -> Self {
        let mut rng = SeedRng::new(seed);
        let galaxy_names = if is_en {
            ["Eridanus Sector", "Perseus Arm", "Hydra Cluster", "Andromeda Rim", "Orion Nebula", "Centauri Sector"]
        } else {
            ["Сектор Эридана", "Рукав Персея", "Скопление Гидры", "Предел Андромеды", "Туманность Ориона", "Сектор Центавра"]
        };
        let g_name = galaxy_names[(rng.next_u64() as usize) % galaxy_names.len()].to_string();

        let mut names_pool = if is_en { STAR_NAMES_EN.to_vec() } else { STAR_NAMES.to_vec() };
        for i in (1..names_pool.len()).rev() {
            let j = (rng.next_u64() as usize) % (i + 1);
            names_pool.swap(i, j);
        }

        let main_races = [Race::Humans, Race::Cyborgs, Race::Reptilians, Race::Insectoids, Race::Psionics];
        let mut systems: Vec<StarSystem> = Vec::with_capacity(SYSTEM_COUNT);

        for i in 0..SYSTEM_COUNT {
            let mut sys_rng = SeedRng::from_parts(seed, i, 0);
            let mut gx = sys_rng.range(35, 965);
            let mut gy = sys_rng.range(45, 955);

            for _ in 0..60 {
                let too_close = systems.iter().any(|s| {
                    let dx = s.gx - gx;
                    let dy = s.gy - gy;
                    dx * dx + dy * dy < 42 * 42
                });
                if !too_close {
                    break;
                }
                gx = sys_rng.range(35, 965);
                gy = sys_rng.range(45, 955);
            }

            let is_citadel = i == SYSTEM_COUNT - 1;
            let name = if is_citadel { if is_horizon { if is_en { "Horizon-0".to_string() } else { "Горизонт-0".to_string() } } else if is_en { "Cradle".to_string() } else { "Колыбель".to_string() } } else { names_pool[i].to_string() };

            let (race, planet_count, inhabited_target, ai_threat) = if i == 0 {
                (Race::Humans, 2, 1, 1)
            } else if is_citadel {
                (Race::AncientAI, 1, 0, 3)
            } else {
                let r = if sys_rng.chance(12) {
                    Race::AncientAI
                } else {
                    main_races[(sys_rng.next_u64() as usize) % main_races.len()]
                };
                let p_count = sys_rng.range(1, 5) as usize;
                let inh = if r == Race::AncientAI { 0 } else if r == Race::Cyborgs { sys_rng.range(1, 2) as usize } else { sys_rng.range(0, 2) as usize };
                let threat = if r == Race::AncientAI { 3 } else { sys_rng.range(0, 2) as u8 };
                (r, p_count, inh, threat)
            };

            let star_colors = [Color::Yellow, Color::White, Color::Cyan, Color::Red, Color::DarkYellow];
            let star_color = star_colors[(rng.next_u64() as usize) % star_colors.len()];

            let mut planets = Vec::with_capacity(planet_count);
            let mut inhabited_created = 0;
            for p in 0..planet_count {
                let mut p_rng = SeedRng::from_parts(seed, i, p + 1);
                let inhabited = inhabited_created < inhabited_target;
                if inhabited {
                    inhabited_created += 1;
                }
                let p_color = if inhabited { Color::Green } else if p_rng.chance(50) { Color::DarkYellow } else { Color::Grey };
                planets.push(Planet {
                    id: p,
                    name: format!("{}-{}", name, p + 1),
                    inhabited,
                    orbit_radius: 10 + (p as i32) * 6,
                    angle_deg: p_rng.range(0, 359),
                    color: p_color,
                    fuel_richness: p_rng.range(1, 5),
                    city_seed: p_rng.next_u64(),
                });
            }

            systems.push(StarSystem { id: i, name, gx, gy, race, star_color, ai_threat_level: ai_threat, is_citadel, planets });
        }
        Self { seed, name: g_name, systems }
    }

    pub fn generate_with_scenario(seed: u64, is_horizon: bool) -> Self {
        Self::generate_full(seed, is_horizon, false)
    }

    pub fn generate(seed: u64) -> Self {
        Self::generate_full(seed, false, false)
    }
}
