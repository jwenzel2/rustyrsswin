use adw::prelude::*;

use crate::storage::database;
use crate::ui;

pub fn activate(app: &adw::Application) {
    database::init_db().expect("Failed to initialize database");

    let window = ui::window::build_window(app);
    window.present();
}
