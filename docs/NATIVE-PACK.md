# Native pack

The native libraries Minecraft needs ship as a downloadable,
SHA-256-pinned pack, the same pattern as the Java runtime, so the
APK stays small. The manifest format and verifier live in
`crates/ainocraft-core/src/native_pack.rs`.

## Pieces

| Library | Job | Built by |
|---|---|---|
| `libgl4es_114.so` | OpenGL to OpenGL ES renderer (default) | `scripts/build-gl4es.sh` |
| `liblwjgl.so`, `liblwjgl_opengl.so`, `liblwjgl_stb.so` | LWJGL natives | `scripts/build-lwjgl.sh` |
| `libopenal.so` | Sound | `scripts/build-openal-freetype.sh` |
| `libfreetype.so` | Fonts | `scripts/build-openal-freetype.sh` |

GLFW has no native library on Android; window and input are our
own stub jar plus bridge callbacks. Zink/OSMesa is an optional
second pack later, with GL4ES as the fallback.

## Building GL4ES

Needs git, cmake, make, and `ANDROID_NDK_HOME` pointing at NDK
r27 (the same NDK version CI installs):

```sh
ANDROID_NDK_HOME=/path/to/android-ndk-r27c bash scripts/build-gl4es.sh
```

Output lands in `build/native-pack/arm64-v8a/`:
`libgl4es_114.so`, its `LICENSE-gl4es.txt`, and a manifest
fragment JSON with size and SHA-256. Local proof on 2026-12-21:
arm64 ELF, 1,413,840 bytes stripped, about 1,223 exported `gl*`
symbols, needs only `libm`/`libdl`/`libc`. Device load test is
still pending.

## Building LWJGL natives

Upstream LWJGL 3.3.3 has no Android build; `scripts/build-lwjgl.sh`
is our patch set on pinned upstream source (binding selection,
static libffi, NDK clang compile, FFI ABI compat header, WGL
excluded). Needs ant and JDK 8 (`JAVA8_HOME`) plus the NDK.
Local proof on 2026-12-21: `liblwjgl.so` 373 KB unstripped with
1,028 JNI symbols, `liblwjgl_opengl.so` 533 KB with 2,228 JNI
symbols, `liblwjgl_stb.so` 352 KB, all arm64 ELF. OpenAL Soft 1.24.3 (OpenSL backend, 1.6 MB stripped) and
FreeType 2.13.3 (755 KB stripped) also built locally on
2026-12-21 via `scripts/build-openal-freetype.sh`; device load
test is pending. Our GLFW stub jar (`java/glfw-stub/`, 44
files, pure Java) compiles on JDK 8 and passes a smoke test
(init, window, key/cursor callbacks, framebuffer size,
video mode, swap, close).

## Pack assembly + download

`scripts/assemble-native-pack.sh` collects the built libraries
and stub jar, writes `manifest.json` (version, ABI, per-file
SHA-256 + size, notices), and packs a flat tar.xz. Local proof
2026-12-21: 11 files, archive 1,523,784 bytes. Publish it as
release asset `native-pack-v1/ainocraft-native-pack-arm64-v8a.tar.xz`,
then pin SHA-256 + size in `NATIVE_PACK_DOWNLOAD`
(`crates/ainocraft-core/src/native_pack.rs`) in the same commit.
App side: `ensure_native_pack` in ainocraft-runtime reuses a
verified install, otherwise downloads (checksum-pinned),
extracts, and verifies every file against the manifest. Until
the pin is filled it fails with a clear "not published" error.

## Surface/EGL bridge

`crates/ainocraft-app/src/egl_bridge.rs`: takes the winit
window's ANativeWindow, dlopens libEGL.so, creates GLES2
context + window surface, makes it current on the game thread
before JVM start, and exports the JNI swap entry the GLFW stub
calls (`Bridge.nativeSwapBuffers`, library path from
`-Dainocraft.bridgeLib`). Launch flow reports pack status, then
EGL status, and blocks with a clear message if no surface.
Android target compile-checked locally; device triangle test
pending. Known gap: checker wgpu UI still owns the surface
until launch; hand-off ordering needs the device test.

## Triangle test (Phase 3 gate)

Launcher button "Triangle test" starts :game in Triangle mode:
ensure native pack, init EGL, ensure Java runtime, run
`triangle.jar` (built by Gradle from `java/triangle-test/`)
with the stub jar on the classpath. Triangle loads all pack
libraries, creates the stub window, draws 300 frames of a
colored triangle through GL4ES (JNI draw in egl_bridge.rs),
swaps via the stub, prints `AINOCRAFT-TRIANGLE-OK frames=300
fps=N`, exits 7. PASS line in the checker log + visible
triangle on the A3x is the gate. Blocked until the pack
release is published or a verified pack is sideloaded into
app storage `native-pack/`.

## CI step (paste into `.github/workflows/android.yml`)

The GitHub connection cannot edit workflow files, so this step is
pasted by the repo owner into the APK job after the NDK setup
step. It builds GL4ES and uploads the pack piece as an artifact:

```yaml
      - name: Build GL4ES native pack piece
        run: bash scripts/build-gl4es.sh

      - name: Upload native pack piece
        uses: actions/upload-artifact@v4
        with:
          name: native-pack-arm64-v8a
          path: build/native-pack/arm64-v8a/
```

`ANDROID_NDK_HOME` is already exported by the existing NDK setup
step in the workflow.
