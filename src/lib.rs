mod app;
mod gameplay;
mod lighting;
mod render;
mod ui;
mod world;

pub use gameplay::{block, crafting, dropped_items, furnace, game, items, player};
pub use render::{
    assets, camera, cube, first_person_hand, gpu, mesh_builder, particles, pipelines, renderer,
    steve, texture,
};
pub use ui::{hud, inventory_ui, pause_menu, touch_controls, ui_widgets};
pub use world::{chunk, noise, save};

use app::App;
use winit::event_loop::{ControlFlow, EventLoop};

fn run_event_loop(event_loop: EventLoop<()>) {
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App::default();
    event_loop.run_app(&mut app).unwrap();
}

#[cfg(not(target_os = "android"))]
pub fn run_desktop() {
    save::init_storage_dir(std::path::PathBuf::from("."));
    let event_loop = EventLoop::new().unwrap();
    run_event_loop(event_loop);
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
        .unwrap();
    run_event_loop(event_loop);
}