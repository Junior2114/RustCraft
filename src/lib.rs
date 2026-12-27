mod app;
pub mod audio;
mod gameplay;
mod lighting;
mod render;
mod ui;
mod world;

pub mod config;
pub mod constants;
pub mod errors;
pub mod logging;
pub mod validation;

pub use gameplay::{
    block, chat, chest, crafting, dropped_items, furnace, game, items, mobs, player,
};
pub use render::{
    assets, camera, chest_model, cube, first_person_hand, gpu, mesh_builder, particles, pipelines,
    renderer, steve, texture,
};
pub use ui::{hud, inventory_ui, main_menu, pause_menu, touch_controls, ui_widgets};
pub use world::{chunk, noise, save};

use app::App;
use winit::event_loop::EventLoop;

#[cfg(target_os = "android")]
use winit::event_loop::ControlFlow;

/// Параметры запуска из командной строки (десктоп).
#[derive(Debug, Clone, Copy, Default)]
pub struct LaunchOptions {
    /// `--no-audio`: не открывать аудиоустройство.
    pub audio_disabled: bool,
    /// `--help` / `-h`: напечатать справку и выйти.
    pub show_help: bool,
}

/// Разбор аргументов командной строки. Неизвестные флаги игнорируются.
pub fn parse_launch_options() -> LaunchOptions {
    let mut opts = LaunchOptions::default();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--no-audio" => opts.audio_disabled = true,
            "--help" | "-h" | "help" => opts.show_help = true,
            _ => {}
        }
    }
    opts
}

const HELP_TEXT: &str = "\
RustCraft — воксельная игра на Rust (wgpu)

Использование:
  rustcraft [ОПЦИИ]

Опции:
  --no-audio    Отключить звук (не открывать аудиоустройство)
  --help, -h    Показать эту справку

Управление: WASD/мышь — движение и обзор, ЛКМ — добыть блок,
ПКМ — поставить блок/открыть верстак, печь или сундук, E — инвентарь,
T — чат, / — чат с командой, Tab — автодополнение, ↑/↓ — история,
F3 — отладочный экран (координаты), F3+G — режим игры, F3+T — время суток,
Esc — пауза. Громкость меняется в паузе (Настройки → Звук).
Команды: /gamemode <режим>, /tp <x> <y> <z>, /give <предмет> [кол-во],
/seed, /time set <day|noon|night|midnight|sunrise|sunset|тики>.
";

/// Запуск с параметрами из командной строки.
pub fn run_with_options(opts: LaunchOptions) {
    if opts.show_help {
        println!("{HELP_TEXT}");
        return;
    }
    save::init_storage_dir(std::path::PathBuf::from("."));
    let event_loop = EventLoop::new().expect("Не удалось создать EventLoop");
    let mut app = App::new(opts.audio_disabled);
    event_loop
        .run_app(&mut app)
        .expect("Ошибка выполнения цикла событий winit");
}

#[cfg(not(target_os = "android"))]
pub fn run_desktop() {
    run_with_options(parse_launch_options());
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    if let Some(path) = app.internal_data_path() {
        save::init_storage_dir(path);
    }
    let event_loop = EventLoop::builder()
        .with_android_app(app)
        .build()
        .expect("Не удалось создать EventLoop на Android");
    event_loop.set_control_flow(ControlFlow::Poll);
    // На Android командной строки нет: звук включён (громкость 0..1 — в настройках).
    let mut app = App::new(false);
    event_loop
        .run_app(&mut app)
        .expect("Ошибка выполнения цикла событий winit");
}
