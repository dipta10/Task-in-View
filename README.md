# Reminder

Reminder shows your current task in the middle of the focused monitor on Hyprland. The title stays on screen for about 2½ seconds, then fades. Your mouse and keyboard keep working in the app underneath.

## Run on Hyprland

Install Rust, the [Tauri Linux prerequisites](https://v2.tauri.app/start/prerequisites/#linux), and the GTK3 `gtk-layer-shell` development package. The package is `gtk-layer-shell` on Arch, `libgtk-layer-shell-dev` on Debian and Ubuntu, and `gtk-layer-shell-devel` on Fedora.

From this directory, run the app in your Hyprland session.

```sh
GDK_BACKEND=wayland cargo run --locked --manifest-path src-tauri/Cargo.toml
```

Add a task, set an interval in minutes, and choose **Start**. **Preview** shows the overlay immediately. The timer keeps running when you minimize the window or switch workspaces. **Stop** or quitting the app ends the timer. The task list, selected task, and interval are saved locally.
