// Prevents an extra console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        if let Err(error) = agenthub_lib::infrastructure::hub_server::relay() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }
    agenthub_lib::run()
}
