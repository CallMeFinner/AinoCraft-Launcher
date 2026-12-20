# Building

## What you need

- Rust (pinned by `rust-toolchain.toml`) with the
  `aarch64-linux-android` target, plus `cargo-ndk`.
- Android SDK platform 35, build-tools 35.0.0, NDK 27.2.12479018.
- JDK 17 (Gradle + compiling `hello/Hello.java` to Java 8
  bytecode).
- Gradle 8.11.1. There is no Gradle wrapper in the repo yet
  (the wrapper jar is binary); CI installs Gradle directly.

## Checks (no phone needed)

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p ainocraft-runtime --target aarch64-linux-android
cargo check -p ainocraft-app --target aarch64-linux-android
```

The Android-target checks need the NDK linker configured, which
`cargo-ndk` sets up; plain `cargo check --target ...` may fail to
link build scripts without it. CI is the authority.

## APK (arm64, debug-signed)

```
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs \
  build -p ainocraft-app --release
cd android && gradle assembleDebug --no-daemon
```

Gradle's `compileHelloJar` task compiles `hello/Hello.java` into
`android/app/src/main/assets/hello.jar` during the build; the jar
is generated, never committed. Likewise, `generateLauncherIcon`
decodes `android/icon/ic_launcher.png.b64` into the transparent
launcher icon PNG under `android/app/src/main/res/drawable/`.
The APK lands at
`android/app/build/outputs/apk/debug/app-debug.apk`.

## CI

GitHub Actions workflow (`.github/workflows/android.yml`) runs the
checks, builds the Rust library with cargo-ndk, packages the APK
with Gradle, and uploads it as an artifact. The workflow file is
maintained by the repo owner; see the workflow itself for exact
versions.
