#!/bin/bash
# Build Reco.app and a DMG. Usage: mac_dmg.sh <arm64|x86_64> <reco-gui> <library dir> <libonnxruntime.dylib> <model> <output.dmg>
set -euo pipefail
PS4='+ $(date +%T) '; set -x
limit() { perl -e 'alarm shift; exec @ARGV' "$@"; }  # macOS has no timeout(1)
arch=$1 bin=$2 libs=$3 ort=$4 model=$5 out=$6
work=$(mktemp -d); app="$work/dmg/Reco.app"; mkdir -p "$work/dmg" "$app/Contents/Resources/models"
cp -L "$ort" "$work/libonnxruntime.dylib"
inputs=("$bin" "$libs/../bin/ffmpeg" "$libs/../bin/ffprobe")
# Microsoft's runtime only needs system libraries and has no room for new load commands: ship it as is.
if otool -L "$ort" | tail -n +2 | grep -vE '^[[:space:]]*(/usr/lib/|/System/)' | grep -v libonnxruntime; then
  inputs+=("$work/libonnxruntime.dylib")
fi
python3 scripts/bundle_macos.py --arch "$arch" --max-macos 15.0 --library-dir "$libs" --library-dir "$work" \
  --output "$app/Contents/MacOS" "${inputs[@]}"
[ -e "$app/Contents/MacOS/libonnxruntime.dylib" ] || cp "$work/libonnxruntime.dylib" "$app/Contents/MacOS/"
mv "$app/Contents/MacOS/mach-o.json" "$app/Contents/Resources/"
cp "$model" "$app/Contents/Resources/models/yolo26n.onnx"
cp LICENSE THIRD_PARTY_NOTICES.md empaquetado/LEEME.txt "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Reco</string>
<key>CFBundleDisplayName</key><string>Reco</string>
<key>CFBundleIdentifier</key><string>io.github.esnuqui-commits.reco</string>
<key>CFBundleExecutable</key><string>reco-gui</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.5.4</string>
<key>CFBundleVersion</key><string>${GITHUB_RUN_NUMBER:-1}</string>
<key>LSMinimumSystemVersion</key><string>${MACOSX_DEPLOYMENT_TARGET:-14.0}</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSLocalNetworkUsageDescription</key><string>Reco se conecta a tu cámara por la red local.</string>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"
# The packaged app must start without the build libraries and stay up.
mkdir "$work/home"
env -i HOME="$work/home" PATH=/usr/bin:/bin DYLD_PRINT_LIBRARIES=1 "$app/Contents/MacOS/reco-gui" > "$work/run.log" 2>&1 & pid=$!
sleep 15
if kill -0 $pid 2>/dev/null; then echo "La app arranca"; kill -9 $pid; wait $pid || true; else echo "::error::La app no arranca"; tail -40 "$work/run.log"; exit 1; fi
if grep -F "$libs" "$work/run.log"; then echo "::error::usa bibliotecas de fuera"; exit 1; fi
env -i HOME="$work/home" PATH=/usr/bin:/bin "$app/Contents/MacOS/ffmpeg" -nostdin -v error -f lavfi -i testsrc2=s=2240x896:d=1 -c:v libx264 "$work/t.mp4"
env -i HOME="$work/home" PATH=/usr/bin:/bin "$app/Contents/MacOS/ffprobe" -v error "$work/t.mp4"
ln -s /Applications "$work/dmg/Aplicaciones"
cp empaquetado/LEEME.txt "$work/dmg/LEEME.txt"
for i in 1 2 3; do limit 240 hdiutil create -volname Reco -srcfolder "$work/dmg" -ov -format UDZO "$out" && break || sleep 10; done
test -s "$out"
