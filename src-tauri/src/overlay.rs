use gtk::{cairo, gdk, glib, pango, prelude::*};
use std::{cell::Cell, ffi::c_int, time::Duration};

const FADE_TIME_MS: u32 = 160;
const LAYER_OVERLAY: c_int = 3;
const SCREEN_EDGES: [c_int; 4] = [0, 1, 2, 3]; // Left, right, top, bottom.
const KEYBOARD_NONE: c_int = 0;
const KEYBOARD_EXCLUSIVE: c_int = 1;

// The app already links to GTK3 through Tauri. These are the gtk-layer-shell
// functions it needs to give a GtkWindow the Wayland layer-surface role.
unsafe extern "C" {
    fn gtk_layer_is_supported() -> glib::ffi::gboolean;
    fn gtk_layer_init_for_window(window: *mut gtk::ffi::GtkWindow);
    fn gtk_layer_set_namespace(window: *mut gtk::ffi::GtkWindow, name: *const std::ffi::c_char);
    fn gtk_layer_set_layer(window: *mut gtk::ffi::GtkWindow, layer: c_int);
    fn gtk_layer_set_anchor(
        window: *mut gtk::ffi::GtkWindow,
        edge: c_int,
        anchor: glib::ffi::gboolean,
    );
    fn gtk_layer_set_exclusive_zone(window: *mut gtk::ffi::GtkWindow, zone: c_int);
    fn gtk_layer_set_keyboard_mode(window: *mut gtk::ffi::GtkWindow, mode: c_int);
}

pub fn check_supported() -> Result<(), String> {
    // SAFETY: Tauri has initialized GTK and dispatches this command on its GTK thread.
    if unsafe { gtk_layer_is_supported() } != glib::ffi::GFALSE {
        Ok(())
    } else {
        Err(
            "The overlay needs a Wayland compositor that supports layer-shell, such as Hyprland."
                .into(),
        )
    }
}

#[derive(Default)]
pub struct ReminderOverlay {
    window: Option<gtk::Window>,
    dismiss_on_escape: bool,
}

impl ReminderOverlay {
    pub fn set_dismiss_on_escape(&mut self, enabled: bool) {
        self.dismiss_on_escape = enabled;
        if let Some(window) = self.window.as_ref().filter(|window| window.is_visible()) {
            set_keyboard_mode(window, enabled);
        }
    }

    pub fn show(&mut self, title: &str, duration: Duration) -> Result<(), String> {
        check_supported()?;
        self.dismiss();

        let window = gtk::Window::new(gtk::WindowType::Toplevel);
        let visual = gtk::prelude::WidgetExt::screen(&window)
            .and_then(|screen| screen.rgba_visual())
            .ok_or("Could not create a transparent reminder overlay.")?;
        window.set_visual(Some(&visual));
        window.set_app_paintable(true);
        window.set_decorated(false);

        // SAFETY: `window` is a live, unrealized GtkWindow on the GTK thread.
        // Omitting the output lets Hyprland use the focused monitor each time.
        unsafe {
            let raw = window.as_ptr();
            gtk_layer_init_for_window(raw);
            gtk_layer_set_namespace(raw, c"task-reminder".as_ptr());
            gtk_layer_set_layer(raw, LAYER_OVERLAY);
            for edge in SCREEN_EDGES {
                gtk_layer_set_anchor(raw, edge, glib::ffi::GTRUE);
            }
            gtk_layer_set_exclusive_zone(raw, -1);
        }
        set_keyboard_mode(&window, self.dismiss_on_escape);
        window.connect_key_press_event(|window, event| {
            if window.accepts_focus() && event.keyval() == gdk::keys::constants::Escape {
                window.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });

        let label = gtk::Label::new(Some(title));
        label.set_line_wrap(true);
        label.set_line_wrap_mode(gtk::pango::WrapMode::WordChar);
        label.set_max_width_chars(24);
        label.set_justify(gtk::Justification::Center);
        label.set_halign(gtk::Align::Center);
        label.set_valign(gtk::Align::Center);
        label.set_margin_start(20);
        label.set_margin_end(20);
        label.style_context().add_class("reminder-title");

        let shade = gtk::Box::new(gtk::Orientation::Vertical, 0);
        shade.style_context().add_class("reminder-shade");

        let title_size = Cell::new(0);
        let title_label = label.clone();
        shade.connect_size_allocate(move |_, area| {
            let size = (area.width().min(area.height()) / 15).clamp(1, 56);
            if title_size.replace(size) != size {
                let attributes = pango::AttrList::new();
                attributes.insert(pango::AttrSize::new_size_absolute(size * pango::SCALE));
                title_label.set_attributes(Some(&attributes));
            }
        });

        // Overlay children don't contribute to the window's requested size.
        // This keeps wrapped text from making the surface taller than the output.
        let centered = gtk::Overlay::new();
        centered.add(&shade);
        centered.add_overlay(&label);

        let css = gtk::CssProvider::new();
        css.load_from_data(include_bytes!("overlay.css"))
            .map_err(|error| format!("Could not style the reminder overlay. {error}"))?;
        for context in [label.style_context(), shade.style_context()] {
            context.add_provider(&css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }

        let content = gtk::Revealer::new();
        content.set_transition_type(gtk::RevealerTransitionType::Crossfade);
        content.set_transition_duration(FADE_TIME_MS);
        content.add(&centered);
        window.add(&content);

        // An empty input region passes pointer events to the surface underneath.
        window.input_shape_combine_region(Some(&cairo::Region::create()));
        window.show_all();
        content.set_reveal_child(true);

        // Weak references allow Stop and a new reminder to close this surface early.
        let old_content = content.downgrade();
        glib::timeout_add_local_once(duration, move || {
            if let Some(content) = old_content.upgrade() {
                content.set_reveal_child(false);
            }
        });
        let old_window = window.downgrade();
        glib::timeout_add_local_once(
            duration + Duration::from_millis(FADE_TIME_MS.into()),
            move || {
                if let Some(window) = old_window.upgrade().filter(|window| window.is_visible()) {
                    window.close();
                }
            },
        );

        self.window = Some(window);
        Ok(())
    }

    pub fn dismiss(&mut self) {
        if let Some(window) = self.window.take() {
            window.close();
        }
    }
}

fn set_keyboard_mode(window: &gtk::Window, dismiss_on_escape: bool) {
    window.set_accept_focus(dismiss_on_escape);
    let mode = if dismiss_on_escape {
        KEYBOARD_EXCLUSIVE
    } else {
        KEYBOARD_NONE
    };
    // SAFETY: All callers run on the GTK thread with a layer-shell window.
    unsafe { gtk_layer_set_keyboard_mode(window.as_ptr(), mode) };
}
