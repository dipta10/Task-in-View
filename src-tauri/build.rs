fn main() {
    pkg_config::Config::new()
        .atleast_version("0.6")
        .probe("gtk-layer-shell-0")
        .expect("install the GTK3 gtk-layer-shell development package");
    tauri_build::build();
}
