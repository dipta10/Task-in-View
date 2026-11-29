mod overlay;
mod settings;

use gtk::glib;
use settings::{Settings, SettingsFile, validate_title};
use std::{cell::RefCell, time::Duration};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Default)]
struct ReminderRuntime {
    repeat: Option<glib::SourceId>,
    overlay: overlay::ReminderOverlay,
}

thread_local! {
    // Synchronous Tauri commands and these GLib callbacks run on the GTK thread.
    static REMINDER: RefCell<ReminderRuntime> = RefCell::default();
}

#[tauri::command]
fn load_settings(file: State<'_, SettingsFile>) -> Result<Settings, String> {
    file.load()
}

#[tauri::command]
fn save_settings(settings: Settings, file: State<'_, SettingsFile>) -> Result<(), String> {
    file.save(&settings)
}

#[tauri::command]
fn preview_reminder(title: String) -> Result<(), String> {
    validate_title(&title)?;
    REMINDER.with_borrow_mut(|runtime| runtime.overlay.show(&title))
}

#[tauri::command]
fn start_reminders(title: String, minutes: u16, app: AppHandle) -> Result<(), String> {
    validate_title(&title)?;
    settings::validate_interval(minutes)?;
    overlay::check_supported()?;

    let interval = Duration::from_secs(u64::from(minutes) * 60);
    REMINDER.with_borrow_mut(|runtime| {
        if let Some(repeat) = runtime.repeat.take() {
            repeat.remove();
        }
        runtime.repeat = Some(glib::timeout_add_local(interval, move || {
            REMINDER.with_borrow_mut(|runtime| match runtime.overlay.show(&title) {
                Ok(()) => glib::ControlFlow::Continue,
                Err(error) => {
                    runtime.repeat = None;
                    let _ = app.emit("reminder-error", error);
                    glib::ControlFlow::Break
                }
            })
        }));
    });
    Ok(())
}

#[tauri::command]
fn stop_reminders() {
    REMINDER.with_borrow_mut(|runtime| {
        if let Some(repeat) = runtime.repeat.take() {
            repeat.remove();
        }
        runtime.overlay.dismiss();
    });
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(SettingsFile::new(app.path().app_config_dir()?));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_settings,
            save_settings,
            start_reminders,
            stop_reminders,
            preview_reminder
        ])
        .run(tauri::generate_context!())
        .expect("could not run Reminder");
}
