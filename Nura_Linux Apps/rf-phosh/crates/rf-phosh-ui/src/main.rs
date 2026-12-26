mod app;
mod dialogs;
mod pane;
mod preview;
mod tabs;
mod treemap;

use gtk4::gdk::Display;
use gtk4::prelude::*;
use gtk4::{CssProvider, STYLE_PROVIDER_PRIORITY_APPLICATION};
use libadwaita as adw;

const APP_ID: &str = "org.rfphosh.FileManager";

fn main() {
    let app = adw::Application::builder().application_id(APP_ID).build();

    app.connect_startup(|_| {
        load_minimal_css();
    });

    app.connect_activate(|app| {
        app::build_main_window(app);
    });

    app.run();
}

fn load_minimal_css() {
    let provider = CssProvider::new();
    provider.load_from_data(include_str!("style.css"));
    if let Some(display) = Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}
