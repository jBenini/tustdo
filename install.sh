#!/usr/bin/env bash
set -e

DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
BIN_DIR="${CARGO_HOME:-$HOME/.cargo}/bin"
APPS_DIR="$DATA_DIR/applications"
ICON_DIR="$DATA_DIR/icons/hicolor/512x512/apps"

# 1. Compila e instala o binário
cargo install --path .

# 2. Instala o ícone no tema padrão Freedesktop (hicolor)
mkdir -p "$ICON_DIR"
cp assets/tustdo.png "$ICON_DIR/tustdo.png"

# 3. Cria o atalho .desktop (Terminal=true abre no terminal padrão do ambiente)
mkdir -p "$APPS_DIR"
cat > "$APPS_DIR/tustdo.desktop" << EOF
[Desktop Entry]
Type=Application
Name=Tustdo
GenericName=Gerenciador de Tarefas
Comment=Gerenciador de tarefas e projetos em Markdown no terminal
Exec=$BIN_DIR/tustdo
Icon=tustdo
Terminal=true
Categories=Utility;ConsoleOnly;
Keywords=tarefas;todo;rust;dooit;markdown;projetos;
EOF

# 4. Atualiza os caches de aplicativos e ícones para qualquer ambiente desktop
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

echo "Tustdo instalado! Agora você pode abrir pelo menu de aplicativos digitando 'tustdo'."
