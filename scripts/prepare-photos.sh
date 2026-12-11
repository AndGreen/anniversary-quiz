#!/bin/sh
# Готовит фотографии для сайта: photos-original/<месяц>/*.jpg → assets/photos/<месяц>/*.webp
#
#   * поворачивает по EXIF (айфон хранит фото «на боку» и пишет поворот в метаданные);
#   * уменьшает до 2000 px по длинной стороне и переводит цвета в sRGB;
#   * сохраняет в WebP БЕЗ метаданных — в оригиналах есть GPS-координаты,
#     а сайт увидит любой, у кого есть ссылка.
#
# Нужны только sips (есть в macOS) и cwebp (brew install webp).
# Запуск из корня проекта: sh scripts/prepare-photos.sh
set -eu

SRC=photos-original
DST=assets/photos
MAX=2000
QUALITY=82
SRGB="/System/Library/ColorSync/Profiles/sRGB Profile.icc"

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# Значение тега Orientation (1, 3, 6 или 8) из EXIF.
orientation() {
  python3 -I - "$1" <<'EOF'
import struct, sys
d = open(sys.argv[1], "rb").read(200000)
i, o = 2, 1
while i + 4 <= len(d) and d[i] == 0xFF:
    m, ln = d[i + 1], struct.unpack(">H", d[i + 2:i + 4])[0]
    if m == 0xE1 and d[i + 4:i + 10] == b"Exif\0\0":
        t = d[i + 10:i + 2 + ln]
        e = ">" if t[:2] == b"MM" else "<"
        off = struct.unpack(e + "I", t[4:8])[0]
        for k in range(struct.unpack(e + "H", t[off:off + 2])[0]):
            p = off + 2 + 12 * k
            if struct.unpack(e + "H", t[p:p + 2])[0] == 0x112:
                o = struct.unpack(e + "H", t[p + 8:p + 10])[0]
        break
    i += 2 + ln
print(o)
EOF
}

for src in "$SRC"/*/*; do
  case "$src" in
    *.jpg | *.JPG | *.jpeg | *.JPEG | *.heic | *.HEIC | *.png | *.PNG) ;;
    *) continue ;;
  esac
  month=$(basename "$(dirname "$src")")
  name=$(basename "$src")
  name=${name%.*}
  out="$DST/$month/$name.webp"
  mkdir -p "$DST/$month"

  if [ -f "$out" ] && [ "$out" -nt "$src" ]; then
    continue
  fi

  case $(orientation "$src") in
    3) rotate=180 ;;
    6) rotate=90 ;;
    8) rotate=270 ;;
    *) rotate=0 ;;
  esac

  sips -s format jpeg -s formatOptions 95 -r "$rotate" -Z "$MAX" -m "$SRGB" \
    "$src" --out "$tmp/photo.jpg" >/dev/null
  cwebp -quiet -q "$QUALITY" -metadata none "$tmp/photo.jpg" -o "$out"
  echo "$out"
done
