use crossterm::style::Color;
use crate::canvas::Canvas;
use crate::player::{AugMode, PlayerState};
use crate::sound::beep;
use crate::world::SeedRng;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ru,
    En,
}

impl Lang {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ru => "Русский",
            Self::En => "English",
        }
    }
    pub fn toggle(self) -> Self {
        match self {
            Self::Ru => Self::En,
            Self::En => Self::Ru,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoryScenario {
    EchoProtocol, // Сюжет 1: Протокол: Эхо (Амнезия и Древний ИИ)
    EventHorizon, // Сюжет 2: Горизонт Событий (Черная дыра и Культ Бездны)
}

impl StoryScenario {
    pub fn name(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::EchoProtocol, Lang::Ru) => "Протокол: Эхо",
            (Self::EchoProtocol, Lang::En) => "Protocol: Echo",
            (Self::EventHorizon, Lang::Ru) => "Горизонт Событий",
            (Self::EventHorizon, Lang::En) => "Event Horizon",
        }
    }
    pub fn toggle(self) -> Self {
        match self {
            Self::EchoProtocol => Self::EventHorizon,
            Self::EventHorizon => Self::EchoProtocol,
        }
    }
}

#[derive(Clone, Copy)]
pub struct GameOptions {
    pub sound_enabled: bool,
    pub hyper_events: bool,
    pub scenario: StoryScenario,
    pub lang: Lang,
    pub max_level: u8,
}

impl GameOptions {
    fn config_path() -> Option<std::path::PathBuf> {
        std::env::var("HOME").ok().map(|h| {
            std::path::PathBuf::from(h).join(".config").join("stargrep").join("settings.conf")
        })
    }

    pub fn new() -> Self {
        let mut opts = Self {
            sound_enabled: true,
            hyper_events: true,
            scenario: StoryScenario::EchoProtocol,
            lang: Lang::Ru,
            max_level: 10,
        };
        if let Some(path) = Self::config_path() {
            if let Ok(text) = std::fs::read_to_string(path) {
                for line in text.lines() {
                    if let Some((k, v)) = line.split_once('=') {
                        match k.trim() {
                            "sound" => opts.sound_enabled = v.trim() == "1",
                            "hyper" => opts.hyper_events = v.trim() == "1",
                            "scenario" => {
                                opts.scenario = if v.trim() == "horizon" {
                                    StoryScenario::EventHorizon
                                } else {
                                    StoryScenario::EchoProtocol
                                };
                            }
                            "lang" => {
                                opts.lang = if v.trim() == "en" { Lang::En } else { Lang::Ru };
                            }
                            "max_level" => {
                                if let Ok(lvl) = v.trim().parse::<u8>() {
                                    opts.max_level = lvl.clamp(10, 30);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        opts
    }

    pub fn save(&self) {
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let sc = match self.scenario {
                StoryScenario::EventHorizon => "horizon",
                StoryScenario::EchoProtocol => "echo",
            };
            let lg = match self.lang {
                Lang::En => "en",
                Lang::Ru => "ru",
            };
            let data = format!(
                "sound={}\nhyper={}\nscenario={}\nlang={}\nmax_level={}\n",
                if self.sound_enabled { 1 } else { 0 },
                if self.hyper_events { 1 } else { 0 },
                sc,
                lg,
                self.max_level
            );
            let _ = std::fs::write(path, data);
        }
    }
}

pub fn tr_log(msg: &str, lang: Lang) -> String {
    if lang == Lang::Ru {
        return msg.to_string();
    }
    let exact = [
        ("Корпус корабля уже полностью исправен!", "Ship hull is already at full integrity!"),
        ("Топливный бак уже полон!", "Fuel tank is already full!"),
        ("Аккумулятор вездехода уже заряжен на 100%!", "Rover battery is already charged to 100%!"),
        ("ГИПЕР-СОБЫТИЕ: Пси-кристаллы заранее предупредили о гравитационном вихре — урон предотвращён (+25 XP)!", "HYPER-EVENT: Psi-crystals warned of a gravity vortex — damage prevented (+25 XP)!"),
        ("ГИПЕР-СОБЫТИЕ: Из вихря выбросило контейнер с редкой рудой (+1 т руды в трюм).", "HYPER-EVENT: A rare ore pod emerged from the rift (+1t ore in cargo)."),
        ("ГИПЕР-СОБЫТИЕ: Подобран обломок древнего зонда (+1 т лома в трюм).", "HYPER-EVENT: Recovered debris from an ancient probe (+1t scrap in cargo)."),
        ("ГИПЕР-ЗАСАДА: Пираты пытались выдернуть корабль из прыжка, но ваша Реакция спасла от боя (+30 XP)!", "HYPER-AMBUSH: Pirates tried to pull you out of hyperspace, but your Reaction saved you (+30 XP)!"),
        ("ГИПЕР-ЗАСАДА: Пиратский перехватчик выдернул ваш корабль из гиперкоридора! К бою!", "HYPER-AMBUSH: A pirate interceptor pulled your ship out of hyperspace! Battle stations!"),
        ("СИГНАЛ ГОРИЗОНТА: Грави-датчики зафиксировали мощный выброс из центра сектора.", "HORIZON SIGNAL: Gravity sensors detected a massive surge from the sector core."),
        ("ПЕРЕХВАТ КУЛЬТА: Шифрованная передача фанатиков: «Горизонт поглотит всех неверных...».", "CULT INTERCEPT: Encrypted fanatic broadcast: «The Horizon shall consume all unbelievers...»"),
        ("АНОМАЛИЯ: В подпространстве мелькнули обломки пропавшей научной экспедиции.", "ANOMALY: Wreckage of a missing science expedition flashed past in subspace."),
        ("ГИПЕР-СОБЫТИЕ: Подобран зашифрованный чёрный ящик (+1 т ценного лома в трюм).", "HYPER-EVENT: Recovered an encrypted black box (+1t valuable scrap in cargo)."),
        ("ГИПЕР-СОБЫТИЕ: Снят фрагмент телеметрии чёрного ящика (+15 XP).", "HYPER-EVENT: Extracted black box telemetry fragment (+15 XP)."),
        ("ГИПЕР-СОБЫТИЕ: Щиты корабля отразили рой микрометеоритов без потерь (+20 XP)!", "HYPER-EVENT: Ship shields deflected a micrometeorite swarm without damage (+20 XP)!"),
        ("Вернитесь к кораблю для взлета.", "Return to your ship to launch."),
        ("Вернитесь к кораблю для взлёта.", "Return to your ship to launch."),
        ("Батарея вездехода на нуле! Аварийный возврат на корабль.", "Rover battery at zero! Emergency return to ship."),
        ("В древних руинах пусто — все артефакты уже извлечены.", "The ancient ruins are empty — all artifacts already extracted."),
        ("Аномалия просканирована: обнаружены следы древнего гипер-поля.", "Anomaly scanned: traces of an ancient hyper-field detected."),
        ("Контейнер пуст.", "The crate is empty."),
        ("Вернитесь к кораблю для взлета.", "Return to your ship to launch."),
        ("Вернитесь к кораблю для взлёта.", "Return to your ship to launch."),
        ("Выйдите из здания [Q], дойдите до Космопорта и нажмите [E].", "Exit building [Q], walk to Spaceport and press [E]."),
        ("Для взлета подойдите к зданию Космопорта (CYAN).", "Walk to the Spaceport building (CYAN) to launch."),
        ("Заряд батареи вездехода на нуле! Аварийная эвакуация на корабль.", "Rover battery depleted! Emergency evacuation to ship."),
        ("Вездеход слишком далеко от корабля — доедьте до маркера [S]!", "Rover too far from ship — drive to marker [S]!"),
        ("В древних руинах пусто — артефакты уже извлечены.", "Ancient ruins are empty — artifacts already extracted."),
        ("Древние руины: обнаружены следы гипер-аномалии, но ядро пусто.", "Ancient ruins: hyper-anomaly traces found, but core is empty."),
        ("Гео-инкубатор Роя можно активировать [T] только на безжизненной планете!", "Swarm Geo-Incubator [T] can only be used on a barren planet!"),
        ("Пси-маяк Бездны активируется [T] только в открытом космосе!", "Void Psi-Beacon [T] can only be activated in open space!"),
        ("На орбите этой планеты нет активных целей.", "No active targets in this planet's orbit."),
        ("Здесь нет подходящего объекта для взаимодействия.", "Nothing to interact with here."),
        ("Маяк бедствия пуст — черный ящик уже извлечен.", "Distress beacon is empty — black box already recovered."),
        ("У вас нет активных контрактов на поиск маяка здесь.", "No active beacon search contracts for this system."),
        ("Рядом нет ресурсов или целей контракта.", "No resources or contract targets nearby."),
        ("Трюм полон! Освободите место на Бирже.", "Cargo hold is full! Free up space at the Exchange."),
        ("Батарея вездехода разряжена! Вернитесь к кораблю.", "Rover battery depleted! Return to your ship."),
        ("АВАРИЯ: Батарея разряжена! Эвакуация на корабль (-15 HP).", "EMERGENCY: Battery depleted! Evacuated to ship (-15 HP)."),
        ("АВАРИЯ: Батарея разряжена! Эвакуация на корабль (-15 HP)", "EMERGENCY: Battery depleted! Evacuated to ship (-15 HP)"),
        ("АВАРИЯ: Корабль критически поврежден при эвакуации!", "EMERGENCY: Ship critically damaged during evacuation!"),
        ("Вернитесь к кораблю для взлета!", "Return to your ship to launch!"),
        ("Вездеход на борту (заряд 100%). Взлет на орбиту.", "Rover aboard (battery 100%). Launching into orbit."),
        ("У вас уже есть терраформированная планета-колония!", "You already own a terraformed colony planet!"),
        ("Нет устройства терраформирования (награда Инсектоидов при 100 реп.).", "No terraforming device (Insectoid reward at 100 rep)."),
        ("Сначала уничтожьте охранных роботов [R] вокруг контейнера!", "Destroy the guard robots [R] around the crate first!"),
        ("Недостаточно заряда вездехода (нужно 5%)!", "Not enough rover battery charge (need 5%)!"),
        ("Трюм полон! Освободите место, чтобы забрать руду.", "Cargo hold full! Free up space to collect ore."),
        ("Подлетите к обитаемой планете [Зеленая] и нажмите [E] для посадки.", "Fly to an inhabited planet [Green] and press [E] to land."),
        ("Игра успешно сохранена!", "Game saved successfully!"),
        ("Прогресс сохранен в файл stargrep_save.txt.", "Progress saved to stargrep_save.txt."),
        ("Файл сохранения не найден.", "Save file not found."),
        ("Нет Пси-маяка Бездны (награда Псиоников при 100 реп.).", "No Void Psi-Beacon (Psionic reward at 100 rep)."),
        ("Орбита заблокирована! Сначала уничтожьте Крейсер-страж!", "Orbit blocked! Destroy the Guardian Cruiser first!"),
        ("Высадка в Ядро «Колыбели»! Путь преграждает Аватар ИИ!", "Landing in «Cradle» Core! The AI Avatar blocks your path!"),
        ("Ядро «Колыбели» деактивировано. Внутри пусто.", "«Cradle» Core is deactivated. It is empty inside."),
        ("Подлетите ближе к планете для посадки.", "Fly closer to the planet to land."),
        ("СИГНАЛ SOS: В этой системе обнаружен пропавший маяк! Нажмите [E] для подбора.", "SOS SIGNAL: Lost beacon detected in this system! Press [E] to recover."),
        ("Наведите крестик на звезду для гиперпрыжка.", "Move the cursor onto a star to hyperjump."),
        ("Взлет возможен только из Космопорта!", "Launch is only possible from the Spaceport!"),
        ("ДУЭЛЬ РЕПТИЛОИДОВ: Вожак наемников принимает вызов!", "REPTILIAN DUEL: Mercenary warlord accepts your challenge!"),
        ("Подойдите вплотную к зданию и нажмите [E].", "Walk up to a building entrance and press [E]."),
        ("ПРОТОТИП КИБОРГОВ: Обнаружена цель, открываю огонь!", "CYBORG PROTOTYPE: Target acquired, opening fire!"),
        ("ДУЭЛЬ РЕПТИЛОИДОВ: Докажи свою силу в бою!", "REPTILIAN DUEL: Prove your strength in combat!"),
        ("СБОЙНЫЙ ТЕРРАФОРМЕР: Угроза протоколу!", "ROGUE TERRAFORMER: Protocol threat detected!"),
        ("ИСПЫТАНИЕ ПУСТОТЫ: Твой разум будет проверен!", "VOID TRIAL: Your mind will be tested!"),
        ("ПЕРЕХВАТ! Обнаружен носитель 5-го фрагмента памяти!", "INTERCEPT! Carrier of the 5th memory shard detected!"),
        ("ТРЕВОГА! Орбиту Колыбели защищает дредноут Древнего ИИ!", "ALERT! Cradle orbit is guarded by an Ancient AI dreadnought!"),
        ("ЯДРО КОЛЫБЕЛИ: «Ты не остановишь пробуждение, Хранитель...»", "CRADLE CORE: «You cannot stop the awakening, Keeper...»"),
        ("ФИНАЛ: Черная дыра стабилизирована. Сектор спасен.", "FINALE: Black hole stabilized. The sector is saved."),
        ("ПОБЕДА! Черная дыра нейтрализована (+1500 кр., +30 реп.). Открыт свободный полет!", "VICTORY! Black hole neutralized (+1500 cr., +30 rep). Free flight unlocked!"),
        ("ФИНАЛ: Энергия сингулярности впитана в корабль и тело.", "FINALE: Singularity energy absorbed into ship and body."),
        ("ПОБЕДА! Сила сингулярности ваша (+3 статы, +30 HP/бак). Свободный полет!", "VICTORY! Singularity power is yours (+3 stats, +30 HP/Fuel). Free flight!"),
        ("ФИНАЛ: Координаты и технологии проданы синдикатам за 3500 кр.", "FINALE: Coordinates and tech sold to syndicates for 3500 cr."),
        ("ПОБЕДА! Технология продана (+3500 кр.). Вся галактика открыта для фриплея!", "VICTORY! Technology sold (+3500 cr.). Galaxy open for free play!"),
        ("ФИНАЛ: Ядро Древнего ИИ уничтожено. Галактика спасена.", "FINALE: Ancient AI Core destroyed. The galaxy is saved."),
        ("ПОБЕДА! Ядро уничтожено (+1000 кр., +25 репутации). Открыт свободный полет!", "VICTORY! Core destroyed (+1000 cr., +25 reputation). Free flight unlocked!"),
        ("ФИНАЛ: Код Древнего ИИ подчинен вашей воле.", "FINALE: Ancient AI code bent to your will."),
        ("ПОБЕДА! Управление перехвачено (+2 ко всем статам, +500 кр.). Свободный полет!", "VICTORY! Control seized (+2 all stats, +500 cr.). Free flight!"),
        ("ФИНАЛ: Архивы технологий проданы за баснословную сумму.", "FINALE: Tech archives sold for an astronomical sum."),
        ("ПОБЕДА! Чертежи проданы (+2000 кр.). Вся галактика открыта для фриплея!", "VICTORY! Blueprints sold (+2000 cr.). Galaxy open for free play!"),
        ("СЮЖЕТ: Грави-зонд установлен! Отвезите замеры в Научный центр!", "STORY: Gravity probe placed! Deliver readings to the Science Center!"),
        ("Мятежный крейсер-прототип «Титан»", "Rogue Prototype Cruiser «Titan»"),
        ("Вожак наемников-предателей", "Traitor Mercenary Warlord"),
        ("Тяжелый робот-терраформер", "Heavy Terraformer Robot"),
        ("Фантом Пустоты (Испытание Псиоников)", "Void Phantom (Psionic Trial)"),
        ("Ковчег-хранитель Культа Бездны", "Void Cult Keeper Ark"),
        ("Флагман-охотник Древнего ИИ (Носитель 5-го ключа)", "Ancient AI Hunter Flagship (5th Key Carrier)"),
        ("Дредноут Культа «Пожиратель» (Горизонт-0)", "Void Cult Dreadnought «Devourer» (Horizon-0)"),
        ("Крейсер-страж «Левиафан» (Орбита Колыбели)", "Guardian Cruiser «Leviathan» (Cradle Orbit)"),
        ("Верховный Пророк Культа Бездны", "High Prophet of the Void Cult"),
        ("Аватар Архитектора Древнего ИИ", "Architect Avatar of the Ancient AI"),
        ("АКТ III: Все 5 фрагментов собраны! Открыта система 'Колыбель'!", "ACT III: All 5 shards collected! System 'Cradle' unlocked!"),
        ("РУИНЫ: Найдены древние артефакты (+150 кр.).", "RUINS: Ancient artifacts recovered (+150 cr.)."),
        ("РОБОТ-ТЕРРАФОРМЕР (Задание Инсектоидов) атакует!", "TERRAFORMER ROBOT (Insectoid Trial) is attacking!"),
        ("СБОЙНЫЙ РОБОТ атакует вездеход!", "ROGUE ROBOT is attacking the rover!"),
        ("Корпус корабля уже усилен до максимума (200 HP)!", "Ship hull is already at maximum capacity (200 HP)!"),
        ("Топливный бак уже расширен до максимума (200 ед.)!", "Fuel tank is already at maximum capacity (200 units)!"),
        ("Все 3 слота модификаций заняты! Сначала очистите слоты.", "All 3 augmentation slots are full! Clear slots first."),
        ("Реакция уже достигла предела (15)!", "Reaction has already reached the cap (15)!"),
        ("Сила уже достигла предела (15)!", "Strength has already reached the cap (15)!"),
        ("Пси уже достигло предела (15)!", "Psi has already reached the cap (15)!"),
        ("Выносливость уже достигла предела (15)!", "Endurance has already reached the cap (15)!"),
        ("Слоты модификаций тела очищены, бонусы сброшены.", "Body augmentation slots cleared, bonuses reset."),
        ("Организм выработал иммунитет к стимуляторам (макс. 2 за игру)!", "Body developed immunity to stimulators (max 2 per game)!"),
        ("Установлено уникальное орудие «Сингулярность» — замена невозможна!", "Unique «Singularity» cannon equipped — cannot be replaced!"),
        ("Установлен уникальный щит «Эгида Терры» — замена невозможна!", "Unique «Terra Aegis» shield equipped — cannot be replaced!"),
        ("Надета уникальная броня «Чешуя Древнего Ящера» — замена невозможна!", "Unique «Ancient Wyrm Scale» armor equipped — cannot be replaced!"),
        ("Вы уклонились от ответной атаки!", "You evaded the counter-attack!"),
        ("Промах! Противник уклонился от выстрела.", "Miss! Enemy evaded your shot."),
        ("Промах! Враг ушел с линии огня.", "Miss! Enemy evaded your fire."),
        ("Противник промахнулся!", "Enemy missed!"),
        ("Ракет нет — выполнен защитный маневр.", "Out of missiles — performed evasive maneuver."),
        ("Выполнен противозенитный маневр.", "Performed evasive maneuver."),
        ("Вы укрылись за щитом и заняли оборону.", "You raised your shield and took cover."),
        ("Недостаточно заряда батареи для форсажа!", "Not enough battery charge to overcharge!"),
        ("В спецзадании расы отступление невозможно!", "Retreat is impossible during a faction trial!"),
        ("Вам удалось выйти из боя!", "You escaped from combat!"),
        ("Отступление сорвано! Враг блокирует отход.", "Retreat blocked! Enemy cut off your escape."),
        ("Взлет с космодрома на орбиту.", "Launched from spaceport into orbit."),
        ("Запуск двигателей. Взлет на орбиту...", "Engines ignited. Launching into orbit..."),
        ("Запуск двигателей. Взлёт на орбиту...", "Engines ignited. Launching into orbit..."),
        ("Взлёт с космодрома на орбиту.", "Launched from spaceport into orbit."),
        ("Энергошина корабля: заряд вездехода 100%.", "Ship power bus: rover charged to 100%."),
        ("СЮЖЕТ: В обломках найден процессор Древнего ИИ!", "STORY: Ancient AI processor recovered from wreckage!"),
        ("В трюм собран 1 т ценного лома (можно продать на Бирже).", "Recovered 1t of valuable scrap into hold (sell at Exchange)."),
        ("БОЕВОЙ АНАЛИЗ: Обломки принадлежат Древнему ИИ!", "COMBAT ANALYSIS: Wreckage belongs to Ancient AI!"),
        ("Список предложений обновлен.", "Offer list refreshed."),
        ("Техники залатали пробоины обшивки (+35 HP).", "Technicians patched hull breaches (+35 HP)."),
        ("СЮЖЕТ: Реактор корабля стабилизирован! (Шаг 1/3 Акта I выполнен)", "STORY: Ship reactor stabilized! (Act I Step 1/3 complete)"),
        ("Топливные баки заправлены (+50 ед.).", "Fuel tanks refueled (+50 units)."),
        ("Аккумулятор вездехода заряжен на 100%.", "Rover battery charged to 100%."),
        ("Установлены бронеплиты (+20 макс. корпуса).", "Armor plating installed (+20 max hull)."),
        ("Установлен дополнительный топливный бак (+25 ед.).", "Auxiliary fuel tank installed (+25 units)."),
        ("Грузовой отсек уже расширен до максимума (50 т)!", "Cargo bay already at maximum capacity (50t)!"),
        ("Ракетный отсек полон (максимум 3 одинаковые ракеты)!", "Missile bay is full (max 3 identical missiles)!"),
        ("Лимит контрактов исчерпан (максимум 4 активных)!", "Contract limit reached (max 4 active)!"),
        ("Личный Дворец: здоровье полностью восстановлено (100% HP).", "Personal Palace: health fully restored (100% HP)."),
        ("Космопорт колонии: корабль, бак и вездеход восстановлены на 100%.", "Colony spaceport: ship, fuel, and rover restored to 100%."),
        ("Записаны слухи о неопознанных кораблях.", "Recorded rumors about unidentified vessels."),
        ("В трюме нет редкой руды! Добывайте её вездеходом на мертвых планетах.", "No rare ore in hold! Mine it with the rover on barren planets."),
        ("В трюме нет лома! Собирайте его после побед в космосе и над роботами.", "No scrap in hold! Collect it after defeating ships and robots."),
        ("Банк выдал кредит +300 кр. К возврату: 375 кр. (процент капает при прыжках!).", "Bank issued +300 cr. loan. Repay: 375 cr. (interest accrues on jumps!)."),
        ("Кредит полностью погашен! Кредитная история чиста.", "Loan fully repaid! Credit history is clean."),
        ("Использован ремкомплект (+20 HP корпуса).", "Used repair kit (+20 hull HP)."),
        ("Скан мозга: память стерта принудительно защитным протоколом!", "Brain scan: memory forcibly wiped by defense protocol!"),
        ("СЮЖЕТ: Память стерта аварийным протоколом! (Шаг 2/3 Акта I выполнен)", "STORY: Memory wiped by emergency protocol! (Act I Step 2/3 complete)"),
        ("Повторное сканирование не выявило новых данных.", "Repeat scan revealed no new data."),
        ("Установлен нейро-ускоритель (+2 Реакция).", "Installed neuro-booster (+2 Reaction)."),
        ("Установлен титановый каркас (+2 Сила).", "Installed titanium frame (+2 Strength)."),
        ("Слоты модификаций тела очищены.", "Body augmentation slots cleared."),
        ("Вживлен Кристалл Пустоты (+2 Пси).", "Attuned Void Crystal (+2 Psi)."),
        ("Вживлен Кристалл Потока (+2 Выносливость).", "Attuned Flow Crystal (+2 Endurance)."),
        ("Отдых в отеле: здоровье восстановлено до 100%.", "Hotel rest: health restored to 100%."),
        ("Недостаточно кредитов!", "Not enough credits!"),
        ("Недостаточно топлива для прыжка!", "Not enough fuel for jump!"),
        ("Трюм заполнен!", "Cargo hold is full!"),
        ("Батарея вездехода разряжена! Вернитесь на корабль.", "Rover battery depleted! Return to ship."),
        ("Сначала почините корпус (>=60%) и пройдите нейросканирование в Медблоке/Пси-зале!", "First repair hull (>=60%) and complete neural scan at Medbay/Psi-Hall!"),
        ("ОТКРЫТИЕ: Нападавшие — Древний ИИ! Ключ разбит на 5 фрагментов.", "DISCOVERY: Attackers are Ancient AI! Key split into 5 shards."),
        ("АКТ I ЗАВЕРШЕН! Угроза Культа Бездны раскрыта. См. 5 компонентов в [2] Сюжет!", "ACT I COMPLETE! Void Cult threat exposed. See 5 components in [2] Story!"),
        ("АКТ I ЗАВЕРШЕН! Раскрыт Древний ИИ. См. 5 целей во вкладке [2] Сюжет!", "ACT I COMPLETE! Ancient AI exposed. See 5 targets in [2] Story!"),
        ("Архив Киборгов: получен 2-й фрагмент памяти.", "Cyborg Archive: 2nd memory shard recovered."),
        ("Капсула требует резонанса Пси-кристалла или взлома Кибер-имплантом!", "Capsule requires Psi-Crystal resonance or Cyber-Implant hack!"),
        ("Храм Псиоников: капсула вскрыта, получен 4-й фрагмент!", "Psionic Sanctum: capsule opened, 4th shard recovered!"),
        ("Сканирование завершено. Посторонних кодов не обнаружено.", "Diagnostics complete. No foreign code detected."),
        ("АКТ III: Все 5 фрагментов собраны! На карте открыта система 'Колыбель'!", "ACT III: All 5 shards collected! System 'Cradle' unlocked on map!"),
        ("Введен нелегальный стимулятор (+1 Реакция).", "Injected illegal stimulator (+1 Reaction)."),
        ("Черный рынок: перехвачен 3-й фрагмент памяти!", "Black Market: 3rd memory shard intercepted!"),
        ("Сектор Инсектоидов: из обломков флагмана извлечен 5-й фрагмент!", "Insectoid Sector: 5th shard extracted from flagship wreckage!"),
        ("Орбитальная оборона Колыбели прорвана! Теперь можно высадиться на станцию [E].", "Cradle orbital defense breached! You may now land on the station [E]."),
        ("Аватар Архитектора повержен! Путь к главному терминалу Ядра открыт.", "Architect Avatar defeated! Path to the Core Terminal is open."),
        ("Эскадра разбита! Заберите щит «Эгида Терры» в Администрации Людей!", "Squadron defeated! Claim «Terra Aegis» shield at Human Admin!"),
        ("ЗАДАНИЕ КИБОРГОВ: Крейсер уничтожен! Заберите пушку «Сингулярность» в Администрации!", "CYBORG TRIAL: Cruiser destroyed! Claim «Singularity» cannon at Admin!"),
        ("ЗАДАНИЕ РЕПТИЛОИДОВ: Вожак повержен! Заберите «Чешую Ящера» в Администрации!", "REPTILIAN TRIAL: Warlord defeated! Claim «Wyrm Scale» at Admin!"),
        ("Планета зачищена! Заберите Гео-инкубатор в Администрации Инсектоидов!", "Planet cleared! Claim Geo-Incubator at Insectoid Admin!"),
        ("ЗАДАНИЕ ПСИОНИКОВ: Испытание пройдено! Заберите «Пси-маяк» в Администрации!", "PSIONIC TRIAL: Trial passed! Claim «Psi-Beacon» at Admin!"),
        ("КАТАСТРОФА: Корабль подбит! Спасательная капсула доставила вас в док.", "DISASTER: Ship disabled! Escape pod delivered you to dock."),
        ("Чешуя Древнего Ящера восстановила +5 HP.", "Ancient Wyrm Scale regenerated +5 HP."),
        ("ВЫ РАНЕНЫ: Меддроны эвакуировали вас в Космопорт (-40 кр.).", "WOUNDED: Med-drones evacuated you to Spaceport (-40 cr.)."),
        ("АВАРИЯ: Вездеход подбит! Эвакуация на корабль (-15 HP).", "ACCIDENT: Rover disabled! Evacuated to ship (-15 HP)."),
        ("ПРИЗ ЛЮДЕЙ: Щит «Эгида Терры» (25% поглощения урона)!", "HUMAN REWARD: «Terra Aegis» Shield (25% damage absorption)!"),
        ("ПРИЗ КИБОРГОВ: Орудие «Сингулярность» (60 урона)!", "CYBORG REWARD: «Singularity» Cannon (60 damage)!"),
        ("ПРИЗ РЕПТИЛОИДОВ: Броня «Чешуя Древнего Ящера» (+16 защ., +5 HP/ход)!", "REPTILIAN REWARD: «Ancient Wyrm Scale» Armor (+16 def, +5 HP/turn)!"),
        ("ПРИЗ ИНСЕКТОИДОВ: Гео-инкубатор Роя! Нажмите [T] на безжизненной планете!", "INSECTOID REWARD: Swarm Geo-Incubator! Press [T] on a barren planet!"),
        ("ПРИЗ ПСИОНИКОВ: «Пси-маяк Бездны»! Нажмите [T] в космосе для телепорта!", "PSIONIC REWARD: «Void Psi-Beacon»! Press [T] in space to teleport!"),
    ];
    for (ru, en) in exact {
        if msg == ru { return en.to_string(); }
    }
    let mut s = msg.to_string();
    let prefixes = [
        ("Добыты кристаллы (+", "Mined fuel crystals (+"),
        ("Добыта редкая руда (+", "Mined rare ore (+"),
        ("Найден контейнер с ломом (+", "Found scrap crate (+"),
        ("Контейнер с кредитами (+", "Found credit crate (+"),
        ("В трюм собран ", "Recovered into hold: "),
        ("Пси-маяк Бездны: телепортация в ", "Void Psi-Beacon: teleported to "),
        ("Гео-инкубатор Роя: планета ", "Swarm Geo-Incubator: planet "),
        ("Маяк бедствия расшифрован!", "Distress beacon decrypted!"),
        ("Высадка на поверхность ", "Landing on surface of "),
        ("Подлет к орбите ", "Approaching orbit of "),
        ("Галактика сгенерирована (зерно: ", "Galaxy generated (seed: "),
        ("Игра загружена (зерно: ", "Game loaded (seed: "),
        ("Пси-маяк перезаряжается! Осталось ", "Psi-Beacon recharging! Remaining: "),
        ("ПСИ-ТЕЛЕПОРТ: Мгновенный перенос в систему ", "PSI-TELEPORT: Instant jump to system "),
        ("МАЯК SOS ПОДОБРАН! Контракт выполнен (+", "SOS BEACON RECOVERED! Contract complete (+"),
        ("Посадка в Космопорт вашей колонии ", "Landed at Spaceport of your colony "),
        ("ГРУЗ СДАН в Космопорту ", "CARGO DELIVERED at Spaceport "),
        ("ЦЕЛЬ ОБНАРУЖЕНА! Бой за контракт ", "TARGET LOCATED! Combat for contract "),
        ("stargrep: найдена система ", "stargrep: found system "),
        ("stargrep: совпадений для ", "stargrep: no matches for "),
        ("Банк начислил проценты по кредиту (+5 кр., долг: ", "Bank accrued loan interest (+5 cr., debt: "),
        ("Недостаточно топлива! Нужно ", "Not enough fuel! Need "),
        ("ТЕРРАФОРМИРОВАНИЕ ЗАВЕРШЕНО! Планета ", "TERRAFORMING COMPLETE! Planet "),
        ("Ошибка записи: ", "Save write error: "),
        ("ЭСКАДРА ПИРАТОВ: В бой вступает корабль ", "PIRATE SQUADRON: Engaging vessel "),
        ("Пиратский фрегат эскадры ", "Squadron Pirate Frigate "),
        ("Люди (100 реп.): ", "Humans (100 rep): "),
        ("Киборги (100 реп.): ", "Cyborgs (100 rep): "),
        ("Рептилоиды (100 реп.): ", "Reptilians (100 rep): "),
        ("Инсектоиды (100 реп.): ", "Insectoids (100 rep): "),
        ("Псионики (100 реп.): ", "Psionics (100 rep): "),
        ("РУИНЫ: Найден 1-й фрагмент памяти!", "RUINS: 1st memory shard recovered!"),
        ("Установлены бронеплиты (+20 HP). Макс. корпус: ", "Armor plating installed (+20 HP). Max hull: "),
        ("Установлен дополнительный бак (+25 ед.). Макс. топливо: ", "Auxiliary fuel tank installed (+25 units). Max fuel: "),
        ("Установлен нейро-ускоритель (+2 Реакция). Слоты: ", "Installed neuro-booster (+2 Reaction). Slots: "),
        ("Установлен титановый каркас (+2 Сила). Слоты: ", "Installed titanium frame (+2 Strength). Slots: "),
        ("Вживлен Кристалл Пустоты (+2 Пси). Слоты: ", "Attuned Void Crystal (+2 Psi). Slots: "),
        ("Вживлен Кристалл Потока (+2 Выносливость). Слоты: ", "Attuned Flow Crystal (+2 Endurance). Slots: "),
        ("Введен нелегальный стимулятор (+1 Реакция, ", "Injected illegal stimulator (+1 Reaction, "),
        ("ПОБЕДА!", "VICTORY!"), ("ТРЕВОГА!", "ALERT!"), ("ЗАСАДА!", "AMBUSH!"), ("КОНТАКТ!", "CONTACT!"),
        ("СЮЖЕТ:", "STORY:"), ("КОНТРАКТ:", "CONTRACT:"), ("КОНТРАКТ ВЫПОЛНЕН:", "CONTRACT COMPLETE:"),
        ("ГИПЕР-СОБЫТИЕ:", "HYPER-EVENT:"), ("ПРИНЯТО СПЕЦЗАДАНИЕ:", "FACTION TRIAL ACCEPTED:"),
        ("ЗАДАНИЕ ЛЮДЕЙ:", "HUMAN TRIAL:"), ("ЗАДАНИЕ ИНСЕКТОИДОВ:", "INSECTOID TRIAL:"),
        ("Посадка в Космопорт планеты ", "Landed at Spaceport of "), ("Высадка вездехода на планету ", "Deploying rover onto "),
        ("Гиперпрыжок в систему ", "Hyperjump to system "), ("Добыто топливо: +", "Mined fuel: +"),
        ("Добыта руда: +", "Mined ore: +"), ("Найден лом: +", "Recovered scrap: +"), ("Найдены кредиты: +", "Found credits: +"),
        ("КРИТИЧЕСКОЕ ПОПАДАНИЕ! Урон: ", "CRITICAL HIT! Damage: "), ("ПУСК РАКЕТЫ! ", "MISSILE LAUNCH! "),
        ("ПСИ-ИМПУЛЬС! ", "PSI-PULSE! "), ("ФОРСАЖ ОРУДИЯ! ", "OVERCHARGE! "), ("Вы нанесли ", "You dealt "),
        ("Попадание по кораблю! Получено ", "Ship hit! Took "), ("Вы ранены! Получено ", "You are hit! Took "),
        ("Вы ранены (-", "You are wounded (-"), ("Удар по вездеходу!", "Rover hit!"),
        ("Недостаточно кредитов! Нужно ", "Not enough credits! Need "), ("Грузовой отсек расширен (+5 т). Вместимость: ", "Cargo bay expanded (+5t). Capacity: "),
        ("На корабль установлено: ", "Installed on ship: "),("Установлено: ", "Installed: "),("Установлен щит: ", "Installed shield: "),("Экипировано: ", "Equipped: "),("В правую руку взят щит: ", "Equipped shield in right hand: "), ("На корабль установлен щит: ", "Installed ship shield: "),
        ("Загружена ", "Loaded "), ("Экипировано оружие: ", "Equipped weapon: "), ("Надет скафандр: ", "Equipped suit: "),
        ("В руку взят щит: ", "Equipped shield: "), ("На вездеход установлено: ", "Installed on rover: "),
        ("На вездеход установлен щит: ", "Installed rover shield: "), ("Не хватает места в трюме! Нужно ", "Not enough cargo space! Need "),
        ("Принят контракт: ", "Accepted contract: "), ("Контракт ", "Contract "),
        ("На планете высажена роща деревьев (+15 ♣)! Всего доп. рощ: ", "Tree grove planted (+15 ♣)! Total groves: "),
        ("Задание активно! Направляйтесь в систему ", "Trial active! Head to system "),
        ("Продано ", "Sold "), ("Внесен платеж ", "Payment made: "), ("Репутация у расы [", "Reputation with ["),
    ];
    for (ru, en) in prefixes { if s.starts_with(ru) { s = s.replacen(ru, en, 1); } }
    s = s.replace(" ед. урона.", " damage.").replace(" урона (щит -", " damage (shield -").replace(" урона (броня -", " damage (armor -")
        .replace(" заряда, щит -", " battery, shield -").replace(" уничтожен (+", " destroyed (+").replace(" кр.).", " cr.).")
        .replace(" кр.", " cr.").replace(" топлива).", " fuel).").replace(" топлива!", " fuel!").replace(" т руды!", "t of ore!").replace(" т лома!", "t of scrap!").replace(" т в трюм). Продайте на Бирже!", "t into hold). Sell at the Exchange!").replace(" в трюм). Продайте на Бирже!", " into hold). Sell at the Exchange!").replace(" (Заряд: ", " (Battery: ").replace(" Заряд ", " Battery ").replace(" Заряд: ", " Battery: ").replace(" шт.).", " pcs).")
        .replace(" т.", "t.").replace(" т)", "t)").replace(" (свободно ", " (free ").replace(" (занято ", " (used ")
        .replace(" расторгнут. Уплачен штраф ", " cancelled. Penalty paid: ").replace(" (-5 репутации).", " (-5 rep).")
        .replace(" т руды по ", "t of ore at ").replace(" т космического лома по ", "t of space scrap at ")
        .replace(". Остаток долга: ", ". Remaining debt: ").replace("] выросла на +10.", "] increased by +10.")
        .replace("Получен 2-й фрагмент памяти!", "2nd memory shard recovered!").replace("Получен 4-й фрагмент памяти!", "4th memory shard recovered!")
        .replace("Добыт 5-й фрагмент памяти!", "5th memory shard recovered!").replace("3-й фрагмент захвачен ", "3rd shard captured ")
        .replace("! Наемники атакуют!", "! Mercenaries attacking!").replace("Уничтожен пират эскадры ", "Squadron pirate destroyed ")
        .replace("Уничтожен робот ", "Robot destroyed ").replace("броня поглотила ", "armor absorbed ").replace(" (возврат за старое: +", " (trade-in: +").replace(" (возврат за старый: +", " (trade-in: +").replace(" (возврат за замену: +", " (trade-in: +").replace(" (возврат: +", " (trade-in: +")
        .replace(" (без расхода топлива)!", " (no fuel consumed)!")
        .replace(" ходов.", " turns.")
        .replace(" при победе)!", " on victory)!")
        .replace(" не найдено.", " found.")
        .replace(" теперь ваша столица!", " is now your capital!")
        .replace(" ед.", " units.")
        .replace(" ход: ", " turn: ")
        .replace(": на окраинах фиксируют странные беспилотники.", ": strange drones spotted on the outskirts.").replace(": в древних руинах найден 1-й фрагмент памяти!", ": 1st memory shard found in ancient ruins!")
        .replace(": установлен грави-зонд, получены замеры черной дыры!", ": gravity probe deployed, black hole readings acquired!");
    s
}

pub fn draw_story_intro(canvas: &mut Canvas, cols: usize, rows: usize, scenario: StoryScenario, lang: Lang) {
    let box_w = cols.saturating_sub(10).min(74);
    let box_h = 16;
    let bx = cols.saturating_sub(box_w) / 2;
    let by = rows.saturating_sub(box_h) / 2;

    for y in by..(by + box_h + 2) {
        for x in bx..(bx + box_w) {
            canvas.set_pixel(x as i32, (y * 2) as i32, Color::Black);
            canvas.set_pixel(x as i32, (y * 2 + 1) as i32, Color::Black);
            canvas.draw_text(x, y, " ", Color::White);
        }
    }

    let (title, lines, col, hint) = match (scenario, lang) {
        (StoryScenario::EchoProtocol, Lang::Ru) => (
            "ПРОЛОГ: ПРОТОКОЛ «ЭХО»",
            [
                "Вы приходите в себя в кресле пилота дрейфующего корабля.",
                "Обшивка пробита неизвестным оружием, баки почти пусты,",
                "а ваша память стерта принудительным защитным импульсом.",
                "В бортовом журнале уцелел лишь один шифр — «STARGREP».",
                "Восстановите корабль, выясните правду о своем прошлом",
                "и остановите пробуждающуюся угрозу на краю галактики.",
            ],
            Color::Cyan,
            "[Enter / Пробел] Приступить к полету",
        ),
        (StoryScenario::EchoProtocol, Lang::En) => (
            "PROLOGUE: PROTOCOL ECHO",
            [
                "You wake up in the pilot seat of a drifting starship.",
                "The hull is breached by unknown weapons, fuel is low,",
                "and your memory was wiped by an emergency neural pulse.",
                "Only one cipher remains in the ship log — 'STARGREP'.",
                "Repair your vessel, uncover the truth about your past,",
                "and stop the awakening threat at the edge of the galaxy.",
            ],
            Color::Cyan,
            "[Enter / Space] Begin flight",
        ),
        (StoryScenario::EventHorizon, Lang::Ru) => (
            "ПРОЛОГ: ГОРИЗОНТ СОБЫТИЙ",
            [
                "Дальние маяки зафиксировали невозможную аномалию: древняя",
                "искусственная черная дыра начала стремительно расти,",
                "угрожая поглотить весь звездный сектор. Вокруг разлома",
                "уже собираются фанатики таинственного Культа Бездны.",
                "Добудьте замеры аномалии на границе сектора и объедините",
                "пять враждующих рас для создания Стабилизатора.",
            ],
            Color::Magenta,
            "[Enter / Пробел] Приступить к полету",
        ),
        (StoryScenario::EventHorizon, Lang::En) => (
            "PROLOGUE: EVENT HORIZON",
            [
                "Deep-space beacons detected an impossible anomaly: an ancient",
                "artificial black hole is rapidly expanding, threatening to",
                "consume the entire sector. Fanatics of the Void Cult are",
                "already gathering around the gravitational rift.",
                "Collect anomaly readings at the border and unite the five",
                "rival races to build the Singularity Stabilizer.",
            ],
            Color::Magenta,
            "[Enter / Space] Begin flight",
        ),
    };

    canvas.draw_box(bx, by, box_w, box_h, title, col);
    for (i, line) in lines.iter().enumerate() {
        canvas.draw_text_clipped(bx + 3, by + 3 + i, box_w.saturating_sub(6), line, Color::White);
    }
    canvas.draw_text(bx + 3, by + box_h - 3, hint, Color::Yellow);
}

pub fn draw_options_menu(canvas: &mut Canvas, cols: usize, rows: usize, opts: GameOptions, can_change_scenario: bool) {
    let box_w = 48;
    let box_h = 15;
    let bx = cols.saturating_sub(box_w) / 2;
    let by = rows.saturating_sub(box_h) / 2;

    for y in by..(by + box_h) {
        for x in bx..(bx + box_w) {
            canvas.set_pixel(x as i32, (y * 2) as i32, Color::Black);
            canvas.set_pixel(x as i32, (y * 2 + 1) as i32, Color::Black);
            canvas.draw_text(x, y, " ", Color::White);
        }
    }

    let is_en = opts.lang == Lang::En;
    canvas.draw_box(bx, by, box_w, box_h + 2, if is_en { "GAME OPTIONS" } else { "ОПЦИИ ИГРЫ" }, Color::Cyan);

    let snd_txt = match (opts.sound_enabled, is_en) {
        (true, false) => "[1] Звук и музыка: ВКЛ",
        (false, false) => "[1] Звук и музыка: ВЫКЛ",
        (true, true) => "[1] Sound & Music: ON",
        (false, true) => "[1] Sound & Music: OFF",
    };
    let evt_txt = match (opts.hyper_events, is_en) {
        (true, false) => "[2] Случайные события в прыжке: ВКЛ",
        (false, false) => "[2] Случайные события в прыжке: ВЫКЛ",
        (true, true) => "[2] Hyperspace random events: ON",
        (false, true) => "[2] Hyperspace random events: OFF",
    };
    canvas.draw_text(bx + 4, by + 3, snd_txt, if opts.sound_enabled { Color::Green } else { Color::DarkGrey });
    canvas.draw_text(bx + 4, by + 5, evt_txt, if opts.hyper_events { Color::Green } else { Color::DarkGrey });

    let (sc_txt, sc_col) = if can_change_scenario {
        let lbl = if is_en { format!("[3] Story: {}", opts.scenario.name(opts.lang)) } else { format!("[3] Сюжет: {}", opts.scenario.name(opts.lang)) };
        (lbl, Color::Magenta)
    } else {
        let lbl = if is_en { format!("[-] Story: {} (new game)", opts.scenario.name(opts.lang)) } else { format!("[-] Сюжет: {} (в новой игре)", opts.scenario.name(opts.lang)) };
        (lbl, Color::DarkGrey)
    };
    canvas.draw_text(bx + 4, by + 7, &sc_txt, sc_col);

    let lang_txt = if is_en { format!("[4] Language: {}", opts.lang.name()) } else { format!("[4] Язык: {}", opts.lang.name()) };
    canvas.draw_text(bx + 4, by + 9, &lang_txt, Color::Cyan);
    let lvl_txt = if is_en { format!("[5] Max pilot level: {} (10..30)", opts.max_level) } else { format!("[5] Макс. уровень: {} (10..30)", opts.max_level) };
    canvas.draw_text(bx + 4, by + 11, &lvl_txt, Color::Yellow);
    canvas.draw_text(bx + 4, by + 14, if is_en { "[6 / Esc] Back to menu" } else { "[6 / Esc] Назад в меню" }, Color::White);
}

/// Случайные события при гиперпрыжке (работают, если включены в Опциях)
/// Возвращает true, если пираты выдернули корабль из гиперпрыжка в бой
pub fn trigger_hyperspace_event(base_seed: u64, turn: u32, target_idx: usize, player: &mut PlayerState, log: &mut Vec<String>, opts: GameOptions) -> bool {
    if !opts.hyper_events {
        return false;
    }
    let mut rng = SeedRng::from_parts(base_seed ^ 0xA5A5_5A5A, turn as usize, target_idx);
    if !rng.chance(55) {
        return false;
    }

    let is_en = opts.lang == Lang::En;
    match rng.range(0, 10) {
        0 => {
            let fuel_found = rng.range(12, 25);
            player.ship.fuel = (player.ship.fuel + fuel_found).min(player.ship.max_fuel);
            log.push(format!("ГИПЕР-СОБЫТИЕ: В коридоре прыжка подобран дрейфующий топливный бак (+{} топлива)!", fuel_found));
            beep(opts.sound_enabled);
            false
        }
        1 => {
            if player.hero.aug_mode == AugMode::PsiCrystals {
                player.add_xp(25, player.hero.max_level, is_en, log);
                log.push("ГИПЕР-СОБЫТИЕ: Пси-кристаллы заранее предупредили о гравитационном вихре — урон предотвращён (+25 XP)!".to_string());
            } else {
                let dmg = rng.range(5, 12);
                player.ship.hull = (player.ship.hull - dmg).max(1);
                log.push(format!("ГИПЕР-СОБЫТИЕ: Корабль задел гравитационный шторм в подпространстве (-{} HP)!", dmg));
                beep(opts.sound_enabled);
            }
            false
        }
        2 => {
            if player.cargo_free() >= 1 {
                if rng.chance(50) {
                    player.ship.ore_tons += 1;
                    log.push("ГИПЕР-СОБЫТИЕ: Из вихря выбросило контейнер с редкой рудой (+1 т руды в трюм).".to_string());
                } else {
                    player.ship.scrap_tons += 1;
                    log.push("ГИПЕР-СОБЫТИЕ: Подобран обломок древнего зонда (+1 т лома в трюм).".to_string());
                }
                beep(opts.sound_enabled);
            } else {
                let creds = rng.range(60, 130);
                player.ship.credits += creds;
                log.push(format!("ГИПЕР-СОБЫТИЕ: Перехвачен забытый кредитный чип контрабандистов (+{} кр.).", creds));
                beep(opts.sound_enabled);
            }
            false
        }
        3 => {
            let charge = rng.range(15, 30);
            player.ship.rover_charge = (player.ship.rover_charge + charge).min(player.ship.rover_max_charge);
            player.add_xp(40, player.hero.max_level, is_en, log);
            log.push(format!("ГИПЕР-СОБЫТИЕ: Аномальный резонанс подзарядил вездеход (+{}%) и дал +40 XP!", charge));
            beep(opts.sound_enabled);
            false
        }
        4 => {
            if player.hero.reaction >= 11 {
                player.add_xp(30, player.hero.max_level, is_en, log);
                log.push("ГИПЕР-ЗАСАДА: Пираты пытались выдернуть корабль из прыжка, но ваша Реакция спасла от боя (+30 XP)!".to_string());
                false
            } else {
                log.push("ГИПЕР-ЗАСАДА: Пиратский перехватчик выдернул ваш корабль из гиперкоридора! К бою!".to_string());
                beep(opts.sound_enabled);
                true
            }
        }
        5 => {
            let r_idx = (rng.next_u64() as usize) % 5;
            let r_names = ["Людей", "Киборгов", "Рептилоидов", "Инсектоидов", "Псиоников"];
            player.reputation[r_idx] += 3;
            player.add_xp(25, player.hero.max_level, is_en, log);
            if player.hero.aug_mode == AugMode::Implants {
                player.ship.credits += 80;
                log.push(format!("ГИПЕР-СОБЫТИЕ: Спасена капсула беженцев {} (+3 реп., +80 кр. награды, +25 XP)!", r_names[r_idx]));
            } else {
                log.push(format!("ГИПЕР-СОБЫТИЕ: Спасена капсула беженцев {} (+3 реп., +25 XP)!", r_names[r_idx]));
            }
            beep(opts.sound_enabled);
            false
        }
        6 => {
            let saved_fuel = rng.range(8, 16);
            player.ship.fuel = (player.ship.fuel + saved_fuel).min(player.ship.max_fuel);
            player.add_xp(15, player.hero.max_level, is_en, log);
            log.push(format!("ГИПЕР-СОБЫТИЕ: Попутный гравитационный поток сэкономил топливо (+{} ед., +15 XP)!", saved_fuel));
            false
        }
        7 => {
            if player.hero.psi >= 8 || player.hero.reaction >= 9 {
                let creds = rng.range(120, 221);
                player.ship.credits += creds;
                player.add_xp(30, player.hero.max_level, is_en, log);
                log.push(format!("ГИПЕР-СОБЫТИЕ: Расшифрован чёрный ящик курьера — найден тайник (+{} кр., +30 XP)!", creds));
            } else if player.cargo_free() >= 1 {
                player.ship.scrap_tons += 1;
                log.push("ГИПЕР-СОБЫТИЕ: Подобран зашифрованный чёрный ящик (+1 т ценного лома в трюм).".to_string());
            } else {
                player.add_xp(15, player.hero.max_level, is_en, log);
                log.push("ГИПЕР-СОБЫТИЕ: Снят фрагмент телеметрии чёрного ящика (+15 XP).".to_string());
            }
            beep(opts.sound_enabled);
            false
        }
        8 => {
            if player.ship_gear.shield.is_some() {
                player.add_xp(20, player.hero.max_level, is_en, log);
                log.push("ГИПЕР-СОБЫТИЕ: Щиты корабля отразили рой микрометеоритов без потерь (+20 XP)!".to_string());
            } else {
                let dmg = rng.range(3, 7);
                player.ship.hull = (player.ship.hull - dmg).max(1);
                log.push(format!("ГИПЕР-СОБЫТИЕ: Рой микрометеоритов поцарапал обшивку без щита (-{} HP)!", dmg));
                beep(opts.sound_enabled);
            }
            false
        }
        _ => {
            player.add_xp(10, player.hero.max_level, is_en, log);
            let msgs_echo = [
                "ЭХО ПУСТОТЫ: На частоте 404 зафиксирован сигнал «STARGREP... МЫ ПОМНИМ ТЕБЯ...» (+10 XP).",
                "ПЕРЕХВАТ: Торговый конвой Киборгов сообщает о засадах пиратов на окраинах сектора (+10 XP).",
                "АНОМАЛИЯ: Датчики засекли силуэт огромного корабля Древних на параллельном курсе (+10 XP).",
            ];
            let msgs_hz = [
                "СИГНАЛ ГОРИЗОНТА: Грави-датчики зафиксировали мощный выброс из центра сектора (+10 XP).",
                "ПЕРЕХВАТ КУЛЬТА: Шифрованная передача фанатиков: «Горизонт поглотит всех неверных...» (+10 XP).",
                "АНОМАЛИЯ: В подпространстве мелькнули обломки пропавшей научной экспедиции (+10 XP).",
            ];
            let pool = if player.main_quest.scenario == StoryScenario::EventHorizon { &msgs_hz } else { &msgs_echo };
            log.push(pool[(rng.next_u64() as usize) % pool.len()].to_string());
            false
        }
    }
}
