#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    println!(
        "{} v{} by {}",
        ram_ds4n::APP_NAME,
        ram_ds4n::APP_VERSION,
        ram_ds4n::APP_CREDIT
    );
}
