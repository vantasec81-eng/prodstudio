#!/bin/sh
# Compile le prototype, enregistre N secondes, compose le MP4 et l'analyse.
# Usage : sh poc/run.sh [secondes]
set -eu
here=$(cd "$(dirname "$0")" && pwd)
ff=/opt/homebrew/opt/ffmpeg/bin
out="$here/out/$(date +%Y%m%d-%H%M%S)"
mkdir -p "$out"

xcrun --sdk macosx swiftc -parse-as-library -O "$here/capture.swift" -o "$here/out/capture" \
  -Xlinker -sectcreate -Xlinker __TEXT -Xlinker __info_plist -Xlinker "$here/Info.plist"

"$here/out/capture" "$out" "${1:-8}"

offset=$(plutil -extract camera_offset_s raw "$out/timing.json")
# Webcam partie avant l'écran : on coupe son début. Partie après : on la retarde.
case $offset in
  -*) sync="-ss ${offset#-}" ;;
  *)  sync="-itsoffset $offset" ;;
esac
"$ff/ffmpeg" -hide_banner -loglevel error -n \
  -i "$out/screen.mp4" $sync -i "$out/camera.mp4" \
  -filter_complex "[1:v]scale=360:-2[cam];[0:v]fps=30[bg];[bg][cam]overlay=W-w-24:H-h-24:eof_action=pass[v]" \
  -map "[v]" -map 1:a -c:v h264_videotoolbox -b:v 6M -pix_fmt yuv420p -c:a aac -b:a 128k \
  "$out/final.mp4"

"$ff/ffprobe" -v error -show_entries stream=codec_type,codec_name,width,height,start_time,duration -of compact "$out/final.mp4"
"$ff/ffmpeg" -v error -i "$out/final.mp4" -f null - && echo "Décodage complet : OK"
echo "Vidéo : $out/final.mp4"
