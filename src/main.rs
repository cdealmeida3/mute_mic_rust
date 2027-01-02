//! Mic Toggle: one key mutes or unmutes every microphone, and a tray icon shows the state.
//!
//! Windows: the app itself listens for F13.
//! Linux: the desktop binds F13 to `mic-toggle toggle`, and `mic-toggle` with no
//! arguments runs the tray indicator.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod win;

fn main() {
    #[cfg(windows)]
    win::main();
    #[cfg(target_os = "linux")]
    linux::main();
}
