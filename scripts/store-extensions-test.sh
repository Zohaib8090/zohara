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
install -Dm644 data/extensions/*.svg -t /usr/share/icons/hicolor/scalable/apps/

# a source with the extensions of today and one that only has the name
cat > "$HOME/bin/pacman" <<'SH'
#!/bin/sh
[ "$1 $2" = "-Ss ^zohara-extension-" ] || exec /usr/bin/pacman "$@"
echo 'zohara-alpha/zohara-extension-touch-controls 0.3.0-1'
echo '    Buttons, sticks and wheels on the touch screen for the keys and clicks you choose, and trackpads'
echo 'zohara-alpha/zohara-extension-stream-chat 0.3.0-1'
echo "    Your viewers' live chat from Twitch and YouTube, see-through over the game"
echo 'zohara-alpha/zohara-extension-keyboard-big-print 0.3.0-1'
echo "    Keyboard theme: The largest letters and the strongest contrast, for tired eyes"
echo 'zohara-alpha/zohara-extension-keyboard-blueprint 0.3.0-1'
echo "    Keyboard theme: Thin white lines on squared blue paper"
echo 'zohara-alpha/zohara-extension-keyboard-crossword 0.3.0-1'
echo "    Keyboard theme: Squares that touch, white for letters and black for the rest"
echo 'zohara-alpha/zohara-extension-keyboard-desk-keys 0.3.0-1'
echo "    Keyboard theme: Thick keys with the letters in the corner, as on an old office computer"
echo 'zohara-alpha/zohara-extension-keyboard-green-screen 0.3.0-1'
echo "    Keyboard theme: Bright letters on black glass, or printed on striped paper in the light"
echo 'zohara-alpha/zohara-extension-keyboard-quiet 0.3.0-1'
echo "    Keyboard theme: Only the letters: no boxes around them until you press"
echo 'zohara-alpha/zohara-extension-keyboard-truck-art 0.3.0-1'
echo "    Keyboard theme: Painted panels in the strong colours of the trucks on Karachi's roads"
echo 'zohara-alpha/zohara-extension-keyboard-typewriter 0.3.0-1'
echo "    Keyboard theme: Round keys with a metal ring and book letters"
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
