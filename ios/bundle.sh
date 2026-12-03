#!/bin/sh
# Make an unsigned ytm-rs.ipa from a binary built for aarch64-apple-ios:
#   ios/bundle.sh target/aarch64-apple-ios/release/ytm-rs 0.4.0 out
# The IPA is not signed: sign it yourself while installing (AltStore, Sideloadly, or
# your own Apple ID in Xcode). Needs macOS (sips).
set -e

bin=$1
version=$2
out=$3
[ -n "$bin" ] && [ -n "$version" ] && [ -n "$out" ] || { echo "usage: $0 <binary> <version> <out dir>"; exit 1; }
here=$(cd "$(dirname "$0")" && pwd)
icon="$here/../assets/icon/icon.png"
work="$out/ipa-work"
app="$work/Payload/ytm-rs.app"

rm -rf "$work"
mkdir -p "$app"
cp "$bin" "$app/ytm-rs"
chmod 755 "$app/ytm-rs"
# iOS wants numbers only: a nightly (0.2.34-nightly.20261110) shows as its base version.
sed "s/@VERSION@/${version%%-*}/g" "$here/Info.plist" > "$app/Info.plist"
printf 'APPL????' > "$app/PkgInfo"

# The home screen icon: iOS takes plain PNGs named in CFBundleIconFiles.
sips -z 120 120 "$icon" --out "$app/AppIcon60x60@2x.png" >/dev/null
sips -z 180 180 "$icon" --out "$app/AppIcon60x60@3x.png" >/dev/null
sips -z 152 152 "$icon" --out "$app/AppIcon76x76@2x~ipad.png" >/dev/null

mkdir -p "$out"
rm -f "$out/ytm-rs-ios-unsigned.ipa"
(cd "$work" && zip -qry "../ytm-rs-ios-unsigned.ipa" Payload)
rm -rf "$work"
echo "Made $out/ytm-rs-ios-unsigned.ipa"
