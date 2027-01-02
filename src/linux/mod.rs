//! Linux version.
//!
//! `mic-toggle`          runs the tray indicator
//! `mic-toggle toggle`   flips the mute (bind this to F13 in the desktop's shortcuts)
//! `mic-toggle mute` / `unmute` / `status`
//!
//! Wayland does not let an app grab a global key, so the key belongs to the
//! desktop and the indicator simply follows the sound server's state.

mod audio;
mod tray;

use std::io::{BufRead, BufReader};
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixListener};
use std::process::{exit, Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

pub fn main() {
    let arg = std::env::args().nth(1);
    let result = match arg.as_deref() {
        None | Some("tray") => return run_tray(),
        Some("toggle") => audio::toggle(),
        Some("mute") => audio::set_muted(true).map(|_| true),
        Some("unmute") => audio::set_muted(false).map(|_| false),
        Some("status") => audio::is_muted(),
        Some(_) => {
            eprintln!("usage: mic-toggle [tray | toggle | mute | unmute | status]");
            exit(2);
        }
    };
    match result {
        Ok(muted) => println!("{}", if muted { "muted" } else { "live" }),
        Err(err) => {
            eprintln!("mic-toggle: {err}");
            exit(1);
        }
    }
}

fn run_tray() {
    // Holding this socket is the "already running" check; it vanishes with the process.
    let Ok(addr) = SocketAddr::from_abstract_name("mic-toggle-tray") else { return };
    let Ok(_lock) = UnixListener::bind_addr(&addr) else { return };

    let tray = match tray::spawn(audio::is_muted().unwrap_or(false)) {
        Ok(tray) => tray,
        Err(err) => {
            eprintln!("mic-toggle: cannot show the tray icon: {err}");
            exit(1);
        }
    };

    // Follow the sound server, so the icon is right whoever changed the mute.
    loop {
        let child = Command::new("pactl")
            .env("LC_ALL", "C")
            .arg("subscribe")
            .stdout(Stdio::piped())
            .spawn();
        if let Ok(mut child) = child {
            tray.set(audio::is_muted().unwrap_or(false));
            if let Some(stdout) = child.stdout.take() {
                for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                    if !line.contains(" on source #") && !line.contains(" on server") {
                        continue;
                    }
                    let muted = audio::is_muted().unwrap_or(false);
                    // A microphone plugged in while muted starts out muted too.
                    if muted && line.contains("'new'") {
                        let _ = audio::set_muted(true);
                    }
                    tray.set(muted);
                }
            }
            let _ = child.wait();
        }
        // The sound server went away (restart, logout); try again shortly.
        sleep(Duration::from_secs(2));
    }
}
