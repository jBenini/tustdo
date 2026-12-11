#!/usr/bin/env bash
set -e

DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
BIN_DIR="${CARGO_HOME:-$HOME/.cargo}/bin"
APPS_DIR="$DATA_DIR/applications"
ICON_DIR="$DATA_DIR/icons/hicolor/512x512/apps"

# 1. Remove o binário instalado
if command -v cargo >/dev/null 2>&1; then
    cargo uninstall tustdo 2>/dev/null || rm -f "$BIN_DIR/tustdo"
else
    rm -f "$BIN_DIR/tustdo"
fi

# 2. Remove o atalho .desktop e o ícone
rm -f "$APPS_DIR/tustdo.desktop"
rm -f "$ICON_DIR/tustdo.png"

# 3. Atualiza os caches de aplicativos e ícones para qualquer ambiente desktop
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APPS_DIR" 2>/dev/null || true
fi

if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$DATA_DIR/icons/hicolor" 2>/dev/null || true
elif command -v gtk4-update-icon-cache >/dev/null 2>&1; then
    gtk4-update-icon-cache -f -t "$DATA_DIR/icons/hicolor" 2>/dev/null || true
fi

if command -v xdg-desktop-menu >/dev/null 2>&1; then
    xdg-desktop-menu forceupdate 2>/dev/null || true
fi

if command -v kbuildsycoca6 >/dev/null 2>&1; then
    kbuildsycoca6 2>/dev/null || true
elif command -v kbuildsycoca5 >/dev/null 2>&1; then
    kbuildsycoca5 2>/dev/null || true
fi

echo "Tustdo removido do sistema."
echo "Seus projetos e configurações em ~/.config/tustdo/ foram mantidos."
