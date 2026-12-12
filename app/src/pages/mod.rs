//! Screens for the Camera, Looks, Recipes, Modules and Settings tabs, and
//! the alerts of the app.

mod alerts;
mod camera;
mod cover_editor;
pub mod grkit_settings;
mod kit;
pub(crate) mod look_add;
pub(crate) mod look_pages;
mod looks;
mod module_pages;
mod modules;
mod page_scroll;
pub(crate) mod phone;
mod photo_viewer;
mod recipe_new;
pub(crate) mod recipe_pages;
mod recipe_text;
mod recipes;
mod settings;
mod share;
mod sheets;
mod software;

pub use alerts::{ask_cancel_update, hud_words, present_alerts};
pub use camera::camera_root;
pub use cover_editor::{CoverTarget, cover_page};
pub use look_add::{add_page, unlock_page};
#[cfg(demo)]
pub use look_pages::confirm_delete;
pub use look_pages::{import_page, look_page};
pub use looks::looks_root;
#[cfg(demo)]
pub use module_pages::value_menu;
pub use module_pages::{module_options_page, module_page};
pub use modules::modules_page;
pub use page_scroll::{FollowedScroll, page_scroll};
pub use photo_viewer::look_photo_page;
pub use recipe_new::new_recipe_page;
pub use recipe_pages::{preset_page, presets_page, recipe_page};
#[cfg(demo)]
pub use recipes::confirm_delete_recipe;
pub use recipes::recipes_root;
pub use settings::{confirm_disconnect, confirm_power_off, saved_cameras_page, settings_root};
pub use share::{shared_page, text_recipes_page};
pub use sheets::overlay;
pub use software::{release_history_page, software_page};

/// The camera firmware as the pages show it: a dash for a camera that did
/// not name it.
fn firmware_text(firmware: Option<&str>) -> String {
    firmware.unwrap_or("—").to_owned()
}
