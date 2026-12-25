#!/bin/bash
# Prova o pacote num Linux Mint descartável, sem monitor nem placa de vídeo: instala, abre a janela, começa um
# jogo, grava o som e desinstala. Como root: bash instalador/provar-linux.sh <pacote.deb> <pasta das provas>
set -euo pipefail

jogo=/usr/games/farol-de-lata
partida=.local/share/farol-de-lata/partida.json

# Como usuário comum, que não pode gravar ao lado do programa.
jogar() {
  export HOME=/home/jogador XDG_RUNTIME_DIR=/tmp/jogador DISPLAY=:9 ACEITA_PLACA_SIMULADA=1
  cd "$HOME"
  mkdir -p -m 700 "$XDG_RUNTIME_DIR"
  # Duas vezes: a primeira também esculpe os modelos, a segunda mede só o desenho.
  for _ in 1 2; do
    SECONDS=0
    timeout 600 "$jogo" --foto "$provas/cena.png" --tam 960x540 --quadros 8
  done
  foto=$SECONDS

  pulseaudio --start --exit-idle-time=-1
  pactl load-module module-null-sink sink_name=prova
  pactl set-default-sink prova
  parec -d prova.monitor --rate=48000 --channels=2 --format=s16le > /tmp/jogador/som.raw &
  Xvfb :9 -screen 0 1152x648x24 &
  sleep 3
  # O gerenciador de janelas chega antes, como numa área de trabalho de verdade: aberto junto com o jogo, às vezes perde a janela.
  openbox --startup 'touch /tmp/jogador/pronto' &
  timeout 60 bash -c 'until [ -e /tmp/jogador/pronto ]; do sleep 0.2; done'
  "$jogo" &
  pid=$!

  # Se a placa simulada deste Mint leva segundos por quadro, não dá para jogar nela: a janela só abre e fecha.
  if [ "$foto" -gt 60 ]; then
    sleep 60
    tela 1_abrindo
    fechar
    return
  fi

  sleep 30
  tela 1_titulo
  xdotool windowactivate "$(xdotool search --onlyvisible --class farol-de-lata | head -n 1)"
  # Enter no título começa o jogo. O título demora conforme a máquina, e a tecla que chega antes dele não faz nada.
  for _ in $(seq 6); do
    xdotool key Return
    sleep 10
  done
  tela 2_jogo
  # Fechar pela janela guarda a partida.
  fechar
  test -s "$HOME/$partida"

  sox -t raw -r 48000 -e signed -b 16 -c 2 /tmp/jogador/som.raw "$provas/som.flac"
  sox "$provas/som.flac" -n stat 2>&1 | tee "$provas/som.txt"
  awk '/RMS.*amplitude/ { rms = $3 } /Maximum amplitude/ { pico = $3 } END { exit !(rms > 0.002 && pico < 0.999) }' "$provas/som.txt"
}
fechar() {
  wmctrl -x -c farol-de-lata
  timeout 600 tail --pid="$pid" -f /dev/null
  wait "$pid"
}
tela() { import -window root "$provas/$1.png"; }

if [ "$1" = jogar ]; then
  provas=$2
  jogar
  exit
fi

pacote=$(realpath "$1")
mkdir -p "$2"
provas=$(realpath "$2")
export DEBIAN_FRONTEND=noninteractive
grep PRETTY_NAME /etc/os-release
# Imagem de Mint recém-lançado pode apontar para uma lista que ainda não está no ar. Se fizer falta, o passo seguinte acusa.
apt-get update -q || echo 'uma das listas de pacotes não respondeu'
apt-get install -yq --no-install-recommends "$pacote"
# Só com o que o pacote pediu, tudo que o jogo abre já tem que estar aqui.
if ldd "$jogo" | grep 'not found'; then exit 1; fi
for l in libvulkan.so.1 libX11.so.6 libX11-xcb.so.1 libxcb.so.1 libXcursor.so.1 libXi.so.6 libxkbcommon.so.0 libxkbcommon-x11.so.0; do
  ldconfig -p | grep -F "$l" > /dev/null || { echo "o pacote não pede $l"; exit 1; }
done

apt-get install -yq --no-install-recommends xvfb xdotool wmctrl openbox imagemagick pulseaudio pulseaudio-utils libasound2-plugins sox desktop-file-utils
desktop-file-validate /usr/share/applications/farol-de-lata.desktop
useradd -m jogador
chmod 777 "$provas"
runuser -u jogador -- bash "$(realpath "$0")" jogar "$provas"

apt-get purge -yq farol-de-lata
for sobra in "$jogo" /usr/share/applications/farol-de-lata.desktop /usr/share/icons/hicolor/256x256/apps/farol-de-lata.png; do
  if [ -e "$sobra" ]; then echo "sobrou $sobra"; exit 1; fi
done
# Desinstalar não leva a partida.
ls -l "/home/jogador/$(dirname "$partida")"
