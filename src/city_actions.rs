use crossterm::event::KeyCode;
use crossterm::style::Color;
use crate::canvas::Canvas;
use crate::contracts::{generate_bar_contracts, Contract};
use crate::equipment::{
    HeroWeaponKind, HandShieldKind, MissileKind, RoverShieldKind, RoverWeaponKind,
    ShipShieldKind, ShipWeaponKind, SuitKind,
};
use crate::options::StoryScenario;
use crate::player::{AugMode, PlayerState};
use crate::world::{BuildingKind, Galaxy, Race, SeedRng};

pub enum BuildingActionResult {
    Stay,
    CloseBuilding,
    LaunchToOrbit,
    TriggerAmbush,
}

#[derive(Clone)]
pub enum ShopAction {
    RepairShip,
    RefuelShip,
    ChargeRover,
    Launch,
    UpgradeHull,
    UpgradeFuelTank,
    UpgradeCargo,
    BuyShipWeapon(ShipWeaponKind),
    BuyShipShield(ShipShieldKind),
    BuyMissile(MissileKind),
    BuyHeroWeapon(HeroWeaponKind),
    BuySuit(SuitKind),
    BuyHandShield(HandShieldKind),
    BuyRoverWeapon(RoverWeaponKind),
    BuyRoverShield(RoverShieldKind),
    TakeContract(Contract),
    BarRumors,
    ExchangeRepairKit,
    ScanMemory,
    MedImplantReact,
    MedImplantStr,
    MedRemove,
    PsiVoid,
    PsiFlow,
    PsiRemove,
    HotelRest,
    AdminRep,
    CancelContract(usize),
    QuestSciAction,
    BlackMarketStim,
    BlackMarketQuestKey,
    ExchangeSellOre(i32),   // цена за 1 т руды
    ExchangeSellScrap(i32), // цена за 1 т лома
    BankTakeLoan,           // взять кредит 300 кр. (долг 375 кр.)
    BankPayDebt(i32),
    PalaceHeal,
    ColonyFreeService,
    PlantTrees,
    AcceptRaceQuest(usize),
    ClaimRaceReward(usize),
}

pub struct BuildingMenu {
    pub kind: BuildingKind,
    pub planet_name: String,
    pub race: Race,
    pub is_own_colony: bool,
    pub catalog_page: u64,
}

impl BuildingMenu {
    pub fn new(kind: BuildingKind, planet_name: String, race: Race, is_own_colony: bool) -> Self {
        Self { kind, planet_name, race, is_own_colony, catalog_page: 0 }
    }

    pub fn items(&self, player: &PlayerState, galaxy: &Galaxy) -> Vec<(String, i32, ShopAction)> {
        let mut rng = SeedRng::new(self.catalog_page.wrapping_mul(9973) ^ (self.planet_name.len() as u64));
        let sys_id = player.ship.system_id;
        let t = player.main_quest.target_systems;

        match self.kind {
            BuildingKind::Spaceport => if self.is_own_colony {
                vec![
                    ("Полное обслуживание корабля и вездехода (БЕСПЛАТНО)".to_string(), 0, ShopAction::ColonyFreeService),
                    ("Взлететь на орбиту своей планеты".to_string(), 0, ShopAction::Launch),
                ]
            } else {
                vec![
                    ("Починить корпус корабля (+35 HP)".to_string(), 60, ShopAction::RepairShip),
                    ("Заправить топливный бак (+50 ед.)".to_string(), 40, ShopAction::RefuelShip),
                    ("Зарядить аккумулятор вездехода до 100%".to_string(), 25, ShopAction::ChargeRover),
                    ("Взлететь на орбиту планеты".to_string(), 0, ShopAction::Launch),
                ]
            },
            BuildingKind::Shipyard => {
                let sw = ShipWeaponKind::all()[(rng.next_u64() as usize) % 5];
                let ss = ShipShieldKind::all()[(rng.next_u64() as usize) % 3];
                let ms = MissileKind::all()[(rng.next_u64() as usize) % 5];
                vec![
                    ("Усилить обшивку (+20 макс. HP)".to_string(), 140, ShopAction::UpgradeHull),
                    ("Расширить бак (+25 макс. топлива)".to_string(), 120, ShopAction::UpgradeFuelTank),
                    (format!("Расширить трюм (+5 т, сейчас {}/50 т)", player.ship.cargo_max), 110, ShopAction::UpgradeCargo),
                    (format!("Орудие: {} (урон {})", sw.stats().0, sw.stats().1), sw.stats().2, ShopAction::BuyShipWeapon(sw)),
                    (format!("Щит: {} (защ. {})", ss.stats().0, ss.stats().1), ss.stats().2, ShopAction::BuyShipShield(ss)),
                    (format!("Зарядить {} (урон {}, макс 3)", ms.stats().0, ms.stats().1), ms.stats().2, ShopAction::BuyMissile(ms)),
                ]
            }
            BuildingKind::Armory => {
                let w1 = HeroWeaponKind::all()[(rng.next_u64() as usize) % 11];
                let w2 = HeroWeaponKind::all()[(rng.next_u64() as usize) % 11];
                let suit = SuitKind::all()[(rng.next_u64() as usize) % 3];
                let shd = HandShieldKind::all()[(rng.next_u64() as usize) % 3];
                vec![
                    (format!("Оружие: {} ({}р, урон {})", w1.stats().0, w1.stats().1, w1.stats().2), w1.stats().3, ShopAction::BuyHeroWeapon(w1)),
                    (format!("Оружие: {} ({}р, урон {})", w2.stats().0, w2.stats().1, w2.stats().2), w2.stats().3, ShopAction::BuyHeroWeapon(w2)),
                    (format!("Броня: {} (защ. {})", suit.stats().0, suit.stats().1), suit.stats().2, ShopAction::BuySuit(suit)),
                    (format!("Щит (1р): {} (защ. {})", shd.stats().0, shd.stats().1), shd.stats().2, ShopAction::BuyHandShield(shd)),
                ]
            }
            BuildingKind::SciCenter => {
                let rw = RoverWeaponKind::all()[(rng.next_u64() as usize) % 5];
                let rs = RoverShieldKind::all()[(rng.next_u64() as usize) % 3];
                let is_hz = player.main_quest.scenario == StoryScenario::EventHorizon;
                let quest_label = if player.main_quest.stage == 1 {
                    if is_hz {
                        ("Передать замеры грави-зонда ученым (Сюжет)".to_string(), 40)
                    } else {
                        ("Расшифровать черный ящик корабля (Сюжет)".to_string(), 40)
                    }
                } else if player.main_quest.stage == 2 && sys_id == t[1] && !player.main_quest.keys_collected[1] {
                    let cost = if player.reputation[1] >= 20 { 0 } else { 250 };
                    ("Забрать 2-й фрагмент памяти у Киборгов (Сюжет)".to_string(), cost)
                } else if player.main_quest.stage == 2 && sys_id == t[3] && !player.main_quest.keys_collected[3] {
                    ("Вскрыть резонансную капсулу: 4-й фрагмент (Сюжет)".to_string(), 60)
                } else {
                    ("Диагностика систем (фрагментов здесь нет)".to_string(), 10)
                };
                let mut res = vec![
                    (quest_label.0, quest_label.1, ShopAction::QuestSciAction),
                    (format!("Вездеход: {} (урон {})", rw.stats().0, rw.stats().1), rw.stats().2, ShopAction::BuyRoverWeapon(rw)),
                    (format!("Вездеход: {} (защ. {})", rs.stats().0, rs.stats().1), rs.stats().2, ShopAction::BuyRoverShield(rs)),
                ];
                if self.is_own_colony {
                    res.push(("Озеленение: высадить рощу деревьев (+15 ♣)".to_string(), 80, ShopAction::PlantTrees));
                }
                res
            }
            BuildingKind::Bar => {
                let bar_seed = galaxy.seed ^ (sys_id as u64).wrapping_mul(4099) ^ self.catalog_page.wrapping_mul(7919);
                let offers = generate_bar_contracts(galaxy, sys_id, &self.planet_name, self.race, bar_seed);
                let mut list: Vec<(String, i32, ShopAction)> = offers
                    .into_iter()
                    .map(|c| {
                        let lbl = format!("[{}] {} (+{} кр.)", c.kind_tag(), c.title, c.reward);
                        (lbl, 0, ShopAction::TakeContract(c))
                    })
                    .collect();
                list.push(("Купить слухи у контрабандистов".to_string(), 30, ShopAction::BarRumors));
                list
            }
BuildingKind::Exchange => {
    let ore_price = 45 + ((self.planet_name.len() as i32 * 7) % 30);   // 45..74 кр./т
    let scrap_price = 30 + ((self.planet_name.len() as i32 * 5) % 25); // 30..54 кр./т
    vec![
        (format!("Продать руду ({} кр./т, в трюме: {} т)", ore_price, player.ship.ore_tons), 0, ShopAction::ExchangeSellOre(ore_price)),
        (format!("Продать лом ({} кр./т, в трюме: {} т)", scrap_price, player.ship.scrap_tons), 0, ShopAction::ExchangeSellScrap(scrap_price)),
        ("Купить ремкомплект корпуса (+20 HP)".to_string(), 45, ShopAction::ExchangeRepairKit),
    ]
}
BuildingKind::Bank => {
    if player.ship.bank_debt == 0 {
        vec![
            ("Оформить кредит: +300 кр. (к возврату: 375 кр., +25%)".to_string(), 0, ShopAction::BankTakeLoan),
        ]
    } else {
        let part = player.ship.bank_debt.min(100);
        vec![
            (format!("Погасить долг полностью ({} кр.)", player.ship.bank_debt), player.ship.bank_debt, ShopAction::BankPayDebt(player.ship.bank_debt)),
            (format!("Внести частичный платеж ({} кр.)", part), part, ShopAction::BankPayDebt(part)),
        ]
    }
}
            BuildingKind::Medbay => if self.is_own_colony {
                vec![("Извлечь импланты и пси-кристаллы (БЕСПЛАТНО)".to_string(), 0, ShopAction::MedRemove)]
            } else {
                let mut list = vec![("Нейросканирование памяти (Сюжет)".to_string(), 20, ShopAction::ScanMemory)];
                if player.hero.aug_mode == AugMode::PsiCrystals {
                    list.push(("ОТКАЗ: В организме обнаружены пси-кристаллы!".to_string(), 0, ShopAction::MedRemove));
                } else {
                    list.push(("Вживить нейро-ускоритель (+2 Реакция) [Имплант]".to_string(), 120, ShopAction::MedImplantReact));
                    list.push(("Вживить титановый каркас (+2 Сила) [Имплант]".to_string(), 120, ShopAction::MedImplantStr));
                    list.push(("Извлечь все импланты (очистить слоты)".to_string(), 50, ShopAction::MedRemove));
                }
                list
            }
            BuildingKind::PsiSanctum => {
                let mut list = vec![("Ментальное сканирование памяти (Сюжет)".to_string(), 20, ShopAction::ScanMemory)];
                if player.hero.aug_mode == AugMode::Implants {
                    list.push(("ОТКАЗ: Кибер-импланты блокируют пси-резонанс!".to_string(), 0, ShopAction::PsiRemove));
                } else {
                    list.push(("Резонанс Кристалла Пустоты (+2 Пси) [Кристалл]".to_string(), 120, ShopAction::PsiVoid));
                    list.push(("Резонанс Кристалла Потока (+2 Выносл.) [Кристалл]".to_string(), 120, ShopAction::PsiFlow));
                    list.push(("Извлечь пси-кристаллы (очистить слоты)".to_string(), 50, ShopAction::PsiRemove));
                }
                list
            }
            BuildingKind::Hotel => vec![("Снять номер и восстановиться (HP 100%)".to_string(), 20, ShopAction::HotelRest)],
            BuildingKind::Palace => vec![
                ("Отдохнуть в личных покоях (Здоровье 100%, БЕСПЛАТНО)".to_string(), 0, ShopAction::PalaceHeal),
            ],
            BuildingKind::Admin => {
                let r_idx = match self.race { Race::Humans => 0, Race::Cyborgs => 1, Race::Reptilians => 2, Race::Insectoids => 3, Race::Psionics => 4, Race::AncientAI => 0 };
                let mut list = vec![("Оплатить пошлину и улучшить репутацию (+10)".to_string(), 100, ShopAction::AdminRep)];
                if player.reputation[r_idx] >= 100 {
                    let st = player.race_quests.status[r_idx];
                    if st == 0 {
                        list.push((format!("СПЕЦЗАДАНИЕ РАСЫ [{}]: Поручение Совета (100 реп.)", self.race.name()), 0, ShopAction::AcceptRaceQuest(r_idx)));
                    } else if st == 1 {
                        let t_sys = &galaxy.systems[player.race_quests.target_sys[r_idx]].name;
                        let done = match r_idx { 0 => player.race_quests.progress[0] >= 3, 3 => player.race_quests.progress[3] >= 5, _ => player.race_quests.progress[r_idx] >= 1 };
                        if done {
                            list.push((format!("ПОЛУЧИТЬ СУПЕР-ПРИЗ РАСЫ [{}]!", self.race.name()), 0, ShopAction::ClaimRaceReward(r_idx)));
                        } else {
                            list.push((format!("Задание активно -> система {} ({})", t_sys, player.race_quests.progress[r_idx]), 0, ShopAction::AcceptRaceQuest(r_idx)));
                        }
                    }
                }
                for (i, c) in player.contracts.iter().enumerate() {
                    let pen = c.penalty();
                    list.push((format!("Отменить контракт: {} (штраф {} кр.)", c.target_name, pen), pen, ShopAction::CancelContract(i)));
                }
                list
            }
            BuildingKind::BlackMarket => {
                let mut list = vec![
                    ("Нелегальный стимулятор рефлексов (+1 Реакция)".to_string(), 95, ShopAction::BlackMarketStim),
                ];
                if player.main_quest.stage == 2 && sys_id == t[2] && !player.main_quest.keys_collected[2] {
                    list.push(("Перехватить 3-й фрагмент памяти у наемников (Сюжет)".to_string(), 0, ShopAction::BlackMarketQuestKey));
                }
                list
            }
                    }
    }

    pub fn draw(&self, canvas: &mut Canvas, map_w: usize, map_h: usize, player: &PlayerState, galaxy: &Galaxy) {
        let (_, title, color) = self.kind.label();
        canvas.draw_box(0, 0, map_w, map_h, &format!("{} — {}", title.to_uppercase(), self.planet_name), color);

        canvas.draw_text(
            4,
            2,
            &format!("Кредиты: {} кр. | Трюм: {}/{} т | Контракты: {}/4", player.ship.credits, player.cargo_used(), player.ship.cargo_max, player.contracts.len()),
            Color::Yellow,
        );
        let sub = if matches!(self.kind, BuildingKind::Armory | BuildingKind::Shipyard | BuildingKind::SciCenter | BuildingKind::Bar) {
            "Выберите позицию (1-6) или нажмите [R] для смены списка:"
        } else {
            "Выберите действие (нажмите цифру):"
        };
        canvas.draw_text(4, 4, sub, Color::Grey);

        let opts = self.items(player, galaxy);
        for (idx, (label, cost, _)) in opts.iter().enumerate() {
            let cost_str = if *cost > 0 { format!(" [{} кр.]", cost) } else { String::new() };
            canvas.draw_text_clipped(4, 6 + idx * 2, map_w.saturating_sub(8), &format!("[{}] {}{}", idx + 1, label, cost_str), Color::White);
        }
        canvas.draw_text(4, map_h.saturating_sub(3), "[Q] Выйти на улицу города | [Esc] Меню паузы", Color::Yellow);
    }
    pub fn handle_key(
        &mut self,
        code: KeyCode,
        player: &mut PlayerState,
        galaxy: &Galaxy,
        log: &mut Vec<String>,
    ) -> BuildingActionResult {
if matches!(code, KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Char('й') | KeyCode::Char('Й')) {
    return BuildingActionResult::CloseBuilding;
}
        if matches!(code, KeyCode::Char('r') | KeyCode::Char('R') | KeyCode::Char('к') | KeyCode::Char('К')) {
            self.catalog_page += 1;
            log.push("Список предложений обновлен.".to_string());
            return BuildingActionResult::Stay;
        }

        let choice = match code {
            KeyCode::Char('1') => Some(0),
            KeyCode::Char('2') => Some(1),
            KeyCode::Char('3') => Some(2),
            KeyCode::Char('4') => Some(3),
            KeyCode::Char('5') => Some(4),
            KeyCode::Char('6') => Some(5),
            _ => None,
        };

        let Some(idx) = choice else { return BuildingActionResult::Stay; };
        let opts = self.items(player, galaxy);
        let Some((_, cost, action)) = opts.get(idx).cloned() else { return BuildingActionResult::Stay; };

        if player.ship.credits < cost {
            log.push(format!("Недостаточно кредитов! Нужно {} кр.", cost));
            return BuildingActionResult::Stay;
        }

        match action {
            ShopAction::RepairShip => {
                player.ship.credits -= cost;
                player.ship.hull = (player.ship.hull + 35).min(player.ship.max_hull);
                log.push("Техники залатали пробоины обшивки (+35 HP).".to_string());
                if !player.main_quest.ship_repaired && player.ship.hull >= 60 {
                    player.main_quest.ship_repaired = true;
                    log.push("СЮЖЕТ: Реактор корабля стабилизирован! (Шаг 1/3 Акта I выполнен)".to_string());
                }
            }
            ShopAction::RefuelShip => {
                player.ship.credits -= cost;
                player.ship.fuel = (player.ship.fuel + 50).min(player.ship.max_fuel);
                log.push("Топливные баки заправлены (+50 ед.).".to_string());
            }
            ShopAction::ChargeRover => {
                player.ship.credits -= cost;
                player.ship.rover_charge = 100;
                log.push("Аккумулятор вездехода заряжен на 100%.".to_string());
            }
            ShopAction::Launch => {
                log.push("Запуск двигателей. Взлет на орбиту...".to_string());
                return BuildingActionResult::LaunchToOrbit;
            }
            ShopAction::UpgradeHull => {
                player.ship.credits -= cost;
                player.ship.max_hull += 20;
                player.ship.hull += 20;
                log.push("Установлены бронеплиты (+20 макс. корпуса).".to_string());
            }
            ShopAction::UpgradeFuelTank => {
                player.ship.credits -= cost;
                player.ship.max_fuel += 25;
                log.push("Установлен дополнительный топливный бак (+25 ед.).".to_string());
            }
            ShopAction::UpgradeCargo => {
                if player.ship.cargo_max >= 50 {
                    log.push("Грузовой отсек уже расширен до максимума (50 т)!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.ship.cargo_max = (player.ship.cargo_max + 5).min(50);
                    log.push(format!("Грузовой отсек расширен (+5 т). Вместимость: {} т.", player.ship.cargo_max));
                }
            }
            ShopAction::BuyShipWeapon(w) => {
                player.ship.credits -= cost;
                player.ship_gear.weapon = Some(w);
                log.push(format!("На корабль установлено: {}.", w.stats().0));
            }
            ShopAction::BuyShipShield(s) => {
                player.ship.credits -= cost;
                player.ship_gear.shield = Some(s);
                log.push(format!("На корабль установлен щит: {}.", s.stats().0));
            }
            ShopAction::BuyMissile(m) => {
                if player.ship_gear.buy_missile(m) {
                    player.ship.credits -= cost;
                    log.push(format!("Загружена {} ({}/3 шт.).", m.stats().0, player.ship_gear.missile_count));
                } else {
                    log.push("Ракетный отсек полон (максимум 3 одинаковые ракеты)!".to_string());
                }
            }
            ShopAction::BuyHeroWeapon(w) => {
                player.ship.credits -= cost;
                player.hero_gear.equip_weapon(w);
                log.push(format!("Экипировано оружие: {} ({}).", w.stats().0, player.hero_gear.summary()));
            }
            ShopAction::BuySuit(s) => {
                player.ship.credits -= cost;
                player.hero_gear.suit = Some(s);
                log.push(format!("Надет скафандр: {}.", s.stats().0));
            }
            ShopAction::BuyHandShield(s) => {
                player.ship.credits -= cost;
                player.hero_gear.equip_shield(s);
                log.push(format!("В руку взят щит: {} ({}).", s.stats().0, player.hero_gear.summary()));
            }
            ShopAction::BuyRoverWeapon(w) => {
                player.ship.credits -= cost;
                player.rover_gear.weapon = Some(w);
                log.push(format!("На вездеход установлено: {}.", w.stats().0));
            }
            ShopAction::BuyRoverShield(s) => {
                player.ship.credits -= cost;
                player.rover_gear.shield = Some(s);
                log.push(format!("На вездеход установлен щит: {}.", s.stats().0));
            }
            ShopAction::TakeContract(c) => {
                if player.contracts.len() >= 4 {
                    log.push("Лимит контрактов исчерпан (максимум 4 активных)!".to_string());
                } else if player.cargo_free() < c.cargo_tons {
                    log.push(format!("Не хватает места в трюме! Нужно {} т (свободно {} т).", c.cargo_tons, player.cargo_free()));
                } else {
                    log.push(format!("Принят контракт: {} (занято {} т).", c.title, c.cargo_tons));
                    player.contracts.push(c);
                }
            }
            ShopAction::CancelContract(c_idx) => {
                if c_idx < player.contracts.len() {
                    let removed = player.contracts.remove(c_idx);
                    player.ship.credits -= cost;
                    let r_idx = match removed.issuer_race { Race::Humans => 0, Race::Cyborgs => 1, Race::Reptilians => 2, Race::Insectoids => 3, Race::Psionics => 4, Race::AncientAI => 0 };
                    player.reputation[r_idx] -= 5;
                    log.push(format!("Контракт '{}' расторгнут. Уплачен штраф {} кр. (-5 репутации).", removed.target_name, cost));
                }
            }
            ShopAction::PalaceHeal => {
                player.hero.health = player.hero.max_health;
                log.push("Личный Дворец: здоровье полностью восстановлено (100% HP).".to_string());
            }
            ShopAction::ColonyFreeService => {
                player.ship.hull = player.ship.max_hull;
                player.ship.fuel = player.ship.max_fuel;
                player.ship.rover_charge = 100;
                log.push("Космопорт колонии: корабль, бак и вездеход восстановлены на 100%.".to_string());
            }
            ShopAction::PlantTrees => {
                player.ship.credits -= cost;
                player.race_quests.colony_trees += 15;
                log.push(format!("На планете высажена роща деревьев (+15 ♣)! Всего доп. рощ: {}.", player.race_quests.colony_trees));
            }
            ShopAction::AcceptRaceQuest(r_idx) => {
                let t_sys = &galaxy.systems[player.race_quests.target_sys[r_idx]].name;
                if player.race_quests.status[r_idx] == 0 {
                    player.race_quests.status[r_idx] = 1;
                    let desc = match r_idx {
                        0 => format!("Люди (100 реп.): Уничтожить 3 пиратских корабля подряд в системе {}.", t_sys),
                        1 => format!("Киборги (100 реп.): Уничтожить мятежный крейсер на орбите системы {}.", t_sys),
                        2 => format!("Рептилоиды (100 реп.): Победить вожака наемников на Черном рынке в системе {}.", t_sys),
                        3 => format!("Инсектоиды (100 реп.): Зачистить мертвую планету в системе {} от 5 сбойных роботов.", t_sys),
                        _ => format!("Псионики (100 реп.): Пройти испытание Пустоты в системе {}.", t_sys),
                    };
                    player.notes.push(desc.clone());
                    log.push(format!("ПРИНЯТО СПЕЦЗАДАНИЕ: {}", desc));
                } else {
                    log.push(format!("Задание активно! Направляйтесь в систему {}.", t_sys));
                }
            }
            ShopAction::ClaimRaceReward(r_idx) => {
                player.race_quests.status[r_idx] = 2;
                match r_idx {
                    0 => { player.ship_gear.shield = Some(ShipShieldKind::TerraAegis); log.push("ПРИЗ ЛЮДЕЙ: Щит «Эгида Терры» (25% поглощения урона)!".to_string()); }
                    1 => { player.ship_gear.weapon = Some(ShipWeaponKind::Singularity); log.push("ПРИЗ КИБОРГОВ: Орудие «Сингулярность» (60 урона)!".to_string()); }
                    2 => { player.hero_gear.suit = Some(SuitKind::AncientScale); log.push("ПРИЗ РЕПТИЛОИДОВ: Броня «Чешуя Древнего Ящера» (+16 защ., +5 HP/ход)!".to_string()); }
                    3 => { player.race_quests.has_terraformer = true; log.push("ПРИЗ ИНСЕКТОИДОВ: Гео-инкубатор Роя! Нажмите [T] на безжизненной планете!".to_string()); }
                    _ => { player.race_quests.has_psi_beacon = true; log.push("ПРИЗ ПСИОНИКОВ: «Пси-маяк Бездны»! Нажмите [T] в космосе для телепорта!".to_string()); }
                }
            }
            ShopAction::BarRumors => {
                player.ship.credits -= cost;
                player.notes.push(format!("{}: на окраинах фиксируют странные беспилотники.", self.planet_name));
                log.push("Записаны слухи о неопознанных кораблях.".to_string());
            }
ShopAction::ExchangeSellOre(price) => {
    if player.ship.ore_tons > 0 {
        let gained = player.ship.ore_tons * price;
        log.push(format!("Продано {} т руды по {} кр./т (+{} кр.).", player.ship.ore_tons, price, gained));
        player.ship.credits += gained;
        player.ship.ore_tons = 0;
    } else {
        log.push("В трюме нет редкой руды! Добывайте её вездеходом на мертвых планетах.".to_string());
    }
}
ShopAction::ExchangeSellScrap(price) => {
    if player.ship.scrap_tons > 0 {
        let gained = player.ship.scrap_tons * price;
        log.push(format!("Продано {} т космического лома по {} кр./т (+{} кр.).", player.ship.scrap_tons, price, gained));
        player.ship.credits += gained;
        player.ship.scrap_tons = 0;
    } else {
        log.push("В трюме нет лома! Собирайте его после побед в космосе и над роботами.".to_string());
    }
}
ShopAction::BankTakeLoan => {
    if player.ship.bank_debt == 0 {
        player.ship.credits += 300;
        player.ship.bank_debt = 375;
        log.push("Банк выдал кредит +300 кр. К возврату: 375 кр. (процент капает при прыжках!).".to_string());
    }
}
ShopAction::BankPayDebt(amount) => {
    player.ship.credits -= amount;
    player.ship.bank_debt = (player.ship.bank_debt - amount).max(0);
    if player.ship.bank_debt == 0 {
        log.push("Кредит полностью погашен! Кредитная история чиста.".to_string());
    } else {
        log.push(format!("Внесен платеж {} кр. Остаток долга: {} кр.", amount, player.ship.bank_debt));
    }
}
            ShopAction::ExchangeRepairKit => {
                player.ship.credits -= cost;
                player.ship.hull = (player.ship.hull + 20).min(player.ship.max_hull);
                log.push("Использован ремкомплект (+20 HP корпуса).".to_string());
            }
            ShopAction::ScanMemory => {
                player.ship.credits -= cost;
                if !player.main_quest.brain_scanned {
                    player.main_quest.brain_scanned = true;
                    player.notes.push("Скан мозга: память стерта принудительно защитным протоколом!".to_string());
                    log.push("СЮЖЕТ: Память стерта аварийным протоколом! (Шаг 2/3 Акта I выполнен)".to_string());
                } else {
                    log.push("Повторное сканирование не выявило новых данных.".to_string());
                }
            }
            ShopAction::MedImplantReact => {
                player.ship.credits -= cost;
                player.hero.aug_mode = AugMode::Implants;
                player.hero.reaction += 2;
                log.push("Установлен нейро-ускоритель (+2 Реакция).".to_string());
            }
            ShopAction::MedImplantStr => {
                player.ship.credits -= cost;
                player.hero.aug_mode = AugMode::Implants;
                player.hero.strength += 2;
                log.push("Установлен титановый каркас (+2 Сила).".to_string());
            }
            ShopAction::MedRemove | ShopAction::PsiRemove => {
                if player.hero.aug_mode != AugMode::None {
                    if !self.is_own_colony { player.ship.credits -= cost; }
                    player.hero.aug_mode = AugMode::None;
                    player.hero.installed_augs.clear();
                    log.push("Слоты модификаций тела очищены.".to_string());
                }
            }
            ShopAction::PsiVoid => {
                player.ship.credits -= cost;
                player.hero.aug_mode = AugMode::PsiCrystals;
                player.hero.psi += 2;
                log.push("Вживлен Кристалл Пустоты (+2 Пси).".to_string());
            }
            ShopAction::PsiFlow => {
                player.ship.credits -= cost;
                player.hero.aug_mode = AugMode::PsiCrystals;
                player.hero.endurance += 2;
                log.push("Вживлен Кристалл Потока (+2 Выносливость).".to_string());
            }
            ShopAction::HotelRest => {
                player.ship.credits -= cost;
                player.hero.health = player.hero.max_health;
                log.push("Отдых в отеле: здоровье восстановлено до 100%.".to_string());
            }
            ShopAction::AdminRep => {
                player.ship.credits -= cost;
                let r_idx = match self.race { Race::Humans => 0, Race::Cyborgs => 1, Race::Reptilians => 2, Race::Insectoids => 3, Race::Psionics => 4, Race::AncientAI => 0 };
                player.reputation[r_idx] += 10;
                log.push(format!("Репутация у расы [{}] выросла на +10.", self.race.name()));
            }
            ShopAction::QuestSciAction => {
                let sys_id = player.ship.system_id;
                let t = player.main_quest.target_systems;
                if player.main_quest.stage == 1 {
                    if !player.main_quest.ship_repaired || !player.main_quest.brain_scanned {
                        log.push("Сначала почините корпус (>=60%) и пройдите нейросканирование в Медблоке/Пси-зале!".to_string());
                    } else {
                        player.ship.credits -= cost;
                        player.main_quest.stage = 2;
                        player.main_quest.ai_revealed = true;
                        player.notes.push("ОТКРЫТИЕ: Нападавшие — Древний ИИ! Ключ разбит на 5 фрагментов.".to_string());
                        if player.main_quest.scenario == StoryScenario::EventHorizon {
                            log.push("АКТ I ЗАВЕРШЕН! Угроза Культа Бездны раскрыта. См. 5 компонентов в [2] Сюжет!".to_string());
                        } else {
                            log.push("АКТ I ЗАВЕРШЕН! Раскрыт Древний ИИ. См. 5 целей во вкладке [2] Сюжет!".to_string());
                        }
                    }
                } else if player.main_quest.stage == 2 && sys_id == t[1] && !player.main_quest.keys_collected[1] {
                    player.ship.credits -= cost;
                    player.main_quest.keys_collected[1] = true;
                    player.notes.push("Архив Киборгов: получен 2-й фрагмент памяти.".to_string());
                    log.push(format!("СЮЖЕТ: Получен 2-й фрагмент памяти! ({}/5)", player.main_quest.keys_count()));
                } else if player.main_quest.stage == 2 && sys_id == t[3] && !player.main_quest.keys_collected[3] {
                    if player.hero.aug_mode == AugMode::None {
                        log.push("Капсула требует резонанса Пси-кристалла или взлома Кибер-имплантом!".to_string());
                    } else {
                        player.ship.credits -= cost;
                        player.main_quest.keys_collected[3] = true;
                        player.notes.push("Храм Псиоников: капсула вскрыта, получен 4-й фрагмент!".to_string());
                        log.push(format!("СЮЖЕТ: Получен 4-й фрагмент памяти! ({}/5)", player.main_quest.keys_count()));
                    }
                } else {
                    player.ship.credits -= cost;
                    log.push("Сканирование завершено. Посторонних кодов не обнаружено.".to_string());
                }

                if player.main_quest.stage == 2 && player.main_quest.keys_count() == 5 {
                    player.main_quest.stage = 3;
                    log.push("АКТ III: Все 5 фрагментов собраны! На карте открыта система 'Колыбель'!".to_string());
                }
            }
            ShopAction::BlackMarketStim => {
                player.ship.credits -= cost;
                player.hero.reaction += 1;
                log.push("Введен нелегальный стимулятор (+1 Реакция).".to_string());
            }
            ShopAction::BlackMarketQuestKey => {
                player.main_quest.keys_collected[2] = true;
                player.notes.push("Черный рынок: перехвачен 3-й фрагмент памяти!".to_string());
                log.push(format!("СЮЖЕТ: 3-й фрагмент захвачен ({}/5)! Наемники атакуют!", player.main_quest.keys_count()));
                if player.main_quest.keys_count() == 5 {
                    player.main_quest.stage = 3;
                    log.push("АКТ III: Все 5 фрагментов собраны! На карте открыта система 'Колыбель'!".to_string());
                }
                return BuildingActionResult::TriggerAmbush;
            }
        }
        BuildingActionResult::Stay
    }
}


