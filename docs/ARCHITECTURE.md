# Architecture

Status: Phase 0a proof. This document describes what exists now,
not the finished launcher. See `PLAN.md` for the roadmap.

## Shape

Pure Rust core, Android packaging shell, two processes:

- **Launcher process** (`MainActivity`): checker screen with a Run
  button and the shared status log.
- **Game process** (`GameActivity`, `android:process=":game"`):
  downloads/extracts the Java runtime, starts the JVM in-process,
  runs the hello jar, reports output and exit code. A JVM crash or
  exit here cannot kill the launcher, and closing this process
  gives the next run a completely fresh JVM.

Both activities are tiny `NativeActivity` Java stubs with no
logic; they exist so Android gives each process its own activity
class. Everything else is Rust.

## Crates

- `ainocraft-runtime` — runtime pack pin (URL + SHA-256), download
  with progress and checksum verification, tar.xz extraction with
  path-safety checks, and in-process JVM launch:
  - environment setup (`JAVA_HOME`, `HOME`, `TMPDIR`,
    `LD_LIBRARY_PATH`),
  - dlopen of the runtime libraries in dependency order,
  - `JLI_Launch` entry (the desktop `java` launcher's entry),
  - stdout/stderr redirected to a log file for display,
  - a small C shim (`native/exit_shim.c`, ours) that traps
    `exit()`/`_exit()` while a JVM run is armed, so
    `System.exit(7)` returns control with code 7 instead of
    killing the process. If interposition ever fails to bind on a
    device, the :game process isolation is the fallback.
- `ainocraft-app` — NativeActivity entry, wgpu/egui checker
  screen, proof flow, and the thin JNI bridge (start :game
  activity, read `hello.jar` asset, finish/kill game process).

## Runtime pack

OpenJDK 8 Android ARM64 (1.8.0_482), downloaded at first run from
the pinned release asset in `crates/ainocraft-runtime/src/pack.rs`
(SHA-256 verified before extraction). The pack contains `rt.jar`
and no `.pack` files, so no unpack200 step is needed. Installed
layout under app-private storage:

```
files/
  runtime-jre8/          <- JAVA_HOME (bin/, lib/, release, LICENSE)
  runtime-jre8.verified  <- checksum marker for the installed pack
  jre8-android-arm64.tar.xz
  hello.jar              <- copied from APK assets
  status.log             <- shared checker status lines
  jvm-output.log         <- captured Java stdout/stderr
```

## What Phase 0a proves, and what it does not

Proves (on the OPPO A3x, by screenshot): runtime download +
checksum + extraction, dlopen of the JVM libraries, in-process
`JLI_Launch`, hello jar output capture, `System.exit(7)` survival,
and a second run in a fresh game process.

Does not prove: Minecraft itself, graphics/surface handoff,
LWJGL, touch input, Microsoft sign-in, or any version download.
Those are later phases in `PLAN.md`.
