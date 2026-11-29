#!/usr/bin/env bash
set -euo pipefail

echo "Installing NanoVim..."

# Resolve the project directory from this script's location.
SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
cd "$SCRIPT_DIR"

if ! command -v cargo >/dev/null 2>&1; then
    echo "Error: Rust and Cargo are required. Install them from https://rustup.rs/"
    exit 1
fi

case "$(uname -s)" in
    Linux|Darwin)
        ;;
    *)
        echo "Unsupported platform for install.sh. On Windows, run install.ps1 in PowerShell."
        exit 1
        ;;
esac

echo "Building NanoVim in release mode..."
cargo build --release

BINARY="$SCRIPT_DIR/target/release/nanovim"
if [[ ! -f "$BINARY" ]]; then
    echo "Error: expected compiled binary was not found at:"
    echo "  $BINARY"
    echo "Check the binary name in Cargo.toml."
    exit 1
fi

INSTALL_DIR="$HOME/.local/bin"
mkdir -p "$INSTALL_DIR"
install -m 755 "$BINARY" "$INSTALL_DIR/navi"

echo
echo "NanoVim was installed to: $INSTALL_DIR/navi"
echo "Run it with: navi"

case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        echo
        echo "Add this directory to your PATH if 'navi' is not found:"
        echo "  export PATH=\"$INSTALL_DIR:\$PATH\""
        echo "Put that line in ~/.bashrc, ~/.zshrc, or your shell's config file."
        ;;
esac
