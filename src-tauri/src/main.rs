// Prevents an extra console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use agenthub_lib::infrastructure::{acp, hub_server};

fn main() {
    let mut arguments = std::env::args_os().skip(1);
    let result = match arguments
        .next()
        .as_ref()
        .and_then(|command| command.to_str())
    {
        Some("mcp") => hub_server::relay().map(|()| 0),
        Some("run-in") => acp::run_in(arguments),
        _ => return agenthub_lib::run(),
    };
    let code = result.unwrap_or_else(|error| {
        eprintln!("{error}");
        1
    });
    std::process::exit(code);
}
