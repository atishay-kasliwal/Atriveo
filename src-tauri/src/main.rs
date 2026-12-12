#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Restricted thumbnail helper: decode one image and exit, before any
    // app or webview code runs.
    if std::env::args().nth(1).as_deref() == Some(atriveo_lib::decoder::HELPER_ARG) {
        atriveo_lib::decoder::helper_main();
    }
    atriveo_lib::run();
}
