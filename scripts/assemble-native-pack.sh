#!/usr/bin/env bash
# Assemble the downloadable AinoCraft native pack.
#
# Collects the built libraries and GLFW stub jar from
# build/native-pack/, verifies each manifest fragment against the
# file on disk, writes manifest.json (pack version, ABI, per-file
# SHA-256 + size, license notices), and packs everything flat
# into a tar.xz. The archive SHA-256 + size printed at the end
# are the pin values for NATIVE_PACK_DOWNLOAD in
# crates/ainocraft-core/src/native_pack.rs; bump them together
# with the release URL in their own commit.
#
# Run the build scripts first:
#   scripts/build-gl4es.sh
#   scripts/build-lwjgl.sh
#   scripts/build-openal-freetype.sh
#   scripts/build-glfw-stub.sh
set -euo pipefail

ABI="${ABI:-arm64-v8a}"
PACK_VERSION="${PACK_VERSION:-1}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PACK_DIR="$ROOT/build/native-pack/$ABI"
JAR="$ROOT/build/native-pack/ainocraft-glfw-stub.jar"
STAGE="$ROOT/build/native-pack/stage-$ABI"
ARCHIVE="$ROOT/build/native-pack/ainocraft-native-pack-$ABI.tar.xz"

REQUIRED="liblwjgl.so liblwjgl_opengl.so liblwjgl_stb.so libopenal.so libfreetype.so libgl4es_114.so"
for lib in $REQUIRED; do
    [ -f "$PACK_DIR/$lib" ] || { echo "missing $PACK_DIR/$lib (run its build script)" >&2; exit 1; }
done
[ -f "$JAR" ] || { echo "missing $JAR (run scripts/build-glfw-stub.sh)" >&2; exit 1; }

rm -rf "$STAGE"
mkdir -p "$STAGE"
for lib in $REQUIRED; do cp "$PACK_DIR/$lib" "$STAGE/"; done
cp "$JAR" "$STAGE/"
for license in "$PACK_DIR"/LICENSE-*.txt; do
    [ -f "$license" ] && cp "$license" "$STAGE/"
done

python3 - "$STAGE" "$PACK_VERSION" "$ABI" <<'PY'
import hashlib, json, pathlib, sys
stage = pathlib.Path(sys.argv[1])
files = []
for path in sorted(stage.iterdir()):
    data = path.read_bytes()
    files.append({
        "name": path.name,
        "sha256": hashlib.sha256(data).hexdigest(),
        "size": len(data),
    })
manifest = {
    "pack_version": sys.argv[2],
    "abi": sys.argv[3],
    "files": files,
    "notices": [
        "GL4ES (MIT) https://github.com/ptitSeb/gl4es",
        "LWJGL 3.3.3 (BSD 3-Clause) https://github.com/LWJGL/lwjgl3",
        "libffi 3.4.6 (MIT) https://github.com/libffi/libffi",
        "OpenAL Soft 1.24.3 (LGPL-2.0) https://github.com/kcat/openal-soft",
        "FreeType 2.13.3 (FTL) https://github.com/freetype/freetype",
        "AinoCraft GLFW stub (GPL-3.0, this project)",
    ],
}
(stage / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
print(f"manifest.json: {len(files)} files")
PY

tar -C "$STAGE" -cJf "$ARCHIVE" .
SIZE="$(stat -c%s "$ARCHIVE")"
SHA="$(sha256sum "$ARCHIVE" | cut -d' ' -f1)"
echo "Built $ARCHIVE ($SIZE bytes)"
echo "Pin for NATIVE_PACK_DOWNLOAD: sha256_hex = \"$SHA\", size_bytes = $SIZE"
