mod config;
mod focus;
mod fuzzy;
mod hotkey;
mod instance;
mod launch;
mod launcher;
mod paths;
mod projects;
mod tray;
mod ui;

use eframe::egui;
use launcher::Launcher;

fn main() -> eframe::Result {
    let Some(instance) = instance::acquire_or_signal() else {
        return Ok(());
    };

    let config = config::load_config();
    let window_size = egui::vec2(config.window_size[0], config.window_size[1]);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(window_size)
            .with_min_inner_size([420.0, 320.0]),
        ..Default::default()
    };
    eframe::run_native(
        "goto",
        options,
        Box::new(move |cc| Ok(Box::new(Launcher::new(cc, config, instance)))),
    )
}
