#!/bin/sh
# Pacote do Linux Mint: sh instalador/linux.sh <programa compilado> <pasta de saída>
set -eu
nome="Farol de Lata"
# O que aparece no menu, embaixo do nome. Troque pela frase do jogo.
frase="Um jogo feito inteiro por código"
quem=${GITHUB_REPOSITORY_OWNER:-farol-de-lata}

raiz=$(cd "$(dirname "$0")/.." && pwd)
versao=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$raiz/Cargo.toml" | head -n 1)
p=$(mktemp -d)
trap 'rm -rf "$p"' EXIT
chmod 755 "$p"

install -Dm755 "$1" "$p/usr/games/farol-de-lata"
install -Dm644 "$raiz/crates/jogo/icone.png" "$p/usr/share/icons/hicolor/256x256/apps/farol-de-lata.png"
install -Dm644 "$raiz/instalador/LICENCAS.txt" "$p/usr/share/doc/farol-de-lata/copyright"

mkdir "$p/usr/share/applications" "$p/DEBIAN"
cat > "$p/usr/share/applications/farol-de-lata.desktop" <<FIM
[Desktop Entry]
Type=Application
Name=$nome
Comment=$frase
Exec=/usr/games/farol-de-lata
Icon=farol-de-lata
Terminal=false
Categories=Game;
StartupWMClass=farol-de-lata
FIM

# Depois do libasound2 vem o que o jogo só procura ao abrir a janela: o compilador não tem como avisar que falta.
cat > "$p/DEBIAN/control" <<FIM
Package: farol-de-lata
Version: $versao
Architecture: amd64
Section: games
Priority: optional
Maintainer: $quem <$quem@users.noreply.github.com>
Installed-Size: $(du -sk "$p/usr" | cut -f1)
Depends: libc6 (>= 2.35), libgcc-s1, libasound2, libvulkan1, mesa-vulkan-drivers | vulkan-icd, libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxi6, libxkbcommon0, libxkbcommon-x11-0
Recommends: libasound2-plugins, zenity
Description: $nome
 $frase
FIM

mkdir -p "$2"
# xz, porque os sistemas mais antigos não abrem zstd.
dpkg-deb --root-owner-group -Zxz --build "$p" "$2/farol-de-lata_${versao}_amd64.deb"
