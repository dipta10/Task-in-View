# Task in View

Task in View shows your current task in the middle of the focused monitor on Hyprland. The title stays on screen for a duration you choose, then fades. Mouse input passes through the banner, and keyboard focus stays with your app by default.

## Run on Hyprland

Install Rust, the [Tauri Linux prerequisites](https://v2.tauri.app/start/prerequisites/#linux), and the GTK3 `gtk-layer-shell` development package. The package is `gtk-layer-shell` on Arch, `libgtk-layer-shell-dev` on Debian and Ubuntu, and `gtk-layer-shell-devel` on Fedora.

From this directory, run the app in your Hyprland session.

```sh
GDK_BACKEND=wayland cargo run --locked --manifest-path src-tauri/Cargo.toml
```

Add a task, set an interval in minutes, and choose **Start**. **Show reminder for** controls how long the overlay stays visible in seconds, with a default of 2.5. **Preview** shows it immediately using that duration. The task list, selected task, interval, and duration are saved locally.

Check **Press Esc to dismiss** to close a visible preview or reminder early. The banner takes keyboard focus while visible when this option is enabled. Dismissing it leaves the timer running, and the checkbox setting is saved locally.

With a system tray available, closing the window sends the app to the tray and keeps the timer running. Use **Open Task in View** in the tray menu to reopen it, **Stop** in the window to end the timer, or **Quit** in the tray menu to exit. Without a tray, closing the window exits the app. On Hyprland, you can use Waybar with the [`tray` module](https://github.com/Alexays/Waybar/wiki/Module%3A-Tray) enabled.
