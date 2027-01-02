//! Reads and sets the microphone mute state through `pactl`, which talks to
//! both PipeWire and PulseAudio.

use std::io;
use std::process::Command;

fn pactl(args: &[&str]) -> io::Result<String> {
    let out = Command::new("pactl").env("LC_ALL", "C").args(args).output()?;
    if !out.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&out.stderr).trim().to_string()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Every recording device, leaving out the "monitor" loopbacks of the outputs.
fn microphones() -> io::Result<Vec<String>> {
    Ok(pactl(&["list", "short", "sources"])?
        .lines()
        .filter_map(|line| line.split('\t').nth(1))
        .filter(|name| !name.ends_with(".monitor"))
        .map(str::to_string)
        .collect())
}

/// Whether the default recording device is muted.
pub fn is_muted() -> io::Result<bool> {
    Ok(pactl(&["get-source-mute", "@DEFAULT_SOURCE@"])?.contains("yes"))
}

/// Mutes or unmutes every recording device, so it does not matter which
/// microphone an app has picked.
pub fn set_muted(mute: bool) -> io::Result<()> {
    let flag = if mute { "1" } else { "0" };
    for mic in microphones()? {
        let _ = pactl(&["set-source-mute", &mic, flag]);
    }
    Ok(())
}

/// Flips the mute state and returns the new one.
pub fn toggle() -> io::Result<bool> {
    let mute = !is_muted()?;
    set_muted(mute)?;
    Ok(mute)
}
