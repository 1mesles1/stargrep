use crate::options::Lang;
use crate::world::{Galaxy, Race, SeedRng};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContractKind {
    Freight,       // 1. Обычная доставка груза (5..35 т, всегда есть в Баре)
    Courier,       // 2. Курьерская доставка (ровно 1 т, ценный пакет)
    Survey,        // 3. Георазведка точки (?) на безжизненной планете (0 т)
    SalvageRobots, // 4. Отбить груз (#) у сломанных роботов на безжизненной планете (3 т)
    OrbitBounty,   // 5. Зачистка орбиты в указанной системе (0 т)
    LostBeacon,    // 6. Поиск пропавшего маяка (SOS) в космосе системы (1 т)
}

#[derive(Clone)]
pub struct Contract {
    pub kind: ContractKind,
    pub title: String,
    pub system_id: usize,
    pub planet_idx: Option<usize>,
    pub target_name: String,
    pub origin_planet: String,
    pub issuer_race: Race,
    pub cargo_tons: i32,
    pub reward: i32,
}

impl Contract {
    pub fn penalty(&self) -> i32 {
        ((self.reward * 30) / 100).max(40)
    }

    pub fn kind_tag_lang(&self, lang: Lang) -> &'static str {
        if lang == Lang::Ru { return self.kind_tag(); }
        match self.kind {
            ContractKind::Freight => "Freight",
            ContractKind::Courier => "Courier",
            ContractKind::Survey => "Survey",
            ContractKind::SalvageRobots => "Salvage",
            ContractKind::OrbitBounty => "Bounty",
            ContractKind::LostBeacon => "Beacon",
        }
    }

    pub fn kind_tag(&self) -> &'static str {
        match self.kind {
            ContractKind::Freight => "Фрахт",
            ContractKind::Courier => "Курьер",
            ContractKind::Survey => "Георазведка",
            ContractKind::SalvageRobots => "Груз/Роботы",
            ContractKind::OrbitBounty => "Охота",
            ContractKind::LostBeacon => "Маяк SOS",
        }
    }
}

/// Генерация 3 контрактов в Баре: 1-й всегда обычный фрахт (разный тоннаж), 2-й и 3-й — спецконтракты
pub fn generate_bar_contracts(
    galaxy: &Galaxy,
    current_sys_id: usize,
    origin_planet: &str,
    issuer_race: Race,
    seed: u64,
    lang: Lang,
) -> Vec<Contract> {
    let mut rng = SeedRng::new(seed);
    let mut list = Vec::with_capacity(3);

    let is_en = lang == Lang::En;
    let freight_goods = if is_en { ["titanium ore", "industrial polymers", "agro-machinery", "habitat modules", "fuel cells"] } else { ["руду титана", "промышленные полимеры", "сельхоз-оборудование", "строительные модули", "топливные ячейки"] };
    let courier_goods = if is_en { ["diplomatic pouch", "cryo-vaccine", "cipher module", "classified archives"] } else { ["дипломатический пакет", "крио-вакцину", "шифровальный модуль", "секретные архивы"] };
    let special_kinds = [
        ContractKind::Courier,
        ContractKind::Survey,
        ContractKind::SalvageRobots,
        ContractKind::OrbitBounty,
        ContractKind::LostBeacon,
    ];

    for slot in 0..3 {
        let kind = if slot == 0 {
            ContractKind::Freight
        } else {
            special_kinds[(rng.next_u64() as usize) % special_kinds.len()]
        };

        let need_inhabited = matches!(kind, ContractKind::Freight | ContractKind::Courier);
        let need_dead = matches!(kind, ContractKind::Survey | ContractKind::SalvageRobots);

        let cur = &galaxy.systems[current_sys_id];
        let mut candidates: Vec<(usize, Option<usize>, i32)> = Vec::new();

        for s in &galaxy.systems {
            if s.is_citadel || s.id == current_sys_id {
                continue;
            }
            let dist = (((s.gx - cur.gx).pow(2) + (s.gy - cur.gy).pow(2)) as f32).sqrt() as i32;
            if dist > 480 {
                continue;
            }
            if need_inhabited {
                if let Some((p_idx, _)) = s.planets.iter().enumerate().find(|(_, p)| p.inhabited) {
                    candidates.push((s.id, Some(p_idx), dist));
                }
            } else if need_dead {
                if let Some((p_idx, _)) = s.planets.iter().enumerate().find(|(_, p)| !p.inhabited) {
                    candidates.push((s.id, Some(p_idx), dist));
                }
            } else {
                candidates.push((s.id, None, dist));
            }
        }

        if candidates.is_empty() {
            continue;
        }

        let (sys_id, p_idx, dist) = candidates[(rng.next_u64() as usize) % candidates.len()];
        let target_sys = &galaxy.systems[sys_id];
        let target_name = if let Some(pi) = p_idx {
            target_sys.planets[pi].name.clone()
        } else {
            target_sys.name.clone()
        };

        let (cargo_tons, reward, title) = match kind {
            ContractKind::Freight => {
                let tons = rng.range(5, 45);
                let good = freight_goods[(rng.next_u64() as usize) % freight_goods.len()];
                let rew = 80 + (dist / 2) + tons * 7;
                (tons, rew, if is_en { format!("Haul {} ({}t) to {}", good, tons, target_name) } else { format!("Перевезти {} ({} т) на {}", good, tons, target_name) })
            }
            ContractKind::Courier => {
                let good = courier_goods[(rng.next_u64() as usize) % courier_goods.len()];
                let rew = 120 + (dist / 2) + rng.range(15, 45);
                (1, rew, if is_en { format!("Courier: deliver {} (1t) to {}", good, target_name) } else { format!("Курьер: доставить {} (1 т) на {}", good, target_name) })
            }
            ContractKind::Survey => {
                let rew = 130 + (dist / 2) + rng.range(20, 50);
                (0, rew, if is_en { format!("Survey anomaly on {}", target_name) } else { format!("Георазведка аномалии на {}", target_name) })
            }
            ContractKind::SalvageRobots => {
                let rew = 160 + (dist / 2) + rng.range(30, 60);
                (3, rew, if is_en { format!("Recover cargo from bots on {} (3t)", target_name) } else { format!("Отбить груз у роботов на {} (3 т)", target_name) })
            }
            ContractKind::OrbitBounty => {
                let rew = 150 + (dist / 2) + rng.range(25, 55);
                (0, rew, if is_en { format!("Clear pirates in {} orbit", target_name) } else { format!("Зачистка орбиты в системе {}", target_name) })
            }
            ContractKind::LostBeacon => {
                let rew = 135 + (dist / 2) + rng.range(20, 50);
                (1, rew, if is_en { format!("Locate lost beacon in {} (1t)", target_name) } else { format!("Найти пропавший маяк в системе {} (1 т)", target_name) })
            }
        };

        list.push(Contract {
            kind,
            title,
            system_id: sys_id,
            planet_idx: p_idx,
            target_name,
            origin_planet: origin_planet.to_string(),
            issuer_race,
            cargo_tons,
            reward,
        });
    }

    list
}

