#!/bin/sh
set -eu

# Run from the extracted release directory. /usr/local/bin is shared by shells.
directory=/usr/local/bin
if [ "${1:-}" = "--user" ]; then
    directory="$HOME/.local/bin"
elif [ "$#" -gt 0 ]; then
    echo "Usage: sh install.sh [--user]" >&2
    exit 1
fi
test -f ./qbpg || { echo "Run install.sh from the extracted qbpg release directory." >&2; exit 1; }
if [ "$directory" = /usr/local/bin ] && [ "$(id -u)" != 0 ]; then
    command -v sudo >/dev/null || { echo "Run as root, or use sh install.sh --user." >&2; exit 1; }
    sudo install -Dm755 ./qbpg "$directory/qbpg"
    sudo ln -sfn qbpg "$directory/qbpg-monitor"
    sudo ln -sfn qbpg "$directory/QBPG"
else
    install -Dm755 ./qbpg "$directory/qbpg"
    ln -sfn qbpg "$directory/qbpg-monitor"
    ln -sfn qbpg "$directory/QBPG"
fi
echo "Installed qbpg OS. Run: qbpg"
case ":$PATH:" in
    *":$directory:"*) ;;
    *) echo "Add $directory to your shell PATH, then open a new terminal." ;;
esac
if ! command -v python3 >/dev/null; then
    echo "Install Python 3 and CA certificates to enable: qbpg update"
fi
