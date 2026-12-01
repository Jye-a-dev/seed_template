mod components;
mod config;
mod features;
mod utils;

use seed::prelude::*;

use crate::features::example::components::example_panel::view_example_panel;
use crate::features::example::services::example_store::{update_example, ExampleModel};

#[wasm_bindgen(start)]
pub fn start() {
    App::start(
        "app",
        ExampleModel::init,
        update_example,
        view_example_panel,
    );
}
