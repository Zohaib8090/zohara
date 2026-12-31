#!/bin/bash
# Opens the Store on a screen that nobody sees, with the packages of a real update channel, and installs Zohara Terminal with its
# button where the channel has it. Changes the system it runs on, so only for a throwaway container with rust, gtk4, libadwaita,
# xvfb and imagemagick. usage: scripts/store-own-apps-test.sh FOLDER-FOR-PICTURES alpha|beta|stable
set -eu
mkdir -p "$1"
export PICTURES; PICTURES=$(readlink -f "$1")
export CHANNEL=$2
export CARGO_HOME=${CARGO_HOME:-$HOME/.cargo}
export HOME; HOME=$(mktemp -d)
export XDG_CONFIG_HOME=$HOME/.config XDG_RUNTIME_DIR=$HOME/run GSK_RENDERER=cairo GDK_BACKEND=x11 NO_AT_BRIDGE=1 ADW_DEBUG_COLOR_SCHEME=${SCHEME:-prefer-dark}
mkdir -p "$XDG_CONFIG_HOME"; mkdir -m700 "$XDG_RUNTIME_DIR"
cd "$(dirname "$0")/../zohara-store-rs"
install -Dm644 data/zohara-store-*.svg -t /usr/share/icons/hicolor/scalable/apps/

release=channel-$CHANNEL; [ "$CHANNEL" != stable ] || release=stable
sed -i '/^\[zohara-/,$d' /etc/pacman.conf
printf '\n[zohara-%s]\nSigLevel = Optional TrustAll\nServer = https://github.com/Zohaib8090/zohara-packages/releases/download/%s\n' "$CHANNEL" "$release" >> /etc/pacman.conf
rm -f /var/lib/pacman/sync/zohara-*
pacman -Sy --noconfirm > /dev/null

Xvfb :79 -screen 0 1120x770x24 > /dev/null 2>&1 &
trap 'kill %1' EXIT
sleep 2
DISPLAY=:79 dbus-run-session -- cargo test --locked live_own_apps_section -- --ignored --nocapture
# in the log too, for whoever cannot fetch the pictures
for p in "$PICTURES"/own-apps*.png; do
    echo "PICTURE ${p##*/} $(magick "$p" -quality 80 jpg:- | base64 -w0)"
done
