use std::io::{stdout, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MusicMood {
    Menu = 0,
    Explore = 1,
    Combat = 2,
}

static MUSIC_ENABLED: AtomicBool = AtomicBool::new(true);
static MUSIC_MOOD: AtomicU8 = AtomicU8::new(MusicMood::Menu as u8);
static STARTED: AtomicBool = AtomicBool::new(false);

pub fn beep(enabled: bool) {
    if enabled {
        let mut out = stdout();
        let _ = out.write_all(b"\x07");
        let _ = out.flush();
    }
}

pub fn set_enabled(enabled: bool) {
    MUSIC_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn set_mood(mood: MusicMood) {
    MUSIC_MOOD.store(mood as u8, Ordering::Relaxed);
}

/// Запускает фоновый поток процедурного 8-битного синтезатора (выводит через aplay или pw-cat)
pub fn start_music_thread() {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    thread::spawn(|| {
        const SAMPLE_RATE: u32 = 11025;
        let mut t: u64 = 0;

        loop {
            if !MUSIC_ENABLED.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(150));
                continue;
            }

            // Пробуем открыть aplay (ALSA) или pw-cat (PipeWire) для вывода 8-bit PCM моно
            let child = Command::new("aplay")
                .args(["-q", "-f", "U8", "-r", "11025", "-c", "1"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .or_else(|_| {
                    Command::new("pw-cat")
                        .args(["--playback", "--raw", "--format", "u8", "--rate", "11025", "--channels", "1", "-"])
                        .stdin(Stdio::piped())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .spawn()
                });

            let mut proc = match child {
                Ok(p) => p,
                Err(_) => {
                    // Если аудиоутилит нет в системе — просто ждём и не падаем
                    thread::sleep(Duration::from_secs(2));
                    continue;
                }
            };

            let mut stdin = match proc.stdin.take() {
                Some(s) => s,
                None => {
                    let _ = proc.kill();
                    let _ = proc.wait();
                    break;
                }
            };

            // Буфер на ~0.2 секунды звука для быстрой реакции на смену сцены или выключение
            let mut buf = vec![128u8; (SAMPLE_RATE / 20) as usize];
            let mut active_mood = MUSIC_MOOD.load(Ordering::Relaxed);

            while MUSIC_ENABLED.load(Ordering::Relaxed) {
                let mood = MUSIC_MOOD.load(Ordering::Relaxed);
                if mood != active_mood { break; }

                // Наборы частот (в Гц) для разных режимов: космос (минорная пентатоника) и бой
                let (notes, bass_notes, step_len): (&[f32], &[f32], u64) = match mood {
                    2 => (
                        // Combat: напряжённый быстрый ритм
                        &[220.0, 261.6, 329.6, 293.7, 220.0, 349.2, 329.6, 261.6],
                        &[110.0, 110.0, 87.3, 98.0],
                        SAMPLE_RATE as u64 / 5,
                    ),
                    1 => (
                        // Explore: спокойный космический эмбиент
                        &[220.0, 329.6, 392.0, 493.9, 329.6, 261.6, 392.0, 293.7],
                        &[110.0, 98.0, 82.4, 87.3],
                        SAMPLE_RATE as u64 / 2,
                    ),
                    _ => (
                        // Menu: глубокая тема меню
                        &[196.0, 293.7, 349.2, 440.0, 293.7, 220.0, 349.2, 261.6],
                        &[98.0, 87.3, 73.4, 82.4],
                        SAMPLE_RATE as u64 / 2,
                    ),
                };

                for sample in buf.iter_mut() {
                    let step = (t / step_len) as usize;
                    let local_t = (t % step_len) as f32 / (step_len as f32);

                    let lead_freq = notes[step % notes.len()];
                    let bass_freq = bass_notes[(step / 2) % bass_notes.len()];

                    let time_sec = (t as f32) / (SAMPLE_RATE as f32);

                    // Мягкая треугольная/синусоидальная волна для космического арпеджио
                    let lead_phase = (time_sec * lead_freq) % 1.0;
                    let lead_wave = if lead_phase < 0.5 {
                        lead_phase * 4.0 - 1.0
                    } else {
                        3.0 - lead_phase * 4.0
                    };
                    // Плавное затухание каждой ноты (огибающая)
                    let env = (1.0 - local_t).powf(1.5);

                    // Глубокий бас
                    let bass_phase = (time_sec * bass_freq) % 1.0;
                    let bass_wave = if bass_phase < 0.5 { 0.6 } else { -0.6 };

                    let mix = (lead_wave * env * 0.22 + bass_wave * 0.14).clamp(-0.9, 0.9);
                    *sample = ((mix + 1.0) * 127.5) as u8;
                    t = t.wrapping_add(1);
                }

                if stdin.write_all(&buf).is_err() {
                    break;
                }
            }

            drop(stdin);
            let _ = proc.kill();
            let _ = proc.wait();
        }
    });
}
