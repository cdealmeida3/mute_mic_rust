#!/usr/bin/env bash
# Removes everything install.sh added.
set -uo pipefail

pkill -x mic-toggle 2>/dev/null
rm -f "$HOME/.local/bin/mic-toggle" \
      "$HOME/.local/share/applications/mic-toggle.desktop" \
      "$HOME/.config/autostart/mic-toggle.desktop" \
      "$HOME/.local/share/icons/hicolor/scalable/apps/mic-toggle.svg"

schema=org.gnome.settings-daemon.plugins.media-keys
if command -v gsettings >/dev/null && gsettings list-keys $schema >/dev/null 2>&1; then
    path=/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/mic-toggle/
    list=$(gsettings get $schema custom-keybindings | sed "s#, '$path'##; s#'$path', ##; s#'$path'##")
    [[ $list == *"'"* ]] || list="@as []"
    gsettings set $schema custom-keybindings "$list"
    dconf reset -f "$path" 2>/dev/null
    gsettings reset $schema control-center-static
    systemctl --user restart org.gnome.SettingsDaemon.MediaKeys.target 2>/dev/null
fi
echo "Mic Toggle removed."
