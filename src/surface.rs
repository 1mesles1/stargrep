use crossterm::event::KeyCode;
use crossterm::style::Color;
use crate::canvas::Canvas;
use crate::contracts::ContractKind;
use crate::options::StoryScenario;
use crate::player::PlayerState;
use crate::world::{Planet, SeedRng};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SurfaceObjectKind {
    FuelCrystal,   // Желтые кристаллы топлива
    RareOre,       // Голубая руда (кредиты)
    AncientRuin,   // Фиолетовые руины (фрагмент памяти)
    Rock,          // Непроходимая скала
    SurveyPoint,   // Точка георазведки (?) по контракту
    SalvageCrate,  // Контейнер с грузом (#) по контракту
    BrokenRobot,   // Сбойный робот (R), охраняющий груз
}

pub struct SurfaceObject {
    pub x: usize,
    pub y: usize,
    pub kind: SurfaceObjectKind,
    pub collected: bool,
}

pub enum SurfaceStepResult {
    Stay,
    LaunchToOrbit,
    StartRobotCombat,
    StartRaceRobotCombat,
    TerraformPlanet,
}

pub struct SurfacePlan {
    pub planet_idx: usize,
    pub planet_name: String,
    pub fuel_richness: i32,
    pub ship_x: usize,
    pub ship_y: usize,
    pub rx: usize,
    pub ry: usize,
    pub robots_left: u8,
    pub objects: Vec<SurfaceObject>,
}

impl SurfacePlan {
    pub fn generate(planet: &Planet, planet_idx: usize, map_w: usize, map_h: usize, player: &PlayerState) -> Self {
        let mut rng = SeedRng::new(planet.city_seed ^ 0x55AA_1199);
        let ship_x = map_w / 2;
        let ship_y = map_h / 2;

        let mut objects = Vec::new();
        let fuel_nodes = (planet.fuel_richness * 2 + 2) as usize;
        let ore_nodes = 4;
        let is_quest_ruin_sys = player.ship.system_id == player.main_quest.target_systems[0];
        let ruin_nodes = if is_quest_ruin_sys || rng.chance(65) { 1 } else { 0 };
        let rock_nodes = 26;

        let total = fuel_nodes + ore_nodes + ruin_nodes + rock_nodes;
        for i in 0..total {
            let kind = if i < fuel_nodes {
                SurfaceObjectKind::FuelCrystal
            } else if i < fuel_nodes + ore_nodes {
                SurfaceObjectKind::RareOre
            } else if i < fuel_nodes + ore_nodes + ruin_nodes {
                SurfaceObjectKind::AncientRuin
            } else {
                SurfaceObjectKind::Rock
            };

            let (ox, oy) = Self::find_free_spot(&mut rng, map_w, map_h, ship_x, ship_y, &objects);
            objects.push(SurfaceObject { x: ox, y: oy, kind, collected: false });
        }

        // Проверяем активные контракты для этой планеты
        for c in &player.contracts {
            if c.target_name == planet.name {
                if c.kind == ContractKind::Survey {
                    let (ox, oy) = Self::find_free_spot(&mut rng, map_w, map_h, ship_x, ship_y, &objects);
                    objects.push(SurfaceObject { x: ox, y: oy, kind: SurfaceObjectKind::SurveyPoint, collected: false });
                } else if c.kind == ContractKind::SalvageRobots {
                    let (cx, cy) = Self::find_free_spot(&mut rng, map_w, map_h, ship_x, ship_y, &objects);
                    objects.push(SurfaceObject { x: cx, y: cy, kind: SurfaceObjectKind::SalvageCrate, collected: false });
                    // Ставим 2 сбойных роботов рядом с контейнером
                    for (dx, dy) in [(-1isize, 0isize), (1, 0)] {
                        let rx = (cx as isize + dx).clamp(3, map_w as isize - 4) as usize;
                        let ry = (cy as isize + dy).clamp(3, map_h as isize - 4) as usize;
                        objects.push(SurfaceObject { x: rx, y: ry, kind: SurfaceObjectKind::BrokenRobot, collected: false });
                    }
                }
            }
        }

        // Если активно задание Инсектоидов на эту планету — спавним недостающих сбойных роботов (до 5)
        if player.race_quests.status[3] == 1
            && player.ship.system_id == player.race_quests.target_sys[3]
            && planet_idx == player.race_quests.target_planet[3]
        {
            let need = 5usize.saturating_sub(player.race_quests.progress[3] as usize);
            for _ in 0..need {
                let (rx, ry) = Self::find_free_spot(&mut rng, map_w, map_h, ship_x, ship_y, &objects);
                objects.push(SurfaceObject { x: rx, y: ry, kind: SurfaceObjectKind::BrokenRobot, collected: false });
            }
        }

        let robots_left = rng.range(5, 11) as u8;
        Self {
            planet_idx,
            planet_name: planet.name.clone(),
            fuel_richness: planet.fuel_richness,
            ship_x,
            ship_y,
            rx: ship_x + 3,
            ry: ship_y,
            robots_left,
            objects,
        }
    }

    fn find_free_spot(rng: &mut SeedRng, map_w: usize, map_h: usize, ship_x: usize, ship_y: usize, existing: &[SurfaceObject]) -> (usize, usize) {
        let mut ox = rng.range(3, map_w.saturating_sub(4) as i32) as usize;
        let mut oy = rng.range(3, map_h.saturating_sub(4) as i32) as usize;
        for _ in 0..40 {
            let near_ship = ox.abs_diff(ship_x) <= 3 && oy.abs_diff(ship_y) <= 2;
            let busy = existing.iter().any(|o| o.x.abs_diff(ox) <= 1 && o.y.abs_diff(oy) <= 1);
            if !near_ship && !busy {
                break;
            }
            ox = rng.range(3, map_w.saturating_sub(4) as i32) as usize;
            oy = rng.range(3, map_h.saturating_sub(4) as i32) as usize;
        }
        (ox, oy)
    }

    pub fn draw(&self, canvas: &mut Canvas, map_w: usize, map_h: usize) {
        // 1. Лёгкая текстура грунта (еле заметные точки рельефа, не мешающие объектам)
        let mut ground_rng = SeedRng::new(self.planet_idx as u64 ^ 0x9E37_79B9);
        for _ in 0..45 {
            let gx = ground_rng.range(2, map_w.saturating_sub(3) as i32) as usize;
            let gy = ground_rng.range(2, map_h.saturating_sub(3) as i32) as usize;
            canvas.draw_text(gx, gy, "·", Color::DarkGrey);
        }

        // 2. Корабль
        let ship_sprite = [".W.", "CWC", "R.R"];
        let ship_palette = [('W', Color::Grey), ('C', Color::DarkCyan), ('R', Color::DarkRed)];
        canvas.draw_sprite(self.ship_x as i32 - 1, (self.ship_y * 2) as i32 - 1, &ship_sprite, &ship_palette);

        // 3. Объекты на поверхности + мягкий маячок только у руин и целей контрактов
        for obj in &self.objects {
            if obj.collected {
                continue;
            }
            if matches!(
                obj.kind,
                SurfaceObjectKind::AncientRuin
                    | SurfaceObjectKind::SurveyPoint
                    | SurfaceObjectKind::SalvageCrate
            ) {
                canvas.draw_glow(obj.x as i32, (obj.y * 2) as i32, 2, 0.55, 1.5);
            }

            let (ch, col) = match obj.kind {
                SurfaceObjectKind::FuelCrystal => ("♦", Color::Yellow),
                SurfaceObjectKind::RareOre => ("*", Color::Cyan),
                SurfaceObjectKind::AncientRuin => ("Ω", Color::Magenta),
                SurfaceObjectKind::Rock => ("▲", Color::DarkGrey),
                SurfaceObjectKind::SurveyPoint => ("?", Color::Green),
                SurfaceObjectKind::SalvageCrate => ("#", Color::Yellow),
                SurfaceObjectKind::BrokenRobot => ("R", Color::Red),
            };
            canvas.draw_text(obj.x, obj.y, ch, col);
        }

        // 4. Вездеход
        let rover_sprite = ["CY", "GG"];
        let rover_palette = [('C', Color::DarkCyan), ('Y', Color::DarkYellow), ('G', Color::DarkGrey)];
        canvas.draw_sprite(self.rx as i32, (self.ry * 2) as i32, &rover_sprite, &rover_palette);

        let title = if self.planet_name.is_ascii() {
            format!("SURFACE: {} | Richness: {}/5", self.planet_name, self.fuel_richness)
        } else {
            format!("ПОВЕРХНОСТЬ: {} | Залежи: {}/5", self.planet_name, self.fuel_richness)
        };
        canvas.draw_box(0, 0, map_w, map_h, &title, Color::DarkYellow);
    }

    pub fn handle_key(
        &mut self,
        code: KeyCode,
        map_w: usize,
        map_h: usize,
        player: &mut PlayerState,
        turn: &mut u32,
        log: &mut Vec<String>,
    ) -> SurfaceStepResult {
        let mut nx = self.rx;
        let mut ny = self.ry;
        let mut moved = false;

        match code {
            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('ц') => if ny > 2 { ny -= 1; moved = true; },
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('ы') => if ny + 2 < map_h { ny += 1; moved = true; },
            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('ф') => if nx > 3 { nx -= 1; moved = true; },
            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('в') => if nx + 3 < map_w { nx += 1; moved = true; },
            KeyCode::Char('t') | KeyCode::Char('T') | KeyCode::Char('е') | KeyCode::Char('Е') => {
                if player.race_quests.has_terraformer && player.race_quests.colony.is_none() {
                    return SurfaceStepResult::TerraformPlanet;
                } else if player.race_quests.colony.is_some() {
                    log.push("У вас уже есть терраформированная планета-колония!".to_string());
                } else {
                    log.push("Нет устройства терраформирования (награда Инсектоидов при 100 реп.).".to_string());
                }
            }
            KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Char('й') | KeyCode::Char('Й') => {
                if self.rx.abs_diff(self.ship_x) <= 2 && self.ry.abs_diff(self.ship_y) <= 2 {
                    player.ship.rover_charge = player.ship.rover_max_charge;
                    log.push("Вездеход на борту (заряд 100%). Взлет на орбиту.".to_string());
                    return SurfaceStepResult::LaunchToOrbit;
                } else {
                    log.push("Вернитесь к кораблю для взлета!".to_string());
                }
            }
            KeyCode::Char('e') | KeyCode::Char('у') => {
                let robots_alive = self.objects.iter().any(|o| !o.collected && o.kind == SurfaceObjectKind::BrokenRobot);
                if let Some(obj) = self.objects.iter_mut().find(|o| {
                    !o.collected
                        && !matches!(o.kind, SurfaceObjectKind::Rock | SurfaceObjectKind::BrokenRobot)
                        && o.x.abs_diff(self.rx) <= 1
                        && o.y.abs_diff(self.ry) <= 1
                }) {
                    if obj.kind == SurfaceObjectKind::SalvageCrate && robots_alive {
                        log.push("Сначала уничтожьте охранных роботов [R] вокруг контейнера!".to_string());
                        return SurfaceStepResult::Stay;
                    }
                    if player.ship.rover_charge < 5 {
                        log.push("Недостаточно заряда вездехода (нужно 5%)!".to_string());
                        return SurfaceStepResult::Stay;
                    }
                    player.ship.rover_charge -= 5;
                    obj.collected = true;
                    *turn += 2;

                    match obj.kind {
                        SurfaceObjectKind::FuelCrystal => {
                            let gained = 10 + self.fuel_richness * 2;
                            player.ship.fuel = (player.ship.fuel + gained).min(player.ship.max_fuel);
                            log.push(format!("Добыты кристаллы (+{} топлива).", gained));
                        }
SurfaceObjectKind::RareOre => {
    let tons = 2.min(player.cargo_free());
    if tons > 0 {
        player.ship.ore_tons += tons;
        log.push(format!("Добыта редкая руда (+{} т в трюм). Продайте на Бирже!", tons));
    } else {
        log.push("Трюм полон! Освободите место, чтобы забрать руду.".to_string());
    }
}
                        SurfaceObjectKind::AncientRuin => {
                            if player.main_quest.scenario == StoryScenario::EventHorizon
                                && player.main_quest.stage == 1
                                && !player.main_quest.brain_scanned
                                && player.ship.system_id == player.main_quest.target_systems[0]
                            {
                                player.main_quest.brain_scanned = true;
                                player.notes.push(format!("{}: установлен грави-зонд, получены замеры черной дыры!", self.planet_name));
                                log.push("СЮЖЕТ: Грави-зонд установлен! Отвезите замеры в Научный центр!".to_string());
                            } else if player.main_quest.stage >= 2 && !player.main_quest.keys_collected[0] {
                                player.main_quest.keys_collected[0] = true;
                                player.notes.push(format!("{}: в древних руинах найден 1-й фрагмент памяти!", self.planet_name));
                                log.push(format!("РУИНЫ: Найден 1-й фрагмент памяти! ({}/5)", player.main_quest.keys_count()));
                                if player.main_quest.keys_count() == 5 {
                                    player.main_quest.stage = 3;
                                    log.push("АКТ III: Все 5 фрагментов собраны! Открыта система 'Колыбель'!".to_string());
                                }
                            } else {
                                player.ship.credits += 150;
                                log.push("РУИНЫ: Найдены древние артефакты (+150 кр.).".to_string());
                        player.add_xp(45, player.hero.max_level, self.planet_name.is_ascii(), log);
                            }
                        }
                        SurfaceObjectKind::SurveyPoint => {
                            if let Some(pos) = player.contracts.iter().position(|c| c.kind == ContractKind::Survey && c.target_name == self.planet_name) {
                                let c = player.contracts.remove(pos);
                                player.ship.credits += c.reward;
                                log.push(format!("КОНТРАКТ ВЫПОЛНЕН: {} (+{} кр.)!", c.title, c.reward));
                            }
                        }
                        SurfaceObjectKind::SalvageCrate => {
                            if let Some(pos) = player.contracts.iter().position(|c| c.kind == ContractKind::SalvageRobots && c.target_name == self.planet_name) {
                                let c = player.contracts.remove(pos);
                                player.ship.credits += c.reward;
                                log.push(format!("КОНТРАКТ ВЫПОЛНЕН: {} (+{} кр.)!", c.title, c.reward));
                            }
                        }
                        _ => {}
                    }
                } else {
                    log.push("Рядом нет ресурсов или целей контракта.".to_string());
                }
            }
            _ => {}
        }

        if moved {
            if let Some(bot) = self.objects.iter_mut().find(|o| !o.collected && o.kind == SurfaceObjectKind::BrokenRobot && o.x == nx && o.y == ny) {
                bot.collected = true;
                let is_race_q = player.race_quests.status[3] == 1
                    && player.ship.system_id == player.race_quests.target_sys[3]
                    && self.planet_idx == player.race_quests.target_planet[3];
                if is_race_q {
                    log.push("РОБОТ-ТЕРРАФОРМЕР (Задание Инсектоидов) атакует!".to_string());
                    return SurfaceStepResult::StartRaceRobotCombat;
                }
                log.push("СБОЙНЫЙ РОБОТ атакует вездеход!".to_string());
                return SurfaceStepResult::StartRobotCombat;
            }

            let hit_rock = self.objects.iter().any(|o| !o.collected && o.kind == SurfaceObjectKind::Rock && o.x == nx && o.y == ny);
            let hit_ship = nx.abs_diff(self.ship_x) <= 1 && ny == self.ship_y;
            if !hit_rock && !hit_ship {
                self.rx = nx;
                self.ry = ny;
                *turn += 1;
                player.ship.rover_charge = (player.ship.rover_charge - 1).max(0);

                if self.rx.abs_diff(self.ship_x) <= 2 && self.ry.abs_diff(self.ship_y) <= 2 {
                    if player.ship.rover_charge < player.ship.rover_max_charge {
                        player.ship.rover_charge = player.ship.rover_max_charge;
                        log.push(if self.planet_name.is_ascii() { format!("Ship power bus: rover charged to {}%.", player.ship.rover_max_charge) } else { format!("Энергошина корабля: заряд вездехода {}%.", player.ship.rover_max_charge) });
                    }
                } else if player.ship.rover_charge == 0 {
                    player.ship.rover_charge = player.ship.rover_max_charge;
                    log.push("АВАРИЯ: Батарея разряжена! Эвакуация на корабль (-15 HP).".to_string());
                    player.hero.health = (player.hero.health - 15).max(1);
                    return SurfaceStepResult::LaunchToOrbit;
                }
            }
        }

        SurfaceStepResult::Stay
    }
}

