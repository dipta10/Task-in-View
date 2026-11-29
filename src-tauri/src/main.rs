mod overlay;
mod settings;
mod tray;

use gtk::glib;
use settings::{Settings, SettingsFile, default_duration_ms, validate_duration, validate_title};
use std::{cell::RefCell, time::Duration};
use tauri::{AppHandle, Emitter, Manager, State};

struct ReminderRuntime {
    repeat: Option<glib::SourceId>,
    overlay: overlay::ReminderOverlay,
    duration: Duration,
}

impl Default for ReminderRuntime {
    fn default() -> Self {
        Self {
            repeat: None,
            overlay: overlay::ReminderOverlay::default(),
            duration: Duration::from_millis(u64::from(default_duration_ms())),
        }
    }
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
fn preview_reminder(
    title: String,
    duration_ms: u16,
    dismiss_on_escape: bool,
) -> Result<(), String> {
    validate_title(&title)?;
    let duration = validate_duration(duration_ms)?;
    REMINDER.with_borrow_mut(|runtime| {
        runtime.overlay.set_dismiss_on_escape(dismiss_on_escape);
        runtime.overlay.show(&title, duration)
    })
}

#[tauri::command]
fn set_dismiss_on_escape(enabled: bool) {
    REMINDER.with_borrow_mut(|runtime| runtime.overlay.set_dismiss_on_escape(enabled));
}

#[tauri::command]
fn set_overlay_duration(duration_ms: u16) -> Result<(), String> {
    let duration = validate_duration(duration_ms)?;
    REMINDER.with_borrow_mut(|runtime| runtime.duration = duration);
    Ok(())
}

#[tauri::command]
fn start_reminders(
    title: String,
    minutes: u16,
    duration_ms: u16,
    dismiss_on_escape: bool,
    app: AppHandle,
) -> Result<(), String> {
    validate_title(&title)?;
    settings::validate_interval(minutes)?;
    let duration = validate_duration(duration_ms)?;
    overlay::check_supported()?;

    let interval = Duration::from_secs(u64::from(minutes) * 60);
    REMINDER.with_borrow_mut(|runtime| {
        if let Some(repeat) = runtime.repeat.take() {
            repeat.remove();
        }
        runtime.duration = duration;
        runtime.overlay.set_dismiss_on_escape(dismiss_on_escape);
        runtime.repeat = Some(glib::timeout_add_local(interval, move || {
            REMINDER.with_borrow_mut(|runtime| {
                match runtime.overlay.show(&title, runtime.duration) {
                    Ok(()) => glib::ControlFlow::Continue,
                    Err(error) => {
                        runtime.repeat = None;
                        let _ = app.emit("reminder-error", error);
                        glib::ControlFlow::Break
                    }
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
            tray::install(app)?;
            Ok(())
        })
        .on_window_event(tray::hide_on_close)
        .invoke_handler(tauri::generate_handler![
            load_settings,
            save_settings,
            start_reminders,
            stop_reminders,
            preview_reminder,
            set_overlay_duration,
            set_dismiss_on_escape
        ])
        .run(tauri::generate_context!())
        .expect("could not run Task in View");
}
