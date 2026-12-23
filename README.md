# STARGREP (v0.3.0)

### Screenshots
[<img src="screenshots/01.png" width="400">](screenshots/01.png) [<img src="screenshots/02.png" width="400">](screenshots/02.png)
[<img src="screenshots/03.png" width="400">](screenshots/03.png) [<img src="screenshots/04.png" width="400">](screenshots/04.png)

[English](#english) | [Русский](#русский)

## Русский
🇷🇺 Русский

* STARGREP — пошаговая космическая RPG в открытом мире, работающая в чистом Linux TTY / эмуляторе терминала с субпиксельной графикой (▀ / ▄) без зависимости от графического сервера (X11/Wayland).

## 2 сюжетных кампании (выбор в Опциях)
* ПРОТОКОЛ «ЭХО»: Вы приходите в себя в кресле пилота дрейфующего корабля. Обшивка пробита неизвестным оружием, баки почти пусты, а память полностью стерта. В бортовом компьютере уцелел лишь обрывок шифра — STARGREP. Восстановите корабль, узнайте правду о своем прошлом и решите судьбу галактики.
* ГОРИЗОНТ СОБЫТИЙ: Дальние маяки зафиксировали невозможную аномалию: древняя искусственная черная дыра начала стремительно расти, угрожая поглотить весь звездный сектор. Вокруг разлома собираются фанатики Культа Бездны. Добудьте замеры аномалии на границе сектора и объедините пять враждующих рас для создания Стабилизатора.

## Особенности игры
* Два языка (Русский / English): переключение языка интерфейса и сюжета в реальном времени через меню Опции.
* Процедурная галактика из 120 систем: каждая новая игра генерируется по уникальному зерну (seed), создавая звезды, планеты, города и маршруты.
* Бортовой поиск (stargrep): встроенный навигационный фильтр на карте галактики позволяет мгновенно находить нужные звезды и планеты по названию.
* Исследование планет и городов:
	* Обитаемые миры: космопорты, верфи, оружейные, научные центры, бары, биржи, банки, медотсеки, пси-святилища и черные рынки.
	* Безжизненные планеты: высадка на вездеходе с ограниченным зарядом батареи для добычи топливных кристаллов, редкой руды и изучения древних руин.
* Свободная прокачка и выбор пути: оружие, щиты и ракеты для корабля, вездехода и пилота; расширение грузового трюма; взаимоисключающие модификации тела (кибер-импланты либо пси-кристаллы).
* Живая экономика и 5 рас: фрахт, курьерские рейсы, георазведка, охота на пиратов и спецпоручения фракций при 100% репутации с уникальными наградами.
* Свободный полет после сюжета: завершение основной истории не обрывает игру — весь мир остается открытым для дальнейших приключений.

## Управление
* Общее: Esc — меню паузы (Новая игра, Загрузка, Сохранение, Опции, Выход) | Tab или 1–5 — вкладки бортового компьютера
* В космосе: WASD / Стрелки — полет | E — посадка / взаимодействие | M — карта галактики | T — навигационный артефакт
* Карта галактики: WASD / Стрелки — курсор | / или F — поиск (stargrep) | Enter — гиперпрыжок | Q / M — назад в систему
* Город и поверхность: WASD / Стрелки — движение | E — вход в здание / добыча / скан | 1–6 — выбор в меню (R — обновить) | Q — выход / взлет
* В бою: 1 — атака | 2 — прицельный удар | 3 — тактический прием / ракета / пси-импульс | 4 — отступление

## Сборка и запуск
Требуется установленный компилятор Rust (cargo). Рекомендуемый размер терминала: не менее 100×28 символов.
```bash
git clone https://https://github.com.git
/1mesles1/stargrep.git
cd stargrep
cargo build --release
./target/release/stargrep
```

## Установка (Arch Linux)
```bash
git clone https://https://github.com.git
/1mesles1/stargrep
cd stargrep
makepkg -si
```

---
## English
🇬🇧 English

* STARGREP — a turn-based open-world space RPG running in pure Linux TTY / terminal emulators with subpixel graphics (▀ / ▄) and zero dependency on a display server (X11/Wayland).

## 2 Story Campaigns (selectable in Options)
* PROTOCOL ECHO: You wake up in the pilot seat of a drifting starship. The hull is breached by unknown weapons, fuel is low, and your memory was wiped clean. Only one cipher remains in the ship log — STARGREP. Repair your vessel, uncover the truth about your past, and decide the fate of the galaxy.
* EVENT HORIZON: Deep-space beacons detected an impossible anomaly: an ancient artificial black hole is rapidly expanding, threatening to consume the entire sector. Fanatics of the Void Cult are gathering around the rift. Collect anomaly readings at the border and unite five rival races to build the Singularity Stabilizer.

## Features
* Full Bilingual Support (English / Russian): switch languages anytime in Options ([Esc] -> [4] Options -> [4] Language).
* Procedural Galaxy of 120 Star Systems: every new game generates unique stars, planets, cities, and routes from a random seed.
* Onboard Filter (stargrep): built-in galaxy map search to instantly locate any star or planet by name.
* Planetary & City Exploration:
	* Inhabited Worlds: spaceports, shipyards, armories, science centers, space bars, trade exchanges, banks, medbays, psi-sanctums, and black markets.
	* Barren Planets: deploy a surface rover with limited battery charge to mine fuel crystals, rare ore, and explore ancient ruins.
* Deep Progression: weapons, shields, and missiles for ship, rover, and pilot (1H/2H); expandable cargo hold; mutually exclusive body augmentations (Cyber-Implants vs. Psi-Crystals).
* Dynamic Economy & 5 Factions: freight hauling, courier runs, rover surveys, pirate bounties, and faction trials at 100 reputation with unique rewards.
* Post-Story Free Flight: finishing the main campaign unlocks open-ended galaxy exploration.

## Controls
* General: Esc — pause menu (New Game, Load, Save, Options, Quit) | Tab or 1–5 — switch onboard computer tabs
* In Space: WASD / Arrows — fly | E — land / interact | M — galaxy map | T — activate special artifact
* Galaxy Map: WASD / Arrows — move cursor | / or F — search (stargrep) | Enter — hyperjump | Q / M — back to system
* City & Surface: WASD / Arrows — move | E — enter building / mine / scan | 1–6 — select action (R — refresh list) | Q — exit / launch
* In Combat: 1 — standard attack | 2 — aimed shot | 3 — tactical maneuver / missile / psi-pulse | 4 — retreat

## Build & Run
Requires Rust (cargo). Recommended terminal size: at least 100×28 characters.
```bash
git clone https://https://github.com.git
/1mesles1/stargrep.git
cd stargrep
cargo build --release
./target/release/stargrep
```

## Installation (Arch Linux)
```bash
git clone https://https://github.com.git
/1mesles1/stargrep
cd stargrep
makepkg -si
```

