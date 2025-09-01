use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

pub use models::*;

#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::Intent;
#[cfg(mobile)]
use mobile::Intent;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the intent APIs.
pub trait IntentExt<R: Runtime> {
    fn intent(&self) -> &Intent<R>;
}

impl<R: Runtime, T: Manager<R>> crate::IntentExt<R> for T {
    fn intent(&self) -> &Intent<R> {
        self.state::<Intent<R>>().inner()
    }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("intent")
        .invoke_handler(tauri::generate_handler![commands::open_intent])
        .setup(|app, api| {
            #[cfg(mobile)]
            let intent = mobile::init(app, api)?;
            #[cfg(desktop)]
            let intent = desktop::init(app, api)?;
            app.manage(intent);
            Ok(())
        })
        .build()
}
