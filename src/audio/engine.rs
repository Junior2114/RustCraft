use super::sfx::{decode, sound_for_event, SoundEvent, SoundFile, SOUND_EVENT_SLOTS};
use rodio::buffer::SamplesBuffer;
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Source};
use std::collections::HashMap;
use std::num::NonZero;
use std::time::Instant;

/// Минимальный интервал между одинаковыми звуками (антиспам).
const COOLDOWN_SECS: f32 = 0.06;

struct Inner {
    _sink: MixerDeviceSink,
    mixer: rodio::mixer::Mixer,
    /// Декодированные записи из `sound/`, кэшируются при первом проигрывании.
    cache: HashMap<SoundFile, SamplesBuffer>,
    last_played: [Option<Instant>; SOUND_EVENT_SLOTS],
    variety_counter: u32,
    volume: f32,
}

/// Звуковой движок игры. Не паникует при отсутствии аудиоустройства:
/// `new` возвращает `None`, а `play` на отключённом движке — no-op.
pub struct AudioEngine {
    inner: Option<Inner>,
    /// Задано `--no-audio` или отключено пользователем.
    disabled: bool,
    volume: f32,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new_disabled()
    }
}

impl AudioEngine {
    /// Отключённый движок (без открытия устройства) — для `--no-audio` и фолбэка.
    pub fn new_disabled() -> Self {
        Self {
            inner: None,
            disabled: true,
            volume: 0.8,
        }
    }

    /// Открыть устройство вывода и подготовить движок.
    /// При ошибке возвращает отключённый движок (игра не падает).
    pub fn new(volume: f32) -> Self {
        let mut engine = Self {
            inner: None,
            disabled: false,
            volume: volume.clamp(0.0, 1.0),
        };
        match DeviceSinkBuilder::open_default_sink() {
            Ok(mut sink) => {
                sink.log_on_drop(false);
                let mixer = sink.mixer().clone();
                engine.inner = Some(Inner {
                    _sink: sink,
                    mixer,
                    cache: HashMap::new(),
                    last_played: [None; SOUND_EVENT_SLOTS],
                    variety_counter: 0,
                    volume: engine.volume,
                });
            }
            Err(e) => {
                // Аудиоустройства может не быть (CI, сервер, --no-audio окружение).
                eprintln!("[audio] недоступно: {e} — игра продолжается без звука");
                engine.disabled = true;
            }
        }
        engine
    }

    /// Текущая громкость 0..1.
    pub fn volume(&self) -> f32 {
        self.volume
    }

    /// Установить громкость 0..1 (применяется к новым звукам).
    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
        if let Some(inner) = &mut self.inner {
            inner.volume = self.volume;
        }
    }

    /// Включён ли звук (устройство открыто и громкость > 0).
    pub fn is_enabled(&self) -> bool {
        !self.disabled && self.inner.is_some() && self.volume > 0.0
    }

    /// Проиграть звук события. Никаких паник при отсутствии устройства.
    pub fn play(&mut self, event: SoundEvent) {
        if self.disabled || self.volume <= 0.0 {
            return;
        }
        let Some(inner) = &mut self.inner else {
            return;
        };
        let slot = event.slot();
        if let Some(last) = inner.last_played[slot] {
            if last.elapsed().as_secs_f32() < COOLDOWN_SECS {
                return;
            }
        }
        inner.last_played[slot] = Some(Instant::now());

        // Лёгкая вариация: 0..4 — чтобы повторяющиеся звуки не были идентичны.
        inner.variety_counter = inner.variety_counter.wrapping_add(1);
        let variety = inner.variety_counter % 5;
        let file = sound_for_event(event, variety);

        let buffer = match inner.cache.get(&file) {
            Some(buffer) => buffer.clone(),
            None => {
                let Some(decoded) = decode(file) else {
                    return;
                };
                let channels = NonZero::new(1).unwrap();
                let rate = NonZero::new(decoded.sample_rate.max(1)).unwrap();
                let buffer = SamplesBuffer::new(channels, rate, decoded.samples);
                inner.cache.insert(file, buffer.clone());
                buffer
            }
        };

        let source = buffer.amplify(inner.volume);
        inner.mixer.add(source);
    }
}
