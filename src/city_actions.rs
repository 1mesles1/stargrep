use crossterm::event::KeyCode;
use crossterm::style::Color;
use crate::canvas::Canvas;
use crate::contracts::{generate_bar_contracts, Contract};
use crate::equipment::{
    HeroWeaponKind, HandShieldKind, MissileKind, RoverShieldKind, RoverWeaponKind,
    ShipShieldKind, ShipWeaponKind, SuitKind,
};
use crate::options::{Lang, StoryScenario};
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
    BuyHeroWeapon(HeroWeaponKind, bool),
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
    UpgradeRoverBattery200,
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

    pub fn items(&self, player: &PlayerState, galaxy: &Galaxy, lang: Lang) -> Vec<(String, i32, ShopAction)> {
        let mut rng = SeedRng::new(self.catalog_page.wrapping_mul(9973) ^ (self.planet_name.len() as u64));
        let sys_id = player.ship.system_id;
        let t = player.main_quest.target_systems;

        match self.kind {
            BuildingKind::Spaceport => if self.is_own_colony {
                vec![
                    (if lang == Lang::En { "Full ship & rover service (FREE)" } else { "Полное обслуживание корабля и вездехода (БЕСПЛАТНО)" }.to_string(), 0, ShopAction::ColonyFreeService),
                    (if lang == Lang::En { "Launch into colony orbit" } else { "Взлететь на орбиту своей планеты" }.to_string(), 0, ShopAction::Launch),
                ]
            } else {
                vec![
                    (if lang == Lang::En { "Repair ship hull (+35 HP)" } else { "Починить корпус корабля (+35 HP)" }.to_string(), 60, ShopAction::RepairShip),
                    (if lang == Lang::En { "Refuel ship tank (+50 units)" } else { "Заправить топливный бак (+50 ед.)" }.to_string(), 40, ShopAction::RefuelShip),
                    (if lang == Lang::En { "Recharge rover battery to 100%" } else { "Зарядить аккумулятор вездехода до 100%" }.to_string(), 25, ShopAction::ChargeRover),
                    (if lang == Lang::En { "Launch into planet orbit" } else { "Взлететь на орбиту планеты" }.to_string(), 0, ShopAction::Launch),
                ]
            },
            BuildingKind::Shipyard => {
                let sw = ShipWeaponKind::all()[(rng.next_u64() as usize) % 5];
                let ss = ShipShieldKind::all()[(rng.next_u64() as usize) % 3];
                let ms = MissileKind::all()[(rng.next_u64() as usize) % 5];
                vec![
                    (if lang == Lang::En { "Reinforce hull plating (+20 max HP)" } else { "Усилить обшивку (+20 макс. HP)" }.to_string(), 140, ShopAction::UpgradeHull),
                    (if lang == Lang::En { "Expand fuel tank (+25 max fuel)" } else { "Расширить бак (+25 макс. топлива)" }.to_string(), 120, ShopAction::UpgradeFuelTank),
                    (if lang == Lang::En { format!("Expand cargo hold (+5t, now {}/50t)", player.ship.cargo_max) } else { format!("Расширить трюм (+5 т, сейчас {}/50 т)", player.ship.cargo_max) }, 110, ShopAction::UpgradeCargo),
                    (if lang == Lang::En { format!("Weapon: {} (dmg {})", sw.stats_lang(lang).0, sw.stats_lang(lang).1) } else { format!("Орудие: {} (урон {})", sw.stats_lang(lang).0, sw.stats_lang(lang).1) }, sw.stats_lang(lang).2, ShopAction::BuyShipWeapon(sw)),
                    (if lang == Lang::En { format!("Shield: {} (def {})", ss.stats_lang(lang).0, ss.stats_lang(lang).1) } else { format!("Щит: {} (защ. {})", ss.stats_lang(lang).0, ss.stats_lang(lang).1) }, ss.stats_lang(lang).2, ShopAction::BuyShipShield(ss)),
                    (if lang == Lang::En { format!("Load {} (dmg {}, max 3)", ms.stats_lang(lang).0, ms.stats_lang(lang).1) } else { format!("Зарядить {} (урон {}, макс 3)", ms.stats_lang(lang).0, ms.stats_lang(lang).1) }, ms.stats_lang(lang).2, ShopAction::BuyMissile(ms)),
                ]
            }
            BuildingKind::Armory => {
                let w1 = HeroWeaponKind::all()[(rng.next_u64() as usize) % 11];
                let w2 = HeroWeaponKind::all()[(rng.next_u64() as usize) % 11];
                let suit = SuitKind::all()[(rng.next_u64() as usize) % 3];
                let shd = HandShieldKind::all()[(rng.next_u64() as usize) % 3];
                let h1 = if w1.stats().1 == 2 { if lang == Lang::En { "[2-Hands]" } else { "[2-руки]" } } else if lang == Lang::En { "[L-Hand]" } else { "[Л-рука]" };
                let h2 = if w2.stats().1 == 2 { if lang == Lang::En { "[2-Hands]" } else { "[2-руки]" } } else if lang == Lang::En { "[R-Hand]" } else { "[П-рука]" };
                vec![
                    (if lang == Lang::En { format!("{} {} (dmg {})", h1, w1.stats_lang(lang).0, w1.stats_lang(lang).2) } else { format!("{} {} (урон {})", h1, w1.stats_lang(lang).0, w1.stats_lang(lang).2) }, w1.stats_lang(lang).3, ShopAction::BuyHeroWeapon(w1, false)),
                    (if lang == Lang::En { format!("{} {} (dmg {})", h2, w2.stats_lang(lang).0, w2.stats_lang(lang).2) } else { format!("{} {} (урон {})", h2, w2.stats_lang(lang).0, w2.stats_lang(lang).2) }, w2.stats_lang(lang).3, ShopAction::BuyHeroWeapon(w2, true)),
                    (if lang == Lang::En { format!("[Suit] {} (def {})", suit.stats_lang(lang).0, suit.stats_lang(lang).1) } else { format!("[Броня] {} (защ. {})", suit.stats_lang(lang).0, suit.stats_lang(lang).1) }, suit.stats_lang(lang).2, ShopAction::BuySuit(suit)),
                    (if lang == Lang::En { format!("[R-Hand Shield] {} (def +{})", shd.stats_lang(lang).0, shd.stats_lang(lang).1) } else { format!("[П-рука Щит] {} (защ. +{})", shd.stats_lang(lang).0, shd.stats_lang(lang).1) }, shd.stats_lang(lang).2, ShopAction::BuyHandShield(shd)),
                ]
            }
            BuildingKind::SciCenter => {
                let rw = RoverWeaponKind::all()[(rng.next_u64() as usize) % 5];
                let rs = RoverShieldKind::all()[(rng.next_u64() as usize) % 3];
                let is_hz = player.main_quest.scenario == StoryScenario::EventHorizon;
                let quest_label = if player.main_quest.stage == 1 {
                    if is_hz {
                        (if lang == Lang::En { "Submit gravity probe data to scientists (Story)" } else { "Передать замеры грави-зонда ученым (Сюжет)" }.to_string(), 40)
                    } else {
                        (if lang == Lang::En { "Decrypt ship black box (Story)" } else { "Расшифровать черный ящик корабля (Сюжет)" }.to_string(), 40)
                    }
                } else if player.main_quest.stage == 2 && sys_id == t[1] && !player.main_quest.keys_collected[1] {
                    let cost = if player.reputation[1] >= 20 { 0 } else { 250 };
                    (if lang == Lang::En { "Retrieve 2nd memory shard from Cyborgs (Story)" } else { "Забрать 2-й фрагмент памяти у Киборгов (Сюжет)" }.to_string(), cost)
                } else if player.main_quest.stage == 2 && sys_id == t[3] && !player.main_quest.keys_collected[3] {
                    (if lang == Lang::En { "Open resonance capsule: 4th shard (Story)" } else { "Вскрыть резонансную капсулу: 4-й фрагмент (Сюжет)" }.to_string(), 60)
                } else {
                    (if lang == Lang::En { "System diagnostics (no shards here)" } else { "Диагностика систем (фрагментов здесь нет)" }.to_string(), 10)
                };
                let mut res = vec![
                    (quest_label.0, quest_label.1, ShopAction::QuestSciAction),
                    (if lang == Lang::En { format!("Rover: {} (dmg {})", rw.stats_lang(lang).0, rw.stats_lang(lang).1) } else { format!("Вездеход: {} (урон {})", rw.stats_lang(lang).0, rw.stats_lang(lang).1) }, rw.stats_lang(lang).2, ShopAction::BuyRoverWeapon(rw)),
                    (if lang == Lang::En { format!("Rover: {} (def {})", rs.stats_lang(lang).0, rs.stats_lang(lang).1) } else { format!("Вездеход: {} (защ. {})", rs.stats_lang(lang).0, rs.stats_lang(lang).1) }, rs.stats_lang(lang).2, ShopAction::BuyRoverShield(rs)),
                ];
                if self.is_own_colony {
                    res.push((if lang == Lang::En { "Terraforming: plant tree grove (+15 ♣)" } else { "Озеленение: высадить рощу деревьев (+15 ♣)" }.to_string(), 80, ShopAction::PlantTrees));
                    if player.ship.rover_max_charge < 200 {
                        res.push((if lang == Lang::En { "Colony tech: Rover battery 200% (450 cr. + 3t ore + 3t scrap)" } else { "Проект колонии: батарея вездехода 200% (450 кр. + 3 т руды + 3 т лома)" }.to_string(), 450, ShopAction::UpgradeRoverBattery200));
                    }
                }
                res
            }
            BuildingKind::Bar => {
                let bar_seed = galaxy.seed ^ (sys_id as u64).wrapping_mul(4099) ^ self.catalog_page.wrapping_mul(7919);
                let offers = generate_bar_contracts(galaxy, sys_id, &self.planet_name, self.race, bar_seed, lang);
                let mut list: Vec<(String, i32, ShopAction)> = offers
                    .into_iter()
                    .map(|c| {
                        let lbl = if lang == Lang::En { format!("[{}] {} (+{} cr.)", c.kind_tag_lang(lang), c.title, c.reward) } else { format!("[{}] {} (+{} кр.)", c.kind_tag_lang(lang), c.title, c.reward) };
                        (lbl, 0, ShopAction::TakeContract(c))
                    })
                    .collect();
                list.push((if lang == Lang::En { "Buy rumors from smugglers" } else { "Купить слухи у контрабандистов" }.to_string(), 30, ShopAction::BarRumors));
                list
            }
BuildingKind::Exchange => {
    let ore_price = 45 + ((self.planet_name.len() as i32 * 7) % 30);   // 45..74 кр./т
    let scrap_price = 30 + ((self.planet_name.len() as i32 * 5) % 25); // 30..54 кр./т
    vec![
        (if lang == Lang::En { format!("Sell ore ({} cr./t, in hold: {}t)", ore_price, player.ship.ore_tons) } else { format!("Продать руду ({} кр./т, в трюме: {} т)", ore_price, player.ship.ore_tons) }, 0, ShopAction::ExchangeSellOre(ore_price)),
        (if lang == Lang::En { format!("Sell scrap ({} cr./t, in hold: {}t)", scrap_price, player.ship.scrap_tons) } else { format!("Продать лом ({} кр./т, в трюме: {} т)", scrap_price, player.ship.scrap_tons) }, 0, ShopAction::ExchangeSellScrap(scrap_price)),
        (if lang == Lang::En { "Buy hull repair kit (+20 HP)" } else { "Купить ремкомплект корпуса (+20 HP)" }.to_string(), 45, ShopAction::ExchangeRepairKit),
    ]
}
BuildingKind::Bank => {
    if player.ship.bank_debt == 0 {
        vec![
            (if lang == Lang::En { "Take loan: +300 cr. (repay: 375 cr., +25%)" } else { "Оформить кредит: +300 кр. (к возврату: 375 кр., +25%)" }.to_string(), 0, ShopAction::BankTakeLoan),
        ]
    } else {
        let part = player.ship.bank_debt.min(100);
        vec![
            (if lang == Lang::En { format!("Pay off full debt ({} cr.)", player.ship.bank_debt) } else { format!("Погасить долг полностью ({} кр.)", player.ship.bank_debt) }, player.ship.bank_debt, ShopAction::BankPayDebt(player.ship.bank_debt)),
            (if lang == Lang::En { format!("Make partial payment ({} cr.)", part) } else { format!("Внести частичный платеж ({} кр.)", part) }, part, ShopAction::BankPayDebt(part)),
        ]
    }
}
            BuildingKind::Medbay => if self.is_own_colony {
                vec![(if lang == Lang::En { "Remove implants and psi-crystals (FREE)" } else { "Извлечь импланты и пси-кристаллы (БЕСПЛАТНО)" }.to_string(), 0, ShopAction::MedRemove)]
            } else {
                let mut list = vec![(if lang == Lang::En { "Neural memory scan (Story)" } else { "Нейросканирование памяти (Сюжет)" }.to_string(), 20, ShopAction::ScanMemory)];
                if player.hero.aug_mode == AugMode::PsiCrystals {
                    list.push((if lang == Lang::En { "DENIED: Psi-crystals detected in body!" } else { "ОТКАЗ: В организме обнаружены пси-кристаллы!" }.to_string(), 0, ShopAction::MedRemove));
                } else {
                    list.push((if lang == Lang::En { "Install neuro-booster (+2 Reaction) [Implant]" } else { "Вживить нейро-ускоритель (+2 Реакция) [Имплант]" }.to_string(), 120, ShopAction::MedImplantReact));
                    list.push((if lang == Lang::En { "Install titanium frame (+2 Strength) [Implant]" } else { "Вживить титановый каркас (+2 Сила) [Имплант]" }.to_string(), 120, ShopAction::MedImplantStr));
                    list.push((if lang == Lang::En { "Remove all implants (clear slots)" } else { "Извлечь все импланты (очистить слоты)" }.to_string(), 50, ShopAction::MedRemove));
                }
                list
            }
            BuildingKind::PsiSanctum => {
                let mut list = vec![(if lang == Lang::En { "Mental memory scan (Story)" } else { "Ментальное сканирование памяти (Сюжет)" }.to_string(), 20, ShopAction::ScanMemory)];
                if player.hero.aug_mode == AugMode::Implants {
                    list.push((if lang == Lang::En { "DENIED: Cyber-implants block psi-resonance!" } else { "ОТКАЗ: Кибер-импланты блокируют пси-резонанс!" }.to_string(), 0, ShopAction::PsiRemove));
                } else {
                    list.push((if lang == Lang::En { "Void Crystal Resonance (+2 Psi) [Crystal]" } else { "Резонанс Кристалла Пустоты (+2 Пси) [Кристалл]" }.to_string(), 120, ShopAction::PsiVoid));
                    list.push((if lang == Lang::En { "Flow Crystal Resonance (+2 Endurance) [Crystal]" } else { "Резонанс Кристалла Потока (+2 Выносл.) [Кристалл]" }.to_string(), 120, ShopAction::PsiFlow));
                    list.push((if lang == Lang::En { "Remove psi-crystals (clear slots)" } else { "Извлечь пси-кристаллы (очистить слоты)" }.to_string(), 50, ShopAction::PsiRemove));
                }
                list
            }
            BuildingKind::Hotel => vec![(if lang == Lang::En { "Rent room and recover (HP 100%)" } else { "Снять номер и восстановиться (HP 100%)" }.to_string(), 20, ShopAction::HotelRest)],
            BuildingKind::Palace => vec![
                (if lang == Lang::En { "Rest in royal quarters (Health 100%, FREE)" } else { "Отдохнуть в личных покоях (Здоровье 100%, БЕСПЛАТНО)" }.to_string(), 0, ShopAction::PalaceHeal),
            ],
            BuildingKind::Admin => {
                let r_idx = match self.race { Race::Humans => 0, Race::Cyborgs => 1, Race::Reptilians => 2, Race::Insectoids => 3, Race::Psionics => 4, Race::AncientAI => 0 };
                let mut list = vec![(if lang == Lang::En { "Pay diplomatic fee (+10 reputation)" } else { "Оплатить пошлину и улучшить репутацию (+10)" }.to_string(), 100, ShopAction::AdminRep)];
                if player.reputation[r_idx] >= 100 {
                    let st = player.race_quests.status[r_idx];
                    if st == 0 {
                        list.push((if lang == Lang::En { format!("FACTION TRIAL [{}]: Council Mandate (100 rep)", self.race.name_lang(lang)) } else { format!("СПЕЦЗАДАНИЕ РАСЫ [{}]: Поручение Совета (100 реп.)", self.race.name()) }, 0, ShopAction::AcceptRaceQuest(r_idx)));
                    } else if st == 1 {
                        let t_sys = &galaxy.systems[player.race_quests.target_sys[r_idx]].name;
                        let done = match r_idx { 0 => player.race_quests.progress[0] >= 3, 3 => player.race_quests.progress[3] >= 5, _ => player.race_quests.progress[r_idx] >= 1 };
                        if done {
                            list.push((if lang == Lang::En { format!("CLAIM FACTION GRAND REWARD [{}]!", self.race.name_lang(lang)) } else { format!("ПОЛУЧИТЬ СУПЕР-ПРИЗ РАСЫ [{}]!", self.race.name()) }, 0, ShopAction::ClaimRaceReward(r_idx)));
                        } else {
                            list.push((if lang == Lang::En { format!("Trial active -> system {} ({})", t_sys, player.race_quests.progress[r_idx]) } else { format!("Задание активно -> система {} ({})", t_sys, player.race_quests.progress[r_idx]) }, 0, ShopAction::AcceptRaceQuest(r_idx)));
                        }
                    }
                }
                for (i, c) in player.contracts.iter().enumerate() {
                    let pen = c.penalty();
                    list.push((if lang == Lang::En { format!("Cancel contract: {} (penalty {} cr.)", c.target_name, pen) } else { format!("Отменить контракт: {} (штраф {} кр.)", c.target_name, pen) }, pen, ShopAction::CancelContract(i)));
                }
                list
            }
            BuildingKind::BlackMarket => {
                let mut list = vec![
                    (if lang == Lang::En { "Illegal reflex stimulator (+1 Reaction)" } else { "Нелегальный стимулятор рефлексов (+1 Реакция)" }.to_string(), 95, ShopAction::BlackMarketStim),
                ];
                if player.main_quest.stage == 2 && sys_id == t[2] && !player.main_quest.keys_collected[2] {
                    list.push((if lang == Lang::En { "Intercept 3rd memory shard from mercenaries (Story)" } else { "Перехватить 3-й фрагмент памяти у наемников (Сюжет)" }.to_string(), 0, ShopAction::BlackMarketQuestKey));
                }
                list
            }
                    }
    }

    pub fn draw(&self, canvas: &mut Canvas, map_w: usize, map_h: usize, player: &PlayerState, galaxy: &Galaxy, lang: Lang) {
        let (_, title, color) = self.kind.label_lang(lang);
        canvas.draw_box(0, 0, map_w, map_h, &format!("{} — {}", title.to_uppercase(), self.planet_name), color);

        canvas.draw_text(
            4,
            2,
            &if lang == Lang::En { format!("Credits: {} cr. | Cargo: {}/{}t | Jobs: {}/4", player.ship.credits, player.cargo_used(), player.ship.cargo_max, player.contracts.len()) } else { format!("Кредиты: {} кр. | Трюм: {}/{} т | Контракты: {}/4", player.ship.credits, player.cargo_used(), player.ship.cargo_max, player.contracts.len()) },
            Color::Yellow,
        );
        let sub = if matches!(self.kind, BuildingKind::Armory | BuildingKind::Shipyard | BuildingKind::SciCenter | BuildingKind::Bar) {
            if lang == Lang::En { "Select an option (1-6) or press [R] to refresh list:" } else { "Выберите позицию (1-6) или нажмите [R] для смены списка:" }
        } else {
            if lang == Lang::En { "Select an action (press number):" } else { "Выберите действие (нажмите цифру):" }
        };
        canvas.draw_text(4, 4, sub, Color::Grey);

        let opts = self.items(player, galaxy, lang);
        for (idx, (label, cost, _)) in opts.iter().enumerate() {
            let cost_str = if *cost > 0 { if lang == Lang::En { format!(" [{} cr.]", cost) } else { format!(" [{} кр.]", cost) } } else { String::new() };
            canvas.draw_text_clipped(4, 6 + idx * 2, map_w.saturating_sub(8), &format!("[{}] {}{}", idx + 1, label, cost_str), Color::White);
        }
        canvas.draw_text(4, map_h.saturating_sub(3), if lang == Lang::En { "[Q] Exit to city street | [Esc] Pause menu" } else { "[Q] Выйти на улицу города | [Esc] Меню паузы" }, Color::Yellow);
    }
    pub fn handle_key(
        &mut self,
        code: KeyCode,
        player: &mut PlayerState,
        galaxy: &Galaxy,
        log: &mut Vec<String>,
        lang: Lang,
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
        let opts = self.items(player, galaxy, lang);
        let Some((_, cost, action)) = opts.get(idx).cloned() else { return BuildingActionResult::Stay; };

        if player.ship.credits < cost {
            log.push(format!("Недостаточно кредитов! Нужно {} кр.", cost));
            return BuildingActionResult::Stay;
        }

        match action {
            ShopAction::RepairShip => {
                if player.ship.hull >= player.ship.max_hull {
                    log.push("Корпус корабля уже полностью исправен!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.ship.hull = (player.ship.hull + 35).min(player.ship.max_hull);
                    log.push("Техники залатали пробоины обшивки (+35 HP).".to_string());
                    if !player.main_quest.ship_repaired && player.ship.hull >= 60 {
                        player.main_quest.ship_repaired = true;
                        log.push("СЮЖЕТ: Реактор корабля стабилизирован! (Шаг 1/3 Акта I выполнен)".to_string());
                    }
                }
            }
            ShopAction::RefuelShip => {
                if player.ship.fuel >= player.ship.max_fuel {
                    log.push("Топливный бак уже полон!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.ship.fuel = (player.ship.fuel + 50).min(player.ship.max_fuel);
                    log.push("Топливные баки заправлены (+50 ед.).".to_string());
                }
            }
            ShopAction::ChargeRover => {
                if player.ship.rover_charge >= player.ship.rover_max_charge {
                    log.push("Аккумулятор вездехода уже заряжен на 100%!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.ship.rover_charge = player.ship.rover_max_charge;
                    log.push("Аккумулятор вездехода заряжен на 100%.".to_string());
                }
            }
            ShopAction::Launch => {
                log.push(if lang == Lang::En { "Engines ignited. Launching into orbit...".to_string() } else { "Запуск двигателей. Взлет на орбиту...".to_string() });
                return BuildingActionResult::LaunchToOrbit;
            }
            ShopAction::UpgradeHull => {
                if player.ship.max_hull >= 200 {
                    log.push("Корпус корабля уже усилен до максимума (200 HP)!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.ship.max_hull = (player.ship.max_hull + 20).min(200);
                    player.ship.hull = (player.ship.hull + 20).min(player.ship.max_hull);
                    log.push(format!("Установлены бронеплиты (+20 HP). Макс. корпус: {} HP.", player.ship.max_hull));
                }
            }
            ShopAction::UpgradeFuelTank => {
                if player.ship.max_fuel >= 200 {
                    log.push("Топливный бак уже расширен до максимума (200 ед.)!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.ship.max_fuel = (player.ship.max_fuel + 25).min(200);
                    log.push(format!("Установлен дополнительный бак (+25 ед.). Макс. топливо: {} ед.", player.ship.max_fuel));
                }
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
                if player.ship_gear.weapon == Some(ShipWeaponKind::Singularity) {
                    log.push("Установлено уникальное орудие «Сингулярность» — замена невозможна!".to_string());
                    return BuildingActionResult::Stay;
                }
                let r = player.ship_gear.weapon.map(|o| o.stats().2).unwrap_or(0);
                player.ship.credits = player.ship.credits - cost + r;
                player.ship_gear.weapon = Some(w);
                log.push(if r > 0 { format!("Установлено: {} (возврат за старое: +{} кр.).", w.stats().0, r) } else { format!("На корабль установлено: {}.", w.stats().0) });
            }
            ShopAction::BuyShipShield(s) => {
                if player.ship_gear.shield == Some(ShipShieldKind::TerraAegis) {
                    log.push("Установлен уникальный щит «Эгида Терры» — замена невозможна!".to_string());
                    return BuildingActionResult::Stay;
                }
                let r = player.ship_gear.shield.map(|o| o.stats().2).unwrap_or(0);
                player.ship.credits = player.ship.credits - cost + r;
                player.ship_gear.shield = Some(s);
                log.push(if r > 0 { format!("Установлен щит: {} (возврат за старое: +{} кр.).", s.stats().0, r) } else { format!("На корабль установлен щит: {}.", s.stats().0) });
            }
            ShopAction::BuyMissile(m) => {
                if player.ship_gear.buy_missile(m) {
                    player.ship.credits -= cost;
                    log.push(format!("Загружена {} ({}/3 шт.).", m.stats().0, player.ship_gear.missile_count));
                } else { log.push("Ракетный отсек полон (максимум 3 одинаковые ракеты)!".to_string()); }
            }
            ShopAction::BuyHeroWeapon(w, to_right) => {
                let r = player.hero_gear.equip_weapon_hand(w, to_right);
                player.ship.credits = player.ship.credits - cost + r;
                log.push(if r > 0 { format!("Экипировано: {} (возврат за замену: +{} кр.).", w.stats().0, r) } else { format!("Экипировано оружие: {} ({}).", w.stats().0, player.hero_gear.summary()) });
            }
            ShopAction::BuySuit(s) => {
                if player.hero_gear.suit == Some(SuitKind::AncientScale) {
                    log.push("Надета уникальная броня «Чешуя Древнего Ящера» — замена невозможна!".to_string());
                    return BuildingActionResult::Stay;
                }
                let r = player.hero_gear.suit.map(|o| o.stats().2).unwrap_or(0);
                player.ship.credits = player.ship.credits - cost + r;
                player.hero_gear.suit = Some(s);
                log.push(if r > 0 { format!("Надет скафандр: {} (возврат за старый: +{} кр.).", s.stats().0, r) } else { format!("Надет скафандр: {}.", s.stats().0) });
            }
            ShopAction::BuyHandShield(s) => {
                let r = player.hero_gear.equip_shield_refund(s);
                player.ship.credits = player.ship.credits - cost + r;
                log.push(if r > 0 { format!("В правую руку взят щит: {} (возврат: +{} кр.).", s.stats().0, r) } else { format!("В правую руку взят щит: {} ({}).", s.stats().0, player.hero_gear.summary()) });
            }
            ShopAction::BuyRoverWeapon(w) => {
                let r = player.rover_gear.weapon.map(|o| o.stats().2).unwrap_or(0);
                player.ship.credits = player.ship.credits - cost + r;
                player.rover_gear.weapon = Some(w);
                log.push(if r > 0 { format!("На вездеход установлено: {} (возврат: +{} кр.).", w.stats().0, r) } else { format!("На вездеход установлено: {}.", w.stats().0) });
            }
            ShopAction::BuyRoverShield(s) => {
                let r = player.rover_gear.shield.map(|o| o.stats().2).unwrap_or(0);
                player.ship.credits = player.ship.credits - cost + r;
                player.rover_gear.shield = Some(s);
                log.push(if r > 0 { format!("На вездеход установлен щит: {} (возврат: +{} кр.).", s.stats().0, r) } else { format!("На вездеход установлен щит: {}.", s.stats().0) });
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
                player.ship.rover_charge = player.ship.rover_max_charge;
                log.push("Космопорт колонии: корабль, бак и вездеход восстановлены на 100%.".to_string());
            }
            ShopAction::UpgradeRoverBattery200 => {
                if player.ship.rover_max_charge >= 200 {
                    log.push("Батарея вездехода уже улучшена до 200%.".to_string());
                } else if player.ship.ore_tons < 3 || player.ship.scrap_tons < 3 {
                    log.push("Для сборки батареи 200% нужно минимум 3 т редкой руды и 3 т лома в трюме!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.ship.ore_tons -= 3;
                    player.ship.scrap_tons -= 3;
                    player.ship.rover_max_charge = 200;
                    player.ship.rover_charge = 200;
                    log.push("КОЛОНИЯ: Установлен термоядерный блок вездехода! Максимальный заряд теперь 200%.".to_string());
                }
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
                if player.hero.installed_augs.len() >= 3 {
                    log.push("Все 3 слота модификаций заняты! Сначала очистите слоты.".to_string());
                } else if player.hero.reaction >= 15 {
                    log.push("Реакция уже достигла предела (15)!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.hero.aug_mode = AugMode::Implants;
                    player.hero.installed_augs.push("REA".to_string());
                    player.hero.reaction = (player.hero.reaction + 2).min(15);
                    log.push(format!("Установлен нейро-ускоритель (+2 Реакция). Слоты: {}/3.", player.hero.installed_augs.len()));
                }
            }
            ShopAction::MedImplantStr => {
                if player.hero.installed_augs.len() >= 3 {
                    log.push("Все 3 слота модификаций заняты! Сначала очистите слоты.".to_string());
                } else if player.hero.strength >= 15 {
                    log.push("Сила уже достигла предела (15)!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.hero.aug_mode = AugMode::Implants;
                    player.hero.installed_augs.push("STR".to_string());
                    player.hero.strength = (player.hero.strength + 2).min(15);
                    log.push(format!("Установлен титановый каркас (+2 Сила). Слоты: {}/3.", player.hero.installed_augs.len()));
                }
            }
            ShopAction::MedRemove | ShopAction::PsiRemove => {
                if player.hero.aug_mode != AugMode::None {
                    if !self.is_own_colony { player.ship.credits -= cost; }
                    for tag in &player.hero.installed_augs {
                        match tag.as_str() {
                            "REA" => player.hero.reaction = (player.hero.reaction - 2).max(1),
                            "STR" => player.hero.strength = (player.hero.strength - 2).max(1),
                            "PSI" => player.hero.psi = (player.hero.psi - 2).max(1),
                            "END" => player.hero.endurance = (player.hero.endurance - 2).max(1),
                            _ => {}
                        }
                    }
                    player.hero.aug_mode = AugMode::None;
                    player.hero.installed_augs.clear();
                    log.push("Слоты модификаций тела очищены, бонусы сброшены.".to_string());
                }
            }
            ShopAction::PsiVoid => {
                if player.hero.installed_augs.len() >= 3 {
                    log.push("Все 3 слота модификаций заняты! Сначала очистите слоты.".to_string());
                } else if player.hero.psi >= 15 {
                    log.push("Пси уже достигло предела (15)!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.hero.aug_mode = AugMode::PsiCrystals;
                    player.hero.installed_augs.push("PSI".to_string());
                    player.hero.psi = (player.hero.psi + 2).min(15);
                    log.push(format!("Вживлен Кристалл Пустоты (+2 Пси). Слоты: {}/3.", player.hero.installed_augs.len()));
                }
            }
            ShopAction::PsiFlow => {
                if player.hero.installed_augs.len() >= 3 {
                    log.push("Все 3 слота модификаций заняты! Сначала очистите слоты.".to_string());
                } else if player.hero.endurance >= 15 {
                    log.push("Выносливость уже достигла предела (15)!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.hero.aug_mode = AugMode::PsiCrystals;
                    player.hero.installed_augs.push("END".to_string());
                    player.hero.endurance = (player.hero.endurance + 2).min(15);
                    log.push(format!("Вживлен Кристалл Потока (+2 Выносливость). Слоты: {}/3.", player.hero.installed_augs.len()));
                }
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
                if player.hero.stim_uses >= 2 {
                    log.push("Организм выработал иммунитет к стимуляторам (макс. 2 за игру)!".to_string());
                } else if player.hero.reaction >= 15 {
                    log.push("Реакция уже достигла предела (15)!".to_string());
                } else {
                    player.ship.credits -= cost;
                    player.hero.stim_uses += 1;
                    player.hero.reaction = (player.hero.reaction + 1).min(15);
                    log.push(format!("Введен нелегальный стимулятор (+1 Реакция, {}/2).", player.hero.stim_uses));
                }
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


