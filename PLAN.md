# AinoCraft Launcher — Plan

Created 2026-12-20. Status: Phase 0a proof implemented; first CI
run (2026-12-20, run #1 on `67b34ef`) passed Checks but failed in
the APK job at Gradle packaging — fix pushed, awaiting rebuild +
OPPO A3x device test (pushed is not verified). The proof
app downloads the pinned OpenJDK 8 ARM64 runtime, starts the JVM
in-process in a :game process, runs a hello jar, traps
System.exit(7), and shows output on a checker screen. It does not
prove Minecraft, graphics, LWJGL, input, or sign-in yet.
Route decided 2026-12-20 by kaizen: **from scratch, pure Rust core**,
other languages only where truly needed.

## Goal

Play Minecraft: Java Edition on Android, with your own Microsoft
account that owns the game. No game files distributed, no cracked
accounts. First target device: OPPO A3x (Adreno 610, 90 Hz).

## Language rule

Rust is the core, same rule as AinsoftStudio-Engine: if it can be
done in Rust, it is done in Rust. Launcher logic, interface, account
flow, downloading, version/instance management, launch building,
touch controls, and settings are all ours, in Rust.

Three parts cannot be Rust, because the game itself demands them.
These are existing open-source components we bundle or download,
with their licenses and credits kept — not code we pretend is ours:

1. **Java runtime (OpenJDK, ARM64 Android build).** Minecraft is a
   Java program; only a JVM can run it. Writing our own JVM is a
   multi-year project of its own, so the launcher ships/downloads
   an OpenJDK runtime matched to the Minecraft version (Java 8 for
   1.16.5 and older, 17 for 1.18–1.20.4, 21 for 1.20.5+).
2. **LWJGL natives + GLFW/OpenAL bridges.** The game talks to the
   window, input, and sound through LWJGL; Android needs patched
   native libraries for that.
3. **Graphics translation (GL4ES / Zink / similar).** The game draws
   with desktop OpenGL; mobile GPUs speak OpenGL ES / Vulkan. A
   translation layer converts between them.

A thin Android shell (manifest, Gradle packaging) exists only to
make an APK. No launcher logic lives outside Rust.

## Architecture (Rust crates, one job each)

- `ainocraft-core` — version manifest parsing, download + SHA-1
  verification, instance folders, launch argument building.
- `ainocraft-auth` — Microsoft sign-in (device-code flow, no
  password ever touches the app), token storage, ownership check.
- `ainocraft-runtime` — Java runtime download/extract/verify,
  environment setup, starting the JVM process, log capture.
- `ainocraft-input` — touch control layout, mapping touches to the
  key/mouse events the game expects.
- `ainocraft-app` — Android entry point and interface (same stack
  as AinsoftStudio-Engine: NativeActivity + winit + egui).

## Phases (each needs kaizen's device PASS before the next)

0. **Proof first, biggest risk first.** Split in two:
   - **0a — JVM survival.** A minimal Rust app on the A3x starts the
     bundled OpenJDK in-process (dlopen + JNI launch, the way mobile
     launchers must do it — there is no `java` binary to exec) and
     runs a hello-world jar, showing its output on screen. Exit
     trapping and relaunch are proven here, in a separate game
     process so a game crash cannot kill the launcher.
   - **0b — Runtime sourcing.** Decide bundle-in-APK vs first-run
     download for the Java runtime, measured by size on device.
   If Java cannot run on the phone, nothing else matters — so this
   is proven before any UI work. A small native shim (C/JNI) for
   JVM launch, EGL surface handoff, and input bridging is expected
   "other language only if needed" work; all logic around it stays
   Rust. AWT/installer-GUI support is deferred — not needed to play.
1. **Launcher shell.** Mockup approved by kaizen, then the Rust
   interface: home, version picker, settings, FPS/log view.
2. **Account + download.** Microsoft sign-in, ownership check,
   version list from Mojang's manifest, game files downloaded from
   Mojang's servers and verified.
3. **First launch.** Vanilla **1.16.5** boots to the title screen
   on the A3x — kaizen's decision 2026-12-20, chosen because it is
   light on low-end phones, knowing the trade-off from research:
   Java 8 drags in legacy paths (unpack200, old LWJGL) that a
   Java 17+ version would avoid. Newer versions come after 1.16.5
   is playable.
4. **Playable.** Graphics translation tuned for Adreno 610,
   touch controls, performance presets (Low/Balanced/High),
   measured FPS on device, one change at a time. Renderer is a
   user-visible choice with an Auto default: **GL4ES** (OpenGL →
   OpenGL ES, safe fallback) and **Zink** (OpenGL → Vulkan, Mesa).
   Minecraft 1.16.5 itself only speaks OpenGL, so Vulkan reaches
   the GPU through Zink translation, not as the game's own
   renderer. Auto probes the device and picks; the A3x default is
   decided by measured FPS and stability on device, not assumed.
   A crash on one renderer falls back to the other. The native
   libraries (LWJGL, OpenAL, FreeType, GL4ES) ship as a
   downloadable, SHA-256-pinned native pack, the same pattern as
   the Java runtime, so the APK stays small; Zink is an optional
   second pack. GLFW has no native library on Android: window and
   input are our own stub jar plus bridge callbacks.
5. **Release.** Signed APK on GitHub Releases, honest device
   requirements, account-ownership rule up front.
6. **Later.** Fabric/Forge mods, modpacks, server list, skins,
   controller/keyboard-mouse, Tagalog language.

## Version support goal: all versions, in waves

Yes — the end goal is every Java Edition version in the picker,
downloaded from Mojang's version manifest. It cannot all land at
once, because each era of the game needs a different Java runtime
and library set. Support expands in waves, each wave device-tested:

1. **1.16.5 first** (Java 8) — light on low-end phones.
2. **1.13–1.16.4 + 1.17–1.20.4** (Java 8/16/17, LWJGL 3 era).
3. **1.20.5 and newer** (Java 21+, heavier; per-device renderer
   choice matters most here).
4. **1.12.2 and older, Alpha/Beta** (LWJGL 2 era — needs its own
   compatibility shim; license-clean replacement required, since
   the known shim's license is unclear).
5. **Snapshots** — same pipeline as releases, shown only when the
   user turns them on.

The version picker only lists a version as playable once its wave
has passed on the A3x; unsupported versions are shown as coming,
never as broken buttons.

## Rules

- Own Microsoft account that owns Minecraft: Java Edition, always.
- No game files, assets, or accounts distributed by this project.
- Bundled components keep their licenses and credits, never removed.
- One change at a time; compare against the last known-good build;
  revert first if a change makes the phone result worse.
- Pushed is not verified: build green and phone test are separate
  claims, reported separately.
- Mockup approved before interface code, detailed and accurate to
  exactly what is being added.
