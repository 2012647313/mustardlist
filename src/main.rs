mod account;
mod app;
mod domain;
mod storage;
mod theme;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Mustardlist")
            .with_app_id("com.mustardlist.desktop")
            .with_inner_size([1050.0, 650.0])
            .with_min_inner_size([820.0, 520.0]),
        centered: true,
        ..eframe::NativeOptions::default()
    };

    eframe::run_native(
        "Mustardlist",
        options,
        Box::new(|creation_context| Ok(Box::new(app::Mustardlist::new(creation_context)))),
    )
}
