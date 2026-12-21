#!/usr/bin/env bash
# Build OpenAL Soft + FreeType for the AinoCraft native pack.
#
# Both are upstream CMake projects built from pinned tags with the
# Android NDK; no prebuilt binary from another launcher is used.
# OpenAL Soft (LGPL-2.0) provides libopenal.so with the OpenSL
# backend; FreeType (FTL) provides libfreetype.so with optional
# compression/font dependencies disabled to keep the pack small.
#
# Needs: git, cmake, ninja or make, ANDROID_NDK_HOME (NDK r27).
# Output: build/native-pack/arm64-v8a/libopenal.so and
# libfreetype.so plus manifest fragments (SHA-256 + size).
set -euo pipefail

OPENAL_REPO="https://github.com/kcat/openal-soft.git"
OPENAL_TAG="1.24.3"
FREETYPE_REPO="https://github.com/freetype/freetype.git"
FREETYPE_TAG="VER-2-13-3"
ABI="arm64-v8a"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORK="$ROOT/build/openal-freetype"
OUT="$ROOT/build/native-pack/$ABI"

: "${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME to the Android NDK r27 path}"
TOOLCHAIN="$ANDROID_NDK_HOME/build/cmake/android.toolchain.cmake"
STRIP="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip"
[ -f "$TOOLCHAIN" ] || { echo "NDK toolchain not found: $TOOLCHAIN" >&2; exit 1; }
GENERATOR=()
command -v ninja >/dev/null && GENERATOR=(-G Ninja)

mkdir -p "$WORK" "$OUT"

build_one() {
    local name="$1" repo="$2" tag="$3"; shift 3
    local src="$WORK/$name-src" build="$WORK/$name-build"
    if [ ! -d "$src/.git" ]; then
        git clone --quiet --depth 1 --branch "$tag" "$repo" "$src"
    fi
    echo "$name source: $(git -C "$src" log --oneline -1)"
    cmake -S "$src" -B "$build" "${GENERATOR[@]}" \
        -DCMAKE_TOOLCHAIN_FILE="$TOOLCHAIN" \
        -DANDROID_ABI="$ABI" \
        -DANDROID_PLATFORM=android-24 \
        -DCMAKE_BUILD_TYPE=Release "$@" >/dev/null
    cmake --build "$build" -j"$(nproc)" >/dev/null
}

build_one openal "$OPENAL_REPO" "$OPENAL_TAG" \
    -DLIBTYPE=SHARED -DALSOFT_UTILS=OFF -DALSOFT_EXAMPLES=OFF \
    -DALSOFT_TESTS=OFF -DALSOFT_INSTALL=OFF
cp "$WORK/openal-build/libopenal.so" "$OUT/libopenal.so"
cp "$WORK/openal-src/COPYING" "$OUT/LICENSE-openal.txt"

build_one freetype "$FREETYPE_REPO" "$FREETYPE_TAG" \
    -DBUILD_SHARED_LIBS=ON -DFT_DISABLE_ZLIB=ON -DFT_DISABLE_BZIP2=ON \
    -DFT_DISABLE_PNG=ON -DFT_DISABLE_HARFBUZZ=ON -DFT_DISABLE_BROTLI=ON
cp "$WORK/freetype-build/libfreetype.so" "$OUT/libfreetype.so"
cp "$WORK/freetype-src/LICENSE.TXT" "$OUT/LICENSE-freetype.txt"

for lib in libopenal.so libfreetype.so; do
    "$STRIP" "$OUT/$lib"
    SIZE="$(stat -c%s "$OUT/$lib")"
    SHA="$(sha256sum "$OUT/$lib" | cut -d' ' -f1)"
    printf '{"name": "%s", "sha256": "%s", "size": %s}\n' "$lib" "$SHA" "$SIZE" \
        > "$OUT/$lib.json"
    echo "Built $OUT/$lib ($SIZE bytes, sha256 $SHA)"
done
