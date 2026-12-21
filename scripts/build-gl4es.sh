#!/usr/bin/env bash
# Build the GL4ES renderer library for the AinoCraft native pack.
#
# GL4ES (ptitSeb/gl4es, MIT) translates desktop OpenGL to OpenGL ES.
# It is built from upstream source at a pinned commit with the
# Android NDK; no prebuilt binary from another launcher is used.
# Output: build/native-pack/arm64-v8a/libgl4es_114.so plus a
# manifest fragment with its SHA-256 and size for the pack manifest
# verified by ainocraft-core's native_pack module.
#
# Needs: git, cmake, make, ANDROID_NDK_HOME pointing at NDK r27.
set -euo pipefail

GL4ES_REPO="https://github.com/ptitSeb/gl4es.git"
GL4ES_COMMIT="afa2a3466a91b6e84c284e95e7586107c4cbd869"
ABI="arm64-v8a"
ANDROID_PLATFORM="android-24"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORK="$ROOT/build/gl4es"
OUT="$ROOT/build/native-pack/$ABI"
SRC="$WORK/src"
BUILD="$WORK/build"

: "${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME to the Android NDK r27 path}"
TOOLCHAIN="$ANDROID_NDK_HOME/build/cmake/android.toolchain.cmake"
STRIP="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip"
[ -f "$TOOLCHAIN" ] || { echo "NDK toolchain not found: $TOOLCHAIN" >&2; exit 1; }

mkdir -p "$WORK" "$OUT"
if [ ! -d "$SRC/.git" ]; then
    git clone --quiet "$GL4ES_REPO" "$SRC"
fi
git -C "$SRC" fetch --quiet origin "$GL4ES_COMMIT" || true
git -C "$SRC" checkout --quiet "$GL4ES_COMMIT"
echo "GL4ES source: $(git -C "$SRC" log --oneline -1)"

cmake -S "$SRC" -B "$BUILD" \
    -DCMAKE_TOOLCHAIN_FILE="$TOOLCHAIN" \
    -DANDROID_ABI="$ABI" \
    -DANDROID_PLATFORM="$ANDROID_PLATFORM" \
    -DANDROID=ON \
    -DNOX11=ON \
    -DCMAKE_BUILD_TYPE=Release >/dev/null
cmake --build "$BUILD" -j"$(nproc)" >/dev/null

cp "$SRC/lib/libGL.so.1" "$OUT/libgl4es_114.so"
"$STRIP" "$OUT/libgl4es_114.so"
cp "$SRC/LICENSE" "$OUT/LICENSE-gl4es.txt"

SIZE="$(stat -c%s "$OUT/libgl4es_114.so")"
SHA="$(sha256sum "$OUT/libgl4es_114.so" | cut -d' ' -f1)"
cat > "$OUT/libgl4es_114.json" <<EOF
{"name": "libgl4es_114.so", "sha256": "$SHA", "size": $SIZE}
EOF

echo "Built $OUT/libgl4es_114.so"
echo "Size: $SIZE bytes"
echo "SHA-256: $SHA"
