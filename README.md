# Mic Toggle

A tiny Windows background app that mutes and unmutes the microphone for the whole
system with one key.

- Press **F13** anywhere to toggle the mute.
- A tray icon shows the state: green dot = live, red dot = muted.
- Left-click the tray icon to toggle, right-click it to exit.
- No window, no settings, no installer. One small `.exe` written in Rust.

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

## Build

Requires [Rust](https://rustup.rs).

```
cargo build --release
```

The app is `target\release\mic-toggle.exe`.

## Start with Windows

Press `Win + R`, run `shell:startup`, and put a shortcut to `mic-toggle.exe` in that folder.

## Project layout

| File | Purpose |
|---|---|
| `src/main.rs` | Hidden window, global hotkey, message loop |
| `src/audio.rs` | Reads and sets the microphone mute state |
| `src/tray.rs` | Tray icon, tooltip and right-click menu |

## License

[MIT](LICENSE)
