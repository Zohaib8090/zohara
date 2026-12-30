#!/bin/bash
# Opens the Store on a screen that nobody sees and turns extensions on and off next to it. For a container with rust, gtk4, libadwaita, xvfb and imagemagick.
# usage: scripts/store-extensions-test.sh FOLDER-FOR-PICTURES
set -eu
mkdir -p "$1"
export PICTURES; PICTURES=$(readlink -f "$1")
export CARGO_HOME=${CARGO_HOME:-$HOME/.cargo}
export HOME; HOME=$(mktemp -d)
export XDG_CONFIG_HOME=$HOME/.config XDG_RUNTIME_DIR=$HOME/run GSK_RENDERER=cairo GDK_BACKEND=x11 NO_AT_BRIDGE=1 ADW_DEBUG_COLOR_SCHEME=prefer-dark
mkdir -p "$XDG_CONFIG_HOME" "$HOME/bin"; mkdir -m700 "$XDG_RUNTIME_DIR"
cd "$(dirname "$0")/../zohara-store-rs"
install -Dm644 data/zohara-store-extension.svg /usr/share/icons/hicolor/scalable/apps/zohara-store-extension.svg

# a source with one extension of ours and one that only has the name
cat > "$HOME/bin/pacman" <<'SH'
#!/bin/sh
[ "$1 $2" = "-Ss ^zohara-extension-" ] || exec /usr/bin/pacman "$@"
echo 'zohara-alpha/zohara-extension-touch-controls 0.1.0-1'
echo '    Buttons and a stick on the touch screen that press the keys you choose'
echo 'somebody/zohara-extension-evil 1-1'
echo '    Not from Zohara'
SH
chmod +x "$HOME/bin/pacman"

Xvfb :78 -screen 0 1120x770x24 > /dev/null 2>&1 &
trap 'kill %1' EXIT
sleep 2
PATH=$HOME/bin:$PATH DISPLAY=:78 dbus-run-session -- cargo test --locked live_extensions_button -- --ignored --nocapture
# in the log too, for whoever cannot fetch the pictures
for p in "$PICTURES"/*.png; do
    echo "PICTURE ${p##*/} $(magick "$p" -quality 60 jpg:- | base64 -w0)"
done
