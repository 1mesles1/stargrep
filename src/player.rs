use crate::contracts::Contract;
use crate::equipment::{HeroLoadout, RoverLoadout, ShipLoadout};
use crate::options::StoryScenario;
use crate::world::{Galaxy, Race};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RightTab {
    Main,
    MainQuest,
    Contracts,
    Notes,
    Factions,
}

impl RightTab {
    pub fn next(self) -> Self {
        match self {
            RightTab::Main => RightTab::MainQuest,
            RightTab::MainQuest => RightTab::Contracts,
            RightTab::Contracts => RightTab::Notes,
            RightTab::Notes => RightTab::Factions,
            RightTab::Factions => RightTab::Main,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AugMode {
    None,
    Implants,
    PsiCrystals,
}

pub struct HeroStats {
    pub health: i32,
    pub max_health: i32,
    pub strength: i32,
    pub endurance: i32,
    pub reaction: i32,
    pub psi: i32,
    pub aug_mode: AugMode,
    pub installed_augs: Vec<String>,
    pub level: u8,
    pub xp: u32,
    pub stat_points: u8,
    pub stim_uses: u8,
    pub max_level: u8,
}

pub struct ShipState {
    pub system_id: usize,
    pub x: i32,
    pub y: i32,
    pub hull: i32,
    pub max_hull: i32,
    pub fuel: i32,
    pub max_fuel: i32,
    pub cargo_max: i32, // старт 10 т, шаг +5 т, макс 50 т
    pub rover_charge: i32,
    pub rover_max_charge: i32,
    pub credits: i32,
    pub ore_tons: i32,
    pub scrap_tons: i32,
    pub bank_debt: i32,
}

pub struct MainQuestState {
    pub scenario: StoryScenario,
    pub stage: u8,
    pub ship_repaired: bool,
    pub brain_scanned: bool,
    pub target_systems: [usize; 5],
    pub keys_collected: [bool; 5],
    pub guardian_defeated: bool,
    pub ai_revealed: bool,
    pub completed: bool,
    pub ai_allied: bool,
}

impl MainQuestState {
    pub fn keys_count(&self) -> u8 {
        self.keys_collected.iter().filter(|&&k| k).count() as u8
    }

    pub fn title(&self) -> &'static str {
        match self.scenario {
            StoryScenario::EchoProtocol => {
                if self.completed { "ПРОТОКОЛ: ЭХО (ЗАВЕРШЕНО)" }
                else { match self.stage { 1 => "КТО Я? (Акт I)", 2 => "ОСКОЛКИ ПАМЯТИ (Акт II)", _ => "КОЛЫБЕЛЬ ТИШИНЫ (Акт III)" } }
            }
            StoryScenario::EventHorizon => {
                if self.completed { "ГОРИЗОНТ СОБЫТИЙ (ЗАВЕРШЕНО)" }
                else { match self.stage { 1 => "ПЕРВАЯ ВОЛНА (Акт I)", 2 => "ПАКТ ПЯТИ (Акт II)", _ => "ТОЧКА НЕВОЗВРАТА (Акт III)" } }
            }
        }
    }
}

pub struct RaceQuestsState {
    pub status: [u8; 5],        // 0: не взято, 1: активно, 2: выполнено
    pub target_sys: [usize; 5],   // целевая система для каждой расы
    pub target_planet: [usize; 5],// целевая планета (для Инсектоидов/Рептилоидов)
    pub progress: [u8; 5],      // прогресс (пираты 0..3, роботы 0..5)
    pub has_terraformer: bool,    // устройство терраформирования в наличии
    pub colony: Option<(usize, usize)>, // (system_id, planet_idx) своей планеты
    pub colony_trees: usize,      // высаженные рощи деревьев
    pub has_psi_beacon: bool,     // артефакт Псиоников (телепорт раз в 50 ходов)
    pub teleport_last_turn: u32,  // ход последнего телепорта
}

pub struct PlayerState {
    pub hero: HeroStats,
    pub ship: ShipState,
    pub hero_gear: HeroLoadout,
    pub rover_gear: RoverLoadout,
    pub ship_gear: ShipLoadout,
    pub active_tab: RightTab,
    pub main_quest: MainQuestState,
    pub contracts: Vec<Contract>, // максимум 4 активных контракта
    pub notes: Vec<String>,
    pub reputation: [i32; 5],
    pub race_quests: RaceQuestsState,
    pub sys_pirates: u8,
    pub sys_ai: u8,
}

impl PlayerState {
    pub fn add_xp(&mut self, amount: u32, max_level: u8, is_en: bool, log: &mut Vec<String>) {
        let cap = max_level.max(self.hero.max_level).clamp(10, 30);
        self.hero.max_level = cap;
        if self.hero.level >= cap {
            return;
        }
        self.hero.xp += amount;
        while self.hero.xp >= 300 && self.hero.level < cap {
            self.hero.xp -= 300;
            self.hero.level += 1;
            self.hero.stat_points += 1;
            self.hero.max_health += 10;
            self.hero.health = self.hero.max_health;
            let msg = if is_en {
                format!("LEVEL UP! Pilot reached level {}/{} (+10 max HP, +1 stat point! Press [U] to spend).", self.hero.level, cap)
            } else {
                format!("НОВЫЙ УРОВЕНЬ! Пилот достиг {}/{} ур. (+10 макс. HP, +1 очко статов! Нажмите [U]).", self.hero.level, cap)
            };
            log.push(msg);
        }
    }

    pub fn spend_stat_point(&mut self, stat_idx: u8) -> bool {
        if self.hero.stat_points == 0 {
            return false;
        }
        let target = match stat_idx {
            0 => &mut self.hero.strength,
            1 => &mut self.hero.endurance,
            2 => &mut self.hero.reaction,
            3 => &mut self.hero.psi,
            _ => return false,
        };
        if *target >= 15 {
            return false;
        }
        *target += 1;
        self.hero.stat_points -= 1;
        true
    }

    pub fn new_with_scenario(start_system: usize, galaxy: &Galaxy, scenario: StoryScenario) -> Self {
        Self::new_full(start_system, galaxy, scenario, false)
    }

    pub fn new(start_system: usize, galaxy: &Galaxy) -> Self {
        Self::new_full(start_system, galaxy, StoryScenario::EchoProtocol, false)
    }

    pub fn new_full(start_system: usize, galaxy: &Galaxy, scenario: StoryScenario, is_en: bool) -> Self {
        let find_sys = |race: Option<Race>, need_inhabited: bool, fallback: usize| -> usize {
            galaxy.systems.iter().skip(1).find(|s| {
                !s.is_citadel
                    && race.map_or(true, |r| s.race == r)
                    && if need_inhabited { s.planets.iter().any(|p| p.inhabited) } else { s.planets.iter().any(|p| !p.inhabited) }
            }).map(|s| s.id).unwrap_or(fallback)
        };

        let t0 = if scenario == StoryScenario::EventHorizon && galaxy.systems[start_system].planets.iter().any(|p| !p.inhabited) {
            start_system
        } else {
            find_sys(None, false, 1)
        };
        let t1 = find_sys(Some(Race::Cyborgs), true, 2);
        let t2 = find_sys(Some(Race::Reptilians), true, 3);
        let t3 = find_sys(Some(Race::Psionics), true, 4);
        let t4 = find_sys(Some(Race::Insectoids), false, 5);

        // Цели для 5 расовых заданий при 100% репутации
        let rq0 = find_sys(Some(Race::Humans), false, 1);
        let rq1 = find_sys(Some(Race::Cyborgs), false, 2);
        let rq2 = find_sys(Some(Race::Reptilians), true, 3);
        let rq2_p = galaxy.systems[rq2].planets.iter().position(|p| p.inhabited).unwrap_or(0);
        let rq3 = find_sys(None, false, 4);
        let rq3_p = galaxy.systems[rq3].planets.iter().position(|p| !p.inhabited).unwrap_or(0);
        let rq4 = find_sys(Some(Race::Psionics), false, 5);
        let mut init_rng = crate::world::SeedRng::new(galaxy.seed ^ 0x5511);
        let init_pirates = init_rng.range(5, 11) as u8;
        let init_ai = init_rng.range(5, 11) as u8;

        Self {
            hero: HeroStats {
                health: 65,
                max_health: 100,
                strength: 5,
                endurance: 6,
                reaction: 7,
                psi: 4,
                aug_mode: AugMode::None,
                installed_augs: Vec::new(),
                level: 1,
                xp: 0,
                stat_points: 0,
                stim_uses: 0,
                max_level: 10,
            },
            ship: ShipState {
                system_id: start_system,
                x: 24,
                y: 56,
                hull: if scenario == StoryScenario::EventHorizon { 75 } else { 32 },
                max_hull: 100,
                fuel: if scenario == StoryScenario::EventHorizon { 40 } else { 18 },
                max_fuel: 100,
                cargo_max: 10,
                rover_charge: 80,
                rover_max_charge: 100,
                credits: 150,
                ore_tons: 0,
                scrap_tons: 0,
                bank_debt: 0,
            },
            hero_gear: HeroLoadout::new(),
            rover_gear: RoverLoadout::new(),
            ship_gear: ShipLoadout::new(),
            active_tab: RightTab::Main,
            main_quest: MainQuestState {
                scenario,
                stage: 1,
                ship_repaired: scenario == StoryScenario::EventHorizon,
                brain_scanned: false,
                target_systems: [t0, t1, t2, t3, t4],
                keys_collected: [false; 5],
                guardian_defeated: false,
                ai_revealed: false,
                completed: false,
                ai_allied: false,
            },
            contracts: Vec::new(),
            notes: match (scenario, is_en) {
                (StoryScenario::EventHorizon, true) => vec![
                    "Detected abnormal expansion of an artificial black hole at the sector edge.".to_string(),
                    "Must scan the gravity rift on a barren planet and warn the Five Councils.".to_string(),
                ],
                (StoryScenario::EventHorizon, false) => vec![
                    "Зафиксирован аномальный рост черной дыры на окраине сектора.".to_string(),
                    "Нужно замерить грави-разлом на мертвой планете и предупредить Советы рас.".to_string(),
                ],
                (StoryScenario::EchoProtocol, true) => vec![
                    "Woke up in the pilot seat. Complete memory loss.".to_string(),
                    "Hull breached by an unknown weapon signature.".to_string(),
                ],
                (StoryScenario::EchoProtocol, false) => vec![
                    "Очнулся в кресле пилота. Полная потеря памяти.".to_string(),
                    "Обшивка пробита неизвестным типом оружия.".to_string(),
                ],
            },
            reputation: [10, 0, -10, 5, 0],
            sys_pirates: init_pirates,
            sys_ai: init_ai,
            race_quests: RaceQuestsState {
                status: [0; 5],
                target_sys: [rq0, rq1, rq2, rq3, rq4],
                target_planet: [0, 0, rq2_p, rq3_p, 0],
                progress: [0; 5],
                has_terraformer: false,
                colony: None,
                colony_trees: 0,
                has_psi_beacon: false,
                teleport_last_turn: 0,
            },
        }
    }

    /// Сколько тонн груза сейчас занято в трюме активными контрактами
pub fn cargo_used(&self) -> i32 {
    let contracts_tons: i32 = self.contracts.iter().map(|c| c.cargo_tons).sum();
    contracts_tons + self.ship.ore_tons + self.ship.scrap_tons
}

    pub fn cargo_free(&self) -> i32 {
        (self.ship.cargo_max - self.cargo_used()).max(0)
    }
}

