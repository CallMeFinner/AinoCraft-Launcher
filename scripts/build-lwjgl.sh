#!/usr/bin/env bash
# Build LWJGL Android natives for the AinoCraft native pack.
#
# Upstream LWJGL 3.3.3 (BSD-3) has no Android build, so this is
# our own patch set on upstream source, pinned by commit:
#   1. Only the bindings Minecraft needs are enabled
#      (core, opengl, stb, openal, glfw, freetype, egl, opengles,
#      vulkan templates for GLFW), the rest are switched off in
#      config/build-bindings.xml.
#   2. libffi 3.4.6 is built static for arm64 Android.
#   3. Generated + hand-written C is compiled with NDK clang.
#      scripts/ainocraft-ffi-compat.h supplies the x86 libffi ABI
#      constants aarch64 libffi does not define.
#   4. The Windows-only WGL binding file is excluded.
# No code from another launcher is used.
#
# Needs: git, curl, ant, JDK 8 (JAVA8_HOME), cmake not required,
# ANDROID_NDK_HOME pointing at NDK r27.
# Output: build/native-pack/arm64-v8a/liblwjgl*.so + manifest
# fragments with SHA-256 and size per library.
set -euo pipefail

LWJGL_REPO="https://github.com/LWJGL/lwjgl3.git"
LWJGL_COMMIT="f0ec1437a6149dae00eaa27c47268e5e4efb129f" # 3.3.3
LIBFFI_VERSION="3.4.6"
ABI="arm64-v8a"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORK="$ROOT/build/lwjgl"
OUT="$ROOT/build/native-pack/$ABI"
SRC="$WORK/src"

: "${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME to the Android NDK r27 path}"
: "${JAVA8_HOME:?set JAVA8_HOME to a JDK 8 install}"
command -v ant >/dev/null || { echo "ant not found" >&2; exit 1; }

NDK_BIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
CC="$NDK_BIN/aarch64-linux-android24-clang"
export JAVA_HOME="$JAVA8_HOME"
export PATH="$JAVA8_HOME/bin:$PATH"

mkdir -p "$WORK" "$OUT"

# --- libffi (static, arm64 Android) ---
if [ ! -f "$WORK/libffi-install/lib/libffi.a" ]; then
    cd "$WORK"
    [ -f "libffi-$LIBFFI_VERSION.tar.gz" ] || curl -sL -o "libffi-$LIBFFI_VERSION.tar.gz" \
        "https://github.com/libffi/libffi/releases/download/v$LIBFFI_VERSION/libffi-$LIBFFI_VERSION.tar.gz"
    rm -rf "libffi-$LIBFFI_VERSION"
    tar --no-same-owner -xzf "libffi-$LIBFFI_VERSION.tar.gz"
    cd "libffi-$LIBFFI_VERSION"
    CC="$CC" AR="$NDK_BIN/llvm-ar" RANLIB="$NDK_BIN/llvm-ranlib" \
        ./configure --host=aarch64-linux-android --disable-shared \
        --enable-static --prefix="$WORK/libffi-install" >/dev/null
    make -j"$(nproc)" >/dev/null
    make install >/dev/null
fi

# --- LWJGL source + binding patch ---
if [ ! -d "$SRC/.git" ]; then
    git clone --quiet "$LWJGL_REPO" "$SRC"
fi
git -C "$SRC" checkout --quiet "$LWJGL_COMMIT"
git -C "$SRC" checkout -- config/build-bindings.xml
python3 - "$SRC/config/build-bindings.xml" <<'PY'
import re, sys, pathlib
p = pathlib.Path(sys.argv[1]); s = p.read_text()
keep = {'egl', 'freetype', 'glfw', 'openal', 'opengl', 'opengles', 'stb', 'vulkan'}
def repl(m):
    return m.group(0) if m.group(1) in keep else m.group(0).replace('value="true"', 'value="false"')
p.write_text(re.sub(r'<property name="binding\.(\w+)" value="true"/>', repl, s))
PY

cd "$SRC"
ANT_FLAGS="-Dbinding.bgfx=false -Dbinding.meow=false -Dbinding.openvr=false
-Dbinding.remotery=false -Dbinding.sse=false -Dbinding.tootle=false
-Dbinding.vma=false -Dbinding.ovr=false"
# shellcheck disable=SC2086
ant $ANT_FLAGS compile-templates >/dev/null
# shellcheck disable=SC2086
ant $ANT_FLAGS generate >/dev/null

# --- Compile natives with NDK clang ---
COMMON="-shared -O2 -fPIC -DNDEBUG -DLWJGL_LINUX -DLWJGL_arm64
-include $ROOT/scripts/ainocraft-ffi-compat.h
-I$JAVA8_HOME/include -I$JAVA8_HOME/include/linux
-I$WORK/libffi-install/include
-Imodules/lwjgl/core/src/main/c -Imodules/lwjgl/core/src/main/c/linux"

# shellcheck disable=SC2086
"$CC" $COMMON -o "$OUT/liblwjgl.so" \
    modules/lwjgl/core/src/main/c/*.c \
    modules/lwjgl/core/src/generated/c/*.c \
    "$WORK/libffi-install/lib/libffi.a" -ldl -lm

# shellcheck disable=SC2086
"$CC" $COMMON -Imodules/lwjgl/opengl/src/main/c \
    -o "$OUT/liblwjgl_opengl.so" \
    $(ls modules/lwjgl/opengl/src/generated/c/*.c | grep -v WGL) -ldl -lm

# shellcheck disable=SC2086
"$CC" $COMMON -include string.h -Imodules/lwjgl/stb/src/main/c \
    -o "$OUT/liblwjgl_stb.so" \
    modules/lwjgl/stb/src/generated/c/*.c -ldl -lm

cp "$SRC/LICENSE.md" "$OUT/LICENSE-lwjgl.txt"
for lib in liblwjgl.so liblwjgl_opengl.so liblwjgl_stb.so; do
    "$NDK_BIN/llvm-strip" "$OUT/$lib"
    SIZE="$(stat -c%s "$OUT/$lib")"
    SHA="$(sha256sum "$OUT/$lib" | cut -d' ' -f1)"
    printf '{"name": "%s", "sha256": "%s", "size": %s}\n' "$lib" "$SHA" "$SIZE" \
        > "$OUT/$lib.json"
    echo "Built $OUT/$lib ($SIZE bytes, sha256 $SHA)"
done
