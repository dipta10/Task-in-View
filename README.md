# Task in View

Task in View shows your current task in the middle of the focused monitor on Hyprland. The title stays on screen for a duration you choose, then fades. Mouse input passes through the banner, and keyboard focus stays with your app by default.

## Build and run a Linux release

Install Rust, the [Tauri Linux prerequisites](https://v2.tauri.app/start/prerequisites/#linux), and the GTK3 `gtk-layer-shell` development package. The package is `gtk-layer-shell` on Arch and Manjaro, `libgtk-layer-shell-dev` on Debian and Ubuntu, and `gtk-layer-shell-devel` on Fedora. The tray also needs GTK3 AppIndicator support, such as `libayatana-appindicator` on Manjaro.

From the repository root, build the release and copy it to a named executable.

```sh
cargo build --release --locked --features custom-protocol --manifest-path src-tauri/Cargo.toml
install -Dm755 -s src-tauri/target/release/reminder src-tauri/target/linux/task-in-view
```

Run the executable in your Hyprland session. The release embeds the app UI, so you can run it directly whenever you need it.

```sh
GDK_BACKEND=wayland ./src-tauri/target/linux/task-in-view
```

## Install for your user and launch from Rofi

Download the Linux x86-64 `task-in-view` executable from the [latest GitHub release](https://github.com/dipta10/Task-in-View/releases/latest) and place it in the repository root. Then run the block below from that directory to install the executable, icon, and desktop entry for your user. No `sudo` is needed.

If you built the app from source instead, replace `./task-in-view` in the `install` command with `src-tauri/target/linux/task-in-view`.

```sh
(
  set -eu
  app_bin="$HOME/.local/bin/task-in-view"
  app_data_dir="${XDG_DATA_HOME:-$HOME/.local/share}"

  install -Dm755 ./task-in-view "$app_bin"
  install -Dm644 src-tauri/icons/icon.png \
    "$app_data_dir/icons/hicolor/64x64/apps/task-in-view.png"
  install -d "$app_data_dir/applications"

  cat > "$app_data_dir/applications/task-in-view.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Task in View
Comment=Show a recurring reminder of your current task
Exec=env GDK_BACKEND=wayland "$app_bin"
TryExec=$app_bin
Icon=task-in-view
Terminal=false
Categories=Utility;
EOF
)
```

In your Hyprland session, open Rofi with `rofi -show drun`, search for **Task in View**, and press Enter. Use `drun` (desktop apps), not `run`, to find it by name.

## Install on Manjaro or Arch Linux

If you have the x86-64 package in `src-tauri/target/linux`, install it from the repository root, then open **Task in View** from your app launcher.

```sh
sudo pacman -U ./src-tauri/target/linux/task-in-view-0.1.0-1-x86_64.pkg.tar.zst
```

<details>
<summary>Build the x86-64 package locally</summary>

Complete the release build above first. With `base-devel` and the app's runtime dependencies installed, run this block from the repository root. It creates the package in `src-tauri/target/linux`.

```sh
(
  set -eu
  output="$PWD/src-tauri/target/linux"
  package_dir=$(mktemp -d)
  trap 'rm -r -- "$package_dir"' EXIT
  cp "$output/task-in-view" "$package_dir/"
  cp src-tauri/icons/icon.png "$package_dir/"
  cd "$package_dir"

  cat > task-in-view.desktop <<'EOF'
[Desktop Entry]
Type=Application
Name=Task in View
Comment=Show a recurring reminder of the task you are working on
Exec=env GDK_BACKEND=wayland task-in-view
Icon=task-in-view
Terminal=false
Categories=Utility;
EOF

  cat > PKGBUILD <<'EOF'
pkgname=task-in-view
pkgver=0.1.0
pkgrel=1
pkgdesc='A focused task reminder for Hyprland'
arch=('x86_64')
url='https://github.com/dipta10/Task-in-View'
depends=('gtk3' 'gtk-layer-shell' 'webkit2gtk-4.1' 'libayatana-appindicator')
options=('!strip' '!debug')

package() {
  install -Dm755 "$startdir/task-in-view" "$pkgdir/usr/bin/task-in-view"
  install -Dm644 "$startdir/task-in-view.desktop" "$pkgdir/usr/share/applications/task-in-view.desktop"
  install -Dm644 "$startdir/icon.png" "$pkgdir/usr/share/icons/hicolor/64x64/apps/task-in-view.png"
}
EOF

  PKGDEST="$output" makepkg --config /etc/makepkg.conf --nosign
)
```

</details>

## Run from source

From this directory, run the app in your Hyprland session.

```sh
GDK_BACKEND=wayland cargo run --locked --manifest-path src-tauri/Cargo.toml
```

## Use Task in View

Add a task, set an interval in minutes, and choose **Start**. **Show reminder for** controls how long the overlay stays visible in seconds, with a default of 2.5. **Preview** shows it immediately using that duration. The task list, selected task, interval, and duration are saved locally.

Check **Press Esc to dismiss** to close a visible preview or reminder early. The banner takes keyboard focus while visible when this option is enabled. Dismissing it leaves the timer running, and the checkbox setting is saved locally.

With a system tray available, closing the window sends the app to the tray and keeps the timer running. Use **Open Task in View** in the tray menu to reopen it, **Stop** in the window to end the timer, or **Quit** in the tray menu to exit. Without a tray, closing the window exits the app. On Hyprland, you can use Waybar with the [`tray` module](https://github.com/Alexays/Waybar/wiki/Module%3A-Tray) enabled.
