#!/usr/bin/env bash
# Build the AinoCraft GLFW stub jar (pure Java, no native libglfw).
# Replaces the LWJGL glfw jar on the Minecraft classpath; the
# Android surface/EGL context is owned by the AinoCraft bridge.
# Needs JDK 8 (JAVA8_HOME) and the LWJGL core jar for
# org.lwjgl.PointerBuffer (LWJGL_CORE_JAR).
# Output: build/native-pack/ainocraft-glfw-stub.jar
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
: "${JAVA8_HOME:?set JAVA8_HOME to a JDK 8 install}"
: "${LWJGL_CORE_JAR:?set LWJGL_CORE_JAR to the LWJGL core jar}"
OUT="$ROOT/build/native-pack"
CLASSES="$ROOT/build/glfw-stub/classes"
mkdir -p "$OUT" "$CLASSES"
find "$ROOT/java/glfw-stub/src" -name '*.java' > "$ROOT/build/glfw-stub/sources.txt"
"$JAVA8_HOME/bin/javac" -cp "$LWJGL_CORE_JAR" -d "$CLASSES" @"$ROOT/build/glfw-stub/sources.txt"
"$JAVA8_HOME/bin/jar" cf "$OUT/ainocraft-glfw-stub.jar" -C "$CLASSES" .
SIZE="$(stat -c%s "$OUT/ainocraft-glfw-stub.jar")"
SHA="$(sha256sum "$OUT/ainocraft-glfw-stub.jar" | cut -d' ' -f1)"
printf '{"name": "ainocraft-glfw-stub.jar", "sha256": "%s", "size": %s}\n' "$SHA" "$SIZE" \
    > "$OUT/ainocraft-glfw-stub.jar.json"
echo "Built $OUT/ainocraft-glfw-stub.jar ($SIZE bytes, sha256 $SHA)"
