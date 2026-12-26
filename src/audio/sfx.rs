use crate::block::BlockType;
use std::io::Cursor;

/// Материал блока — определяет характер звука (как в Minecraft: grass/dirt/stone/wood...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Material {
    Dirt,
    Stone,
    Wood,
    Leaf,
    Metal,
    Water,
}

impl Material {
    /// Классификация блока по материалу звука.
    pub fn of(block: BlockType) -> Self {
        if block.is_apple_leaves() {
            return Self::Leaf;
        }
        match block {
            BlockType::Grass
            | BlockType::Dirt
            | BlockType::CompactedDirt
            | BlockType::Sand
            | BlockType::ShortGrass => Self::Dirt,
            BlockType::Leaves | BlockType::BirchLeaves | BlockType::SpruceLeaves => Self::Leaf,
            BlockType::OakLog
            | BlockType::BirchLog
            | BlockType::SpruceLog
            | BlockType::BirchPlanks
            | BlockType::SprucePlanks
            | BlockType::OakPlanks
            | BlockType::CraftingTable
            | BlockType::Chest
            | BlockType::ChestNorth
            | BlockType::ChestEast
            | BlockType::ChestWest
            | BlockType::Torch => Self::Wood,
            BlockType::Furnace
            | BlockType::FurnaceLit
            | BlockType::FurnaceNorth
            | BlockType::FurnaceEast
            | BlockType::FurnaceWest
            | BlockType::FurnaceLitNorth
            | BlockType::FurnaceLitEast
            | BlockType::FurnaceLitWest => Self::Metal,
            b if b.is_water() => Self::Water,
            _ => Self::Stone,
        }
    }
}

/// Игровое событие, для которого нужно проиграть звук.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundEvent {
    /// Короткий мягкий удар во время копания (периодически).
    DigHit(Material),
    /// Блок разрушен.
    BlockBreak(Material),
    /// Блок установлен.
    BlockPlace(Material),
    /// Шаг игрока.
    Step(Material),
    /// Взмах руки/инструмента (промах).
    Swing,
    /// Предмет подобран.
    Pickup,
    /// Предмет выброшен (Q).
    DropThrow,
    /// Открыт верстак/печь/сундук.
    ContainerOpen,
    /// Закрыт сундук.
    ContainerClose,
    /// Крафт завершён.
    Craft,
    /// Клик интерфейса.
    UiClick,
    /// Инструмент сломался.
    ToolBreak,
    /// Игрок съел предмет.
    Eat,
    /// Игрок получил урон.
    Hurt,
    /// Приземление после высокого падения.
    FallBig,
    /// Приземление после небольшого падения.
    FallSmall,
}

/// Количество независимых слотов кулдауна (по одному на вариант события).
pub(crate) const SOUND_EVENT_SLOTS: usize = 16;

impl SoundEvent {
    /// Индекс для кулдауна (антиспам одинаковых звуков).
    pub(crate) fn slot(self) -> usize {
        match self {
            Self::DigHit(_) => 0,
            Self::BlockBreak(_) => 1,
            Self::BlockPlace(_) => 2,
            Self::Step(_) => 3,
            Self::Swing => 4,
            Self::Pickup => 5,
            Self::DropThrow => 6,
            Self::ContainerOpen => 7,
            Self::Craft => 8,
            Self::UiClick => 9,
            Self::ToolBreak => 10,
            Self::ContainerClose => 11,
            Self::Eat => 12,
            Self::Hurt => 13,
            Self::FallBig => 14,
            Self::FallSmall => 15,
        }
    }
}

/// Один из скачанных звуковых файлов из каталога `sound/`.
///
/// Файлы встроены в бинарник (`include_bytes!`), поэтому на Android не нужно
/// отдельно распаковывать ресурсы. Никакого синтеза: игра использует только
/// эти записи.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SoundFile {
    GrassStep(u8),
    GrassPlace(u8),
    StonePlace(u8),
    WoodPlace(u8),
    ChestOpen,
    ChestClose(u8),
    Hit(u8),
    FallBig,
    FallSmall,
}

impl SoundFile {
    fn bytes(self) -> &'static [u8] {
        match self {
            Self::GrassStep(1) => include_bytes!("../../sound/grass/grass_step1.ogg"),
            Self::GrassStep(2) => include_bytes!("../../sound/grass/grass_step2.ogg"),
            Self::GrassStep(3) => include_bytes!("../../sound/grass/grass_step3.ogg"),
            Self::GrassStep(4) => include_bytes!("../../sound/grass/grass_step4.ogg"),
            Self::GrassStep(5) => include_bytes!("../../sound/grass/grass_step5.ogg"),
            Self::GrassStep(_) => include_bytes!("../../sound/grass/grass_step6.ogg"),
            Self::GrassPlace(1) => include_bytes!("../../sound/grass/grass_place1.ogg"),
            Self::GrassPlace(2) => include_bytes!("../../sound/grass/grass_place2.ogg"),
            Self::GrassPlace(3) => include_bytes!("../../sound/grass/grass_place3.ogg"),
            Self::GrassPlace(_) => include_bytes!("../../sound/grass/grass_place4.ogg"),
            Self::StonePlace(1) => include_bytes!("../../sound/stone/stone_place1.ogg"),
            Self::StonePlace(2) => include_bytes!("../../sound/stone/stone_place2.ogg"),
            Self::StonePlace(3) => include_bytes!("../../sound/stone/stone_place3.ogg"),
            Self::StonePlace(_) => include_bytes!("../../sound/stone/stone_place4.ogg"),
            Self::WoodPlace(1) => include_bytes!("../../sound/wood/wood_place1.ogg"),
            Self::WoodPlace(2) => include_bytes!("../../sound/wood/wood_place2.ogg"),
            Self::WoodPlace(3) => include_bytes!("../../sound/wood/wood_place3.ogg"),
            Self::WoodPlace(_) => include_bytes!("../../sound/wood/wood_place4.ogg"),
            Self::ChestOpen => include_bytes!("../../sound/chest/open.ogg"),
            Self::ChestClose(1) => include_bytes!("../../sound/chest/close1.ogg"),
            Self::ChestClose(2) => include_bytes!("../../sound/chest/close2.ogg"),
            Self::ChestClose(_) => include_bytes!("../../sound/chest/close3.ogg"),
            Self::Hit(1) => include_bytes!("../../sound/damage/hit1.ogg"),
            Self::Hit(2) => include_bytes!("../../sound/damage/hit2.ogg"),
            Self::Hit(_) => include_bytes!("../../sound/damage/hit3.ogg"),
            Self::FallBig => include_bytes!("../../sound/damage/fallbig.ogg"),
            Self::FallSmall => include_bytes!("../../sound/damage/fallsmall.ogg"),
        }
    }
}

/// Выбирает конкретный скачанный файл для игрового события.
///
/// `variety` — счётчик повторов; он переключает варианты одного и того же
/// материала, чтобы шаги и удары не звучали одинаково.
pub(crate) fn sound_for_event(event: SoundEvent, variety: u32) -> SoundFile {
    // В sound/ есть отдельные записи для травы, камня и дерева. Для остальных
    // материалов и служебных событий берём ближайший по характеру файл.
    fn material_file(material: Material, variety: u32, place: bool) -> SoundFile {
        match material {
            Material::Water | Material::Dirt | Material::Leaf => {
                if place {
                    SoundFile::GrassPlace((variety % 4 + 1) as u8)
                } else {
                    SoundFile::GrassStep((variety % 6 + 1) as u8)
                }
            }
            Material::Stone | Material::Metal => SoundFile::StonePlace((variety % 4 + 1) as u8),
            Material::Wood => SoundFile::WoodPlace((variety % 4 + 1) as u8),
        }
    }

    match event {
        SoundEvent::Step(m) => material_file(m, variety, false),
        SoundEvent::DigHit(m) => material_file(m, variety, false),
        SoundEvent::BlockBreak(m) => material_file(m, variety, true),
        SoundEvent::BlockPlace(m) => material_file(m, variety, true),
        // Взмах — тихий шелест, ближайший по характеру файл.
        SoundEvent::Swing => SoundFile::GrassStep((variety % 6 + 1) as u8),
        SoundEvent::Pickup
        | SoundEvent::DropThrow
        | SoundEvent::Craft
        | SoundEvent::UiClick
        | SoundEvent::Eat => SoundFile::WoodPlace((variety % 4 + 1) as u8),
        SoundEvent::ContainerOpen => SoundFile::ChestOpen,
        SoundEvent::ContainerClose => SoundFile::ChestClose((variety % 3 + 1) as u8),
        SoundEvent::ToolBreak => SoundFile::StonePlace((variety % 4 + 1) as u8),
        SoundEvent::Hurt => SoundFile::Hit((variety % 3 + 1) as u8),
        SoundEvent::FallBig => SoundFile::FallBig,
        SoundEvent::FallSmall => SoundFile::FallSmall,
    }
}

/// Декодированный монофонический звук.
pub(crate) struct DecodedSound {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

/// Декодирует Ogg/Vorbis-файл из `sound/` в моно `f32`-сэмплы.
pub(crate) fn decode(file: SoundFile) -> Option<DecodedSound> {
    let reader = lewton::inside_ogg::OggStreamReader::new(Cursor::new(file.bytes())).ok()?;
    let sample_rate = reader.ident_hdr.audio_sample_rate;
    let channels = reader.ident_hdr.audio_channels.max(1) as usize;
    let mut reader = reader;

    let mut samples = Vec::new();
    while let Ok(Some(packet)) = reader.read_dec_packet_itl() {
        if channels == 1 {
            samples.extend(packet.into_iter().map(|s| s as f32 / 32768.0));
        } else {
            // Сводим многоканальный звук в моно.
            let scale = 1.0 / (32768.0 * channels as f32);
            for frame in packet.chunks_exact(channels) {
                let sum: i32 = frame.iter().map(|&s| s as i32).sum();
                samples.push(sum as f32 * scale);
            }
        }
    }

    if samples.is_empty() {
        return None;
    }
    Some(DecodedSound {
        samples,
        sample_rate,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_events() -> Vec<SoundEvent> {
        let mut events = Vec::new();
        for material in [
            Material::Dirt,
            Material::Stone,
            Material::Wood,
            Material::Leaf,
            Material::Metal,
        ] {
            events.push(SoundEvent::DigHit(material));
            events.push(SoundEvent::BlockBreak(material));
            events.push(SoundEvent::BlockPlace(material));
            events.push(SoundEvent::Step(material));
        }
        events.extend([
            SoundEvent::Swing,
            SoundEvent::Pickup,
            SoundEvent::DropThrow,
            SoundEvent::ContainerOpen,
            SoundEvent::Craft,
            SoundEvent::UiClick,
            SoundEvent::ToolBreak,
            SoundEvent::ContainerClose,
            SoundEvent::Eat,
            SoundEvent::Hurt,
            SoundEvent::FallBig,
            SoundEvent::FallSmall,
        ]);
        events
    }

    fn all_files() -> Vec<SoundFile> {
        let mut files = Vec::new();
        for i in 1..=6 {
            files.push(SoundFile::GrassStep(i));
        }
        for i in 1..=4 {
            files.push(SoundFile::GrassPlace(i));
            files.push(SoundFile::StonePlace(i));
            files.push(SoundFile::WoodPlace(i));
        }
        files.push(SoundFile::ChestOpen);
        for i in 1..=3 {
            files.push(SoundFile::ChestClose(i));
            files.push(SoundFile::Hit(i));
        }
        files.push(SoundFile::FallBig);
        files.push(SoundFile::FallSmall);
        files
    }

    #[test]
    fn every_downloaded_sound_decodes() {
        for file in all_files() {
            let decoded = decode(file).unwrap_or_else(|| panic!("{file:?}: не декодируется"));
            assert!(!decoded.samples.is_empty(), "{file:?}: пустой буфер");
            assert!(decoded.sample_rate > 0, "{file:?}: нулевая частота");
            for (i, s) in decoded.samples.iter().enumerate() {
                assert!(s.is_finite() && s.abs() <= 1.25, "{file:?} sample {i}: {s}");
            }
        }
    }

    #[test]
    fn all_events_resolve_to_a_decodable_sound() {
        for event in all_events() {
            for variety in 0..5 {
                let file = sound_for_event(event, variety);
                let decoded = decode(file).unwrap_or_else(|| {
                    panic!("{event:?} variety {variety}: {file:?} не декодируется")
                });
                assert!(
                    !decoded.samples.is_empty(),
                    "{event:?} variety {variety}: пустой звук"
                );
            }
        }
    }

    #[test]
    fn variety_changes_the_file() {
        assert_ne!(
            sound_for_event(SoundEvent::Step(Material::Wood), 0),
            sound_for_event(SoundEvent::Step(Material::Wood), 1)
        );
        assert_ne!(
            sound_for_event(SoundEvent::ContainerClose, 0),
            sound_for_event(SoundEvent::ContainerClose, 1)
        );
        assert_ne!(
            sound_for_event(SoundEvent::Hurt, 0),
            sound_for_event(SoundEvent::Hurt, 1)
        );
        assert_eq!(sound_for_event(SoundEvent::FallBig, 0), SoundFile::FallBig);
        assert_eq!(
            sound_for_event(SoundEvent::FallSmall, 0),
            SoundFile::FallSmall
        );
    }

    #[test]
    fn material_classification() {
        use crate::block::BlockType;
        assert_eq!(Material::of(BlockType::Grass), Material::Dirt);
        assert_eq!(Material::of(BlockType::Dirt), Material::Dirt);
        assert_eq!(Material::of(BlockType::OakLog), Material::Wood);
        assert_eq!(Material::of(BlockType::Chest), Material::Wood);
        assert_eq!(Material::of(BlockType::Leaves), Material::Leaf);
        assert_eq!(Material::of(BlockType::Torch), Material::Wood);
        assert_eq!(Material::of(BlockType::OakPlanks), Material::Wood);
        assert_eq!(Material::of(BlockType::BirchLog), Material::Wood);
        assert_eq!(Material::of(BlockType::BirchPlanks), Material::Wood);
        assert_eq!(Material::of(BlockType::BirchLeaves), Material::Leaf);
        assert_eq!(Material::of(BlockType::Furnace), Material::Metal);
        assert_eq!(Material::of(BlockType::Stone), Material::Stone);
        assert_eq!(Material::of(BlockType::Air), Material::Stone);
    }
}
