#!/usr/bin/env bash
# Builds signed release APKs for all architectures.
# The keystore lives OUTSIDE the repo (~/.rustina-keys). CI uses ANDROID_KEYSTORE_BASE64 instead.
set -euo pipefail
cd "$(dirname "$0")/.."

KS="${ANDROID_KEYSTORE_PATH:-$HOME/.rustina-keys/rustina-release.keystore}"
KS_PASS_FILE="${ANDROID_KEYSTORE_PASS_FILE:-$HOME/.rustina-keys/password.txt}"
[ -f "$KS" ] || { echo "keystore not found: $KS" >&2; exit 1; }
[ -f "$KS_PASS_FILE" ] || { echo "password file not found: $KS_PASS_FILE" >&2; exit 1; }

# cargo-apk2 refuses a release build without a key of its own.
export CARGO_APK_RELEASE_KEYSTORE="$KS"
CARGO_APK_RELEASE_KEYSTORE_PASSWORD="$(cat "$KS_PASS_FILE")"
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD

export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export ANDROID_NDK_ROOT="${ANDROID_NDK_ROOT:-$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)}"
BT="$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)"

VERSION="$(grep -m1 '^version' Slides/deck-android/Cargo.toml | cut -d'"' -f2)"
grep -q "VERSION: &str = \"$VERSION\"" shared/rebrand.rs || { echo "shared/rebrand.rs has another version than $VERSION" >&2; exit 1; }
TARGETS="${TARGETS:-aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android universal}"
mkdir -p dist

build() { # dir apkname outname
  local dir="$1" apk="$2" out="$3"
  for t in $TARGETS; do
    local suffix
    case "$t" in
      aarch64-*) suffix=arm64-v8a ;; armv7-*) suffix=armeabi-v7a ;;
      x86_64-*)  suffix=x86_64 ;;    i686-*)  suffix=x86 ;;
      universal) suffix=universal ;; # both ARM kinds, the manifest's build_targets
    esac
    echo "==> $out $suffix"
    ( cd "$dir" && if [ "$t" = universal ]; then cargo apk2 build --release --lib; else cargo apk2 build --release --lib --target "$t"; fi )
    local built="$dir/target/release/apk/$apk"
    # One password for store and key; passing --key-pass too makes apksigner read twice.
    "$BT/apksigner" sign --v4-signing-enabled false --ks "$KS" --ks-pass "file:$KS_PASS_FILE" \
      --out "dist/$out-$VERSION-$suffix.apk" "$built"
    "$BT/apksigner" verify "dist/$out-$VERSION-$suffix.apk"
  done
}

build Slides/deck-android  deckcraft_android.apk Rustina-Slides
build Tables/grid-android  gridcraft_android.apk Rustina-Tables
build Write/word-android   wordcraft_android.apk Rustina-Write
(cd dist && sha256sum ./*-"$VERSION"-*.apk > SHA256SUMS.txt)
echo "done -> dist/"; ls -la dist/
