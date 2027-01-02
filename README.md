# Mic Toggle

A tiny background app for Windows and Linux that mutes and unmutes the microphone
for the whole system with one key.

- Press **F13** anywhere to toggle the mute.
- A tray icon shows the state: green = live, red = muted.
- Click the tray icon to toggle or exit.
- No window, no settings. One small program written in Rust.

It mutes every active recording device at once, so it works no matter which
microphone an app has selected.

## Why F13?

No normal keyboard has an F13 key, so it never clashes with other shortcuts.
Programmable keyboards can send it from any key or key combination.

### Keychron (Launcher)

1. Connect the keyboard by USB cable and open <https://launcher.keychron.com> in Chrome or Edge.
2. In the keymap, select the Fn layer (layer 3 when the side switch is on Windows).
3. Click the key you want (for example Space, giving **Fn + Space**) and assign `F13`.

The mapping is stored in the keyboard, so it also works wirelessly afterwards.

## Windows

Requires [Rust](https://rustup.rs).

```
cargo build --release
```

The app is `target\release\mic-toggle.exe`. To start it with Windows, press `Win + R`,
run `shell:startup`, and put a shortcut to `mic-toggle.exe` in that folder.

Left-click the tray icon to toggle, right-click it to exit.

## Linux

Requires [Rust](https://rustup.rs) and `pactl` (works with PipeWire and PulseAudio).

```
./install.sh
```

This builds the app and installs it for your user only (no root):

- `~/.local/bin/mic-toggle`, a "Mic Toggle" entry in the app launcher, and start at login.
- A panel indicator: a green microphone while live, a red struck-through one while muted.
  Its menu toggles the mute or exits. On GNOME the indicator needs the
  [AppIndicator extension](https://extensions.gnome.org/extension/615/appindicator-support/);
  KDE and most other desktops show it as is.
- On GNOME, F13 (which Linux calls `XF86Tools`) is bound to `mic-toggle toggle`. GNOME
  normally opens Settings on that key, so the installer turns that off.

On other desktops, bind F13 to `mic-toggle toggle` in the keyboard shortcut settings.
Wayland does not let apps grab keys themselves, which is why the desktop owns the shortcut.

`mic-toggle mute`, `unmute` and `status` also exist for scripts. `./uninstall.sh` removes
everything again.

## Project layout

| File | Purpose |
|---|---|
| `src/main.rs` | Picks the Windows or Linux version |
| `src/win/mod.rs` | Hidden window, global hotkey, message loop |
| `src/win/audio.rs` | Reads and sets the microphone mute state |
| `src/win/tray.rs` | Tray icon, tooltip and right-click menu |
| `src/linux/mod.rs` | Commands, and the loop that follows the sound server |
| `src/linux/audio.rs` | Reads and sets the microphone mute state with `pactl` |
| `src/linux/tray.rs` | Panel indicator, its icons and menu |
| `install.sh`, `uninstall.sh` | Linux install and removal |

## License

[MIT](LICENSE)
