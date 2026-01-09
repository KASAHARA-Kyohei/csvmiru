mod app;
mod commands;
mod csv_data;
mod fonts;
mod view;

use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("csvmiru"),
        ..Default::default()
    };

    let path_arg = std::env::args_os().nth(1).map(PathBuf::from);

    eframe::run_native(
        "csvmiru",
        options,
        Box::new(move |cc| {
            let font_warning = fonts::setup_fonts(&cc.egui_ctx).err();
            Ok(Box::new(app::CsvmiruApp::new(path_arg.clone(), font_warning)))
        }),
    )
}
