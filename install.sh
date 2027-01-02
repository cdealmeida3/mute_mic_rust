#!/usr/bin/env bash
# Builds Mic Toggle and installs it for the current user (no root needed):
# the program, an app launcher, start at login, and F13 as the toggle key on GNOME.
set -euo pipefail
cd "$(dirname "$0")"

command -v cargo >/dev/null || { echo "Rust is required: https://rustup.rs"; exit 1; }
command -v pactl >/dev/null || { echo "pactl is required (package pulseaudio-utils)"; exit 1; }

cargo build --release

bin="$HOME/.local/bin/mic-toggle"
apps="$HOME/.local/share/applications"
icons="$HOME/.local/share/icons/hicolor/scalable/apps"
autostart="$HOME/.config/autostart"
mkdir -p "$(dirname "$bin")" "$apps" "$icons" "$autostart"

pkill -x mic-toggle 2>/dev/null || true
install -m 755 target/release/mic-toggle "$bin"
install -m 644 assets/mic-toggle.svg "$icons/mic-toggle.svg"

cat > "$apps/mic-toggle.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Mic Toggle
Comment=Mute and unmute the microphone with F13
Exec=$bin
Icon=mic-toggle
Categories=AudioVideo;Audio;Utility;
StartupNotify=false
DESKTOP
cp "$apps/mic-toggle.desktop" "$autostart/mic-toggle.desktop"
update-desktop-database "$apps" 2>/dev/null || true
gtk-update-icon-cache -q -t "$HOME/.local/share/icons/hicolor" 2>/dev/null || true

# GNOME: bind F13 (which Linux names XF86Tools) to the toggle.
schema=org.gnome.settings-daemon.plugins.media-keys
if command -v gsettings >/dev/null && gsettings list-keys $schema >/dev/null 2>&1; then
    path=/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/mic-toggle/
    list=$(gsettings get $schema custom-keybindings)
    if [[ $list != *"$path"* ]]; then
        if [[ $list == *"'"* ]]; then list="${list%]}, '$path']"; else list="['$path']"; fi
        gsettings set $schema custom-keybindings "$list"
    fi
    gsettings set $schema.custom-keybinding:$path name 'Mic Toggle'
    gsettings set $schema.custom-keybinding:$path command "$bin toggle"
    gsettings set $schema.custom-keybinding:$path binding 'XF86Tools'
    # GNOME opens Settings on this key by default and only lets go of it when its
    # shortcut service starts, so free the key and restart the service.
    gsettings set $schema control-center-static "['']"
    systemctl --user restart org.gnome.SettingsDaemon.MediaKeys.target 2>/dev/null \
        || echo "Log out and back in for the F13 shortcut to take effect."
    echo "F13 now toggles the microphone."
else
    echo "Bind F13 to '$bin toggle' in your desktop's keyboard shortcuts."
fi

(setsid "$bin" >/dev/null 2>&1 &)
echo "Installed. The indicator is in the panel and starts at login."
