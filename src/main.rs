#![allow(dead_code)]

mod app;
mod feed;
mod models;
mod storage;
mod ui;

use adw::prelude::*;

fn main() {
    env_logger::init();

    let application = adw::Application::builder()
        .application_id("com.rustyrss.app")
        .build();

    application.connect_activate(|app| {
        gtk::Window::set_default_icon_name("rustyrss");
        app::activate(app);
    });

    application.run();
}
