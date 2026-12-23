use crate::options::Lang;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeroWeaponKind {
    Knife,       // Нож (1)
    Sword,       // Меч (1)
    Axe,         // Топор (2)
    PhaseBlade,  // Фазовый клинок (1)
    Pistol,      // Пистолет (1)
    Revolver,    // Револьвер (1)
    AssaultRifle,// Автомат (2)
    LaserPistol, // Лазер (1)
    Blaster,     // Бластер (1)
    Lasgun,      // Лазган (2)
    Scorcher,    // Скорчер (2)
}

impl HeroWeaponKind {
    pub fn all() -> [HeroWeaponKind; 11] {
        [
            Self::Knife, Self::Sword, Self::Axe, Self::PhaseBlade,
            Self::Pistol, Self::Revolver, Self::AssaultRifle,
            Self::LaserPistol, Self::Blaster, Self::Lasgun, Self::Scorcher,
        ]
    }

    /// (Название, рук: 1 или 2, базовый урон, цена)
    pub fn stats_lang(self, lang: Lang) -> (&'static str, u8, i32, i32) {
        if lang == Lang::Ru { return self.stats(); }
        let s = self.stats();
        let en = match self {
            Self::Knife => "Knife",
            Self::Sword => "Sword",
            Self::Axe => "Heavy Axe",
            Self::PhaseBlade => "Phase Blade",
            Self::Pistol => "Pistol",
            Self::Revolver => "Revolver",
            Self::AssaultRifle => "Assault Rifle",
            Self::LaserPistol => "Laser Pistol",
            Self::Blaster => "Blaster",
            Self::Lasgun => "Lasgun",
            Self::Scorcher => "Scorcher",
        };
        (en, s.1, s.2, s.3)
    }

    pub fn stats(self) -> (&'static str, u8, i32, i32) {
        match self {
            Self::Knife => ("Нож", 1, 3, 25),
            Self::Sword => ("Меч", 1, 5, 45),
            Self::Pistol => ("Пистолет", 1, 7, 70),
            Self::Axe => ("Топор", 2, 9, 85),
            Self::PhaseBlade => ("Фазовый клинок", 1, 10, 120),
            Self::Revolver => ("Револьвер", 1, 12, 150),
            Self::AssaultRifle => ("Автомат", 2, 14, 180),
            Self::LaserPistol => ("Лазер", 1, 15, 220),
            Self::Blaster => ("Бластер", 1, 19, 280),
            Self::Lasgun => ("Лазган", 2, 22, 340),
            Self::Scorcher => ("Скорчер", 2, 28, 450),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SuitKind {
    ScoutSuit,     // Комбинезон разведчика
    CompositeSuit, // Композитный скафандр
    PowerExosuit,  // Силовой экзоскелет
    AncientScale,  // Чешуя Древнего Ящера (приз Рептилоидов)
}

impl SuitKind {
    pub fn all() -> [SuitKind; 3] {
        [Self::ScoutSuit, Self::CompositeSuit, Self::PowerExosuit]
    }

    /// (Название, защита, цена)
    pub fn stats_lang(self, lang: Lang) -> (&'static str, i32, i32) {
        if lang == Lang::Ru { return self.stats(); }
        let s = self.stats();
        let en = match self {
            Self::ScoutSuit => "Scout Suit",
            Self::CompositeSuit => "Composite Suit",
            Self::PowerExosuit => "Power Exosuit",
            Self::AncientScale => "Ancient Wyrm Scale",
        };
        (en, s.1, s.2)
    }

    pub fn stats(self) -> (&'static str, i32, i32) {
        match self {
            Self::ScoutSuit => ("Комбинезон разведчика", 2, 60),
            Self::CompositeSuit => ("Композитный скафандр", 5, 160),
            Self::PowerExosuit => ("Силовой экзоскелет", 9, 320),
            Self::AncientScale => ("Чешуя Древнего Ящера", 16, 0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HandShieldKind {
    DuralBuckler,   // Дюралевый баклер
    AegisEnergy,    // Энергощит «Эгида»
    BastionBarrier, // Силовой барьер «Бастион»
}

impl HandShieldKind {
    pub fn all() -> [HandShieldKind; 3] {
        [Self::DuralBuckler, Self::AegisEnergy, Self::BastionBarrier]
    }

    /// (Название, защита, цена) — занимает 1 руку
    pub fn stats_lang(self, lang: Lang) -> (&'static str, i32, i32) {
        if lang == Lang::Ru { return self.stats(); }
        let s = self.stats();
        let en = match self {
            Self::DuralBuckler => "Dural Buckler",
            Self::AegisEnergy => "Aegis Shield",
            Self::BastionBarrier => "Bastion Barrier",
        };
        (en, s.1, s.2)
    }

    pub fn stats(self) -> (&'static str, i32, i32) {
        match self {
            Self::DuralBuckler => ("Дюралевый баклер", 2, 55),
            Self::AegisEnergy => ("Энергощит «Эгида»", 5, 145),
            Self::BastionBarrier => ("Барьер «Бастион»", 8, 270),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RoverWeaponKind {
    HornetMG,      // Пулемет «Шершень»
    HammerCannon,  // Автопушка «Молот»
    IgnisPlasma,   // Плазмомет «Игнас»
    SpearRailgun,  // Рельсотрон «Копье»
    NovaAnnihilator, // Аннигилятор «Сверхновая»
}

impl RoverWeaponKind {
    pub fn all() -> [RoverWeaponKind; 5] {
        [Self::HornetMG, Self::HammerCannon, Self::IgnisPlasma, Self::SpearRailgun, Self::NovaAnnihilator]
    }

    pub fn stats_lang(self, lang: Lang) -> (&'static str, i32, i32) {
        if lang == Lang::Ru { return self.stats(); }
        let s = self.stats();
        let en = match self {
            Self::HornetMG => "Hornet MG",
            Self::HammerCannon => "Hammer Autocannon",
            Self::IgnisPlasma => "Ignis Plasma",
            Self::SpearRailgun => "Spear Railgun",
            Self::NovaAnnihilator => "Nova Annihilator",
        };
        (en, s.1, s.2)
    }

    pub fn stats(self) -> (&'static str, i32, i32) {
        match self {
            Self::HornetMG => ("Пулемет «Шершень»", 8, 70),
            Self::HammerCannon => ("Автопушка «Молот»", 13, 140),
            Self::IgnisPlasma => ("Плазмомет «Игнас»", 19, 230),
            Self::SpearRailgun => ("Рельсотрон «Копье»", 26, 340),
            Self::NovaAnnihilator => ("Аннигилятор «Сверхновая»", 34, 480),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RoverShieldKind {
    ReinforcedHull, // Усиленные борта
    MagneticScreen, // Магнитный экран
    TitanDome,      // Полевой купол «Титан»
}

impl RoverShieldKind {
    pub fn all() -> [RoverShieldKind; 3] {
        [Self::ReinforcedHull, Self::MagneticScreen, Self::TitanDome]
    }

    pub fn stats_lang(self, lang: Lang) -> (&'static str, i32, i32) {
        if lang == Lang::Ru { return self.stats(); }
        let s = self.stats();
        let en = match self {
            Self::ReinforcedHull => "Reinforced Hull",
            Self::MagneticScreen => "Magnetic Screen",
            Self::TitanDome => "Titan Dome",
        };
        (en, s.1, s.2)
    }

    pub fn stats(self) -> (&'static str, i32, i32) {
        match self {
            Self::ReinforcedHull => ("Усиленные борта", 3, 65),
            Self::MagneticScreen => ("Магнитный экран", 6, 155),
            Self::TitanDome => ("Купол «Титан»", 10, 290),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShipWeaponKind {
    PulseLaser,    // Импульсный лазер
    VulcanGatling, // Скорострельный вулкан
    PlasmaBattery, // Плазменная батарея
    IonEmitter,    // Ионный излучатель
    OmegaBeam,     // Дезинтегратор «Омега»
    Singularity,   // Аннигилятор «Сингулярность» (приз Киборгов)
}

impl ShipWeaponKind {
    pub fn all() -> [ShipWeaponKind; 5] {
        [Self::PulseLaser, Self::VulcanGatling, Self::PlasmaBattery, Self::IonEmitter, Self::OmegaBeam]
    }

    pub fn stats_lang(self, lang: Lang) -> (&'static str, i32, i32) {
        if lang == Lang::Ru { return self.stats(); }
        let s = self.stats();
        let en = match self {
            Self::PulseLaser => "Pulse Laser",
            Self::VulcanGatling => "Vulcan Gatling",
            Self::PlasmaBattery => "Plasma Battery",
            Self::IonEmitter => "Ion Emitter",
            Self::OmegaBeam => "Omega Disintegrator",
            Self::Singularity => "Singularity Annihilator",
        };
        (en, s.1, s.2)
    }

    pub fn stats(self) -> (&'static str, i32, i32) {
        match self {
            Self::PulseLaser => ("Импульсный лазер", 12, 90),
            Self::VulcanGatling => ("Скорострельный вулкан", 18, 175),
            Self::PlasmaBattery => ("Плазменная батарея", 25, 290),
            Self::IonEmitter => ("Ионный излучатель", 33, 420),
            Self::OmegaBeam => ("Дезинтегратор «Омега»", 42, 600),
            Self::Singularity => ("Аннигилятор «Сингулярность»", 60, 0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShipShieldKind {
    DeflectorMk1,   // Дефлектор Мк-I
    HorizonPhase,   // Фазовый щит «Горизонт»
    AbsoluteQuantum,// Квантовый барьер «Абсолют»
    TerraAegis,     // Щит «Эгида Терры» 25% (приз Людей)
}

impl ShipShieldKind {
    pub fn all() -> [ShipShieldKind; 3] {
        [Self::DeflectorMk1, Self::HorizonPhase, Self::AbsoluteQuantum]
    }

    pub fn stats_lang(self, lang: Lang) -> (&'static str, i32, i32) {
        if lang == Lang::Ru { return self.stats(); }
        let s = self.stats();
        let en = match self {
            Self::DeflectorMk1 => "Deflector Mk-I",
            Self::HorizonPhase => "Horizon Phase Shield",
            Self::AbsoluteQuantum => "Absolute Barrier",
            Self::TerraAegis => "Terra Aegis (25%)",
        };
        (en, s.1, s.2)
    }

    pub fn stats(self) -> (&'static str, i32, i32) {
        match self {
            Self::DeflectorMk1 => ("Дефлектор Мк-I", 4, 85),
            Self::HorizonPhase => ("Фазовый щит «Горизонт»", 8, 210),
            Self::AbsoluteQuantum => ("Барьер «Абсолют»", 13, 390),
            Self::TerraAegis => ("Эгида Терры (25%)", 12, 0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MissileKind {
    Swift,      // «Стриж»
    Harpoon,    // «Гарпун»
    Lightning,  // «Молния»
    Supernova,  // «Сверхновая»
    Apocalypse, // «Апокалипсис»
}

impl MissileKind {
    pub fn all() -> [MissileKind; 5] {
        [Self::Swift, Self::Harpoon, Self::Lightning, Self::Supernova, Self::Apocalypse]
    }

    /// (Название, урон 1 ракеты, цена 1 ракеты)
    pub fn stats_lang(self, lang: Lang) -> (&'static str, i32, i32) {
        if lang == Lang::Ru { return self.stats(); }
        let s = self.stats();
        let en = match self {
            Self::Swift => "Swift Missile",
            Self::Harpoon => "Harpoon Torpedo",
            Self::Lightning => "Lightning Missile",
            Self::Supernova => "Supernova Warhead",
            Self::Apocalypse => "Apocalypse Core",
        };
        (en, s.1, s.2)
    }

    pub fn stats(self) -> (&'static str, i32, i32) {
        match self {
            Self::Swift => ("Ракета «Стриж»", 25, 30),
            Self::Harpoon => ("Ракета «Гарпун»", 38, 50),
            Self::Lightning => ("Ракета «Молния»", 52, 75),
            Self::Supernova => ("Ракета «Сверхновая»", 70, 110),
            Self::Apocalypse => ("Ракета «Апокалипсис»", 95, 160),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HandItem {
    Weapon(HeroWeaponKind),
    Shield(HandShieldKind),
}

#[derive(Clone)]
pub struct HeroLoadout {
    pub suit: Option<SuitKind>,
    pub left_hand: Option<HandItem>,
    pub right_hand: Option<HandItem>,
}

impl HeroLoadout {
    pub fn new() -> Self {
        Self {
            suit: Some(SuitKind::ScoutSuit),
            left_hand: Some(HandItem::Weapon(HeroWeaponKind::Knife)),
            right_hand: None,
        }
    }

    pub fn item_price(item: HandItem) -> i32 {
        match item {
            HandItem::Weapon(w) => w.stats().3,
            HandItem::Shield(s) => s.stats().2,
        }
    }

    pub fn equip_weapon_hand(&mut self, w: HeroWeaponKind, to_right: bool) -> i32 {
        let (_, hands, _, _) = w.stats();
        let mut refund = 0;
        if hands == 2 {
            if let Some(old) = self.left_hand.take() { refund += Self::item_price(old); }
            if let Some(old) = self.right_hand.take() { refund += Self::item_price(old); }
            self.left_hand = Some(HandItem::Weapon(w));
            return refund;
        }
        if let Some(HandItem::Weapon(cur)) = self.left_hand {
            if cur.stats().1 == 2 {
                refund += Self::item_price(HandItem::Weapon(cur));
                self.left_hand = None;
                self.right_hand = None;
            }
        }
        if to_right {
            if let Some(old) = self.right_hand.take() { refund += Self::item_price(old); }
            self.right_hand = Some(HandItem::Weapon(w));
        } else {
            if let Some(old) = self.left_hand.take() { refund += Self::item_price(old); }
            self.left_hand = Some(HandItem::Weapon(w));
        }
        refund
    }

    pub fn equip_shield_refund(&mut self, s: HandShieldKind) -> i32 {
        let mut refund = 0;
        if let Some(HandItem::Weapon(cur)) = self.left_hand {
            if cur.stats().1 == 2 {
                refund += Self::item_price(HandItem::Weapon(cur));
                self.left_hand = None;
            }
        }
        if let Some(old) = self.right_hand.take() {
            refund += Self::item_price(old);
        }
        self.right_hand = Some(HandItem::Shield(s));
        refund
    }

    /// Экипировать оружие с учетом 1-ручного или 2-ручного хвата
    pub fn equip_weapon(&mut self, w: HeroWeaponKind) {
        let (_, hands, _, _) = w.stats();
        if hands == 2 {
            self.left_hand = Some(HandItem::Weapon(w));
            self.right_hand = None;
            return;
        }
        // Если в левой руке двуручное — заменяем его
        if let Some(HandItem::Weapon(cur)) = self.left_hand {
            if cur.stats().1 == 2 {
                self.left_hand = Some(HandItem::Weapon(w));
                self.right_hand = None;
                return;
            }
        }
        if self.left_hand.is_none() {
            self.left_hand = Some(HandItem::Weapon(w));
        } else if self.right_hand.is_none() {
            self.right_hand = Some(HandItem::Weapon(w));
        } else {
            // Обе руки заняты — заменяем правую руку
            self.right_hand = Some(HandItem::Weapon(w));
        }
    }

    /// Экипировать одноручный щит
    pub fn equip_shield(&mut self, s: HandShieldKind) {
        if let Some(HandItem::Weapon(cur)) = self.left_hand {
            if cur.stats().1 == 2 {
                self.left_hand = None;
            }
        }
        if self.right_hand.is_none() {
            self.right_hand = Some(HandItem::Shield(s));
        } else if self.left_hand.is_none() {
            self.left_hand = Some(HandItem::Shield(s));
        } else {
            self.right_hand = Some(HandItem::Shield(s));
        }
    }

    pub fn total_weapon_damage(&self) -> i32 {
        let mut dmg = 0;
        for item in [self.left_hand, self.right_hand].into_iter().flatten() {
            if let HandItem::Weapon(w) = item {
                dmg += w.stats().2;
            }
        }
        dmg.max(2) // кулаки = 2
    }

    pub fn total_defense(&self) -> i32 {
        let mut def = self.suit.map(|s| s.stats().1).unwrap_or(0);
        for item in [self.left_hand, self.right_hand].into_iter().flatten() {
            if let HandItem::Shield(sh) = item {
                def += sh.stats().1;
            }
        }
        def
    }

    pub fn summary_lang(&self, lang: Lang) -> String {
        if lang == Lang::Ru { return self.summary(); }
        let fmt_slot = |item: Option<HandItem>| -> String {
            match item {
                None => "Empty".to_string(),
                Some(HandItem::Weapon(w)) => w.stats_lang(lang).0.to_string(),
                Some(HandItem::Shield(s)) => s.stats_lang(lang).0.to_string(),
            }
        };
        if let Some(HandItem::Weapon(w)) = self.left_hand {
            if w.stats().1 == 2 {
                return format!("{} [2H]", w.stats_lang(lang).0);
            }
        }
        format!("L: {} | R: {}", fmt_slot(self.left_hand), fmt_slot(self.right_hand))
    }

    pub fn summary(&self) -> String {
        let fmt_hand = |h: Option<HandItem>| match h {
            None => "Пусто",
            Some(HandItem::Weapon(w)) => w.stats().0,
            Some(HandItem::Shield(s)) => s.stats().0,
        };
        format!("Л: {} | П: {}", fmt_hand(self.left_hand), fmt_hand(self.right_hand))
    }
}

#[derive(Clone)]
pub struct RoverLoadout {
    pub weapon: Option<RoverWeaponKind>,
    pub shield: Option<RoverShieldKind>,
}

impl RoverLoadout {
    pub fn new() -> Self {
        Self {
            weapon: Some(RoverWeaponKind::HornetMG),
            shield: None,
        }
    }

    pub fn damage(&self) -> i32 {
        self.weapon.map(|w| w.stats().1).unwrap_or(4)
    }

    pub fn defense(&self) -> i32 {
        self.shield.map(|s| s.stats().1).unwrap_or(0)
    }
}

#[derive(Clone)]
pub struct ShipLoadout {
    pub weapon: Option<ShipWeaponKind>,
    pub shield: Option<ShipShieldKind>,
    pub missile_type: Option<MissileKind>,
    pub missile_count: u8, // максимум 3 одинаковые ракеты
}

impl ShipLoadout {
    pub fn new() -> Self {
        Self {
            weapon: Some(ShipWeaponKind::PulseLaser),
            shield: None,
            missile_type: None,
            missile_count: 0,
        }
    }

    /// Загрузить ракету (если другой тип — перезаряжает отсек новым типом)
    pub fn buy_missile(&mut self, kind: MissileKind) -> bool {
        if self.missile_type == Some(kind) {
            if self.missile_count >= 3 {
                return false;
            }
            self.missile_count += 1;
        } else {
            self.missile_type = Some(kind);
            self.missile_count = 1;
        }
        true
    }

    pub fn weapon_damage(&self) -> i32 {
        self.weapon.map(|w| w.stats().1).unwrap_or(5)
    }

    pub fn defense(&self) -> i32 {
        self.shield.map(|s| s.stats().1).unwrap_or(0)
    }
}
