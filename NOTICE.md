# Third-party notices

AinoCraft Launcher is GPL-3.0 (see `LICENSE`). Components below
are not part of this repository's source; they are downloaded at
first run or bundled later, with their own licenses kept intact.

## OpenJDK 8 (Java runtime, downloaded at first run)

- What: OpenJDK 8 Android ARM64 runtime (1.8.0_482), used to run
  Minecraft: Java Edition and, in Phase 0a, the hello-world jar.
- License: GNU GPL version 2 with the Classpath Exception
  (GPLv2+CE). The runtime archive contains its own `LICENSE` and
  `THIRD_PARTY_README` files, extracted with it on device.
- Source/build: https://github.com/AngelAuraMC/angelauramc-openjdk-build
  (build scripts for the Android OpenJDK port; release
  `download_jre8`, asset `jre8-android-arm64.tar.xz`).
- The download URL and SHA-256 are pinned in
  `crates/ainocraft-runtime/src/pack.rs` and verified on device
  before extraction.

## Planned later components (not yet bundled)

- LWJGL native libraries — BSD-3-Clause.
- GL4ES / Mesa Zink graphics translation — MIT.

Minecraft itself is never distributed by this project; game files
are downloaded from Mojang with the player's own account.

## GL4ES (native pack renderer, downloaded pack)

- What: GL4ES OpenGL-to-OpenGL-ES translation library, built from
  upstream source at pinned commit
  `afa2a3466a91b6e84c284e95e7586107c4cbd869` by
  `scripts/build-gl4es.sh` with the Android NDK.
- License: MIT. The pack ships `LICENSE-gl4es.txt` beside the
  library.
- Source: https://github.com/ptitSeb/gl4es

## LWJGL + libffi (native pack, downloaded pack)

- What: LWJGL 3.3.3 natives (core, OpenGL, stb) built from
  upstream source at pinned commit
  `f0ec1437a6149dae00eaa27c47268e5e4efb129f` with our Android
  patches in `scripts/build-lwjgl.sh`; libffi 3.4.6 static.
- License: LWJGL BSD 3-Clause, libffi MIT. The pack ships
  `LICENSE-lwjgl.txt` beside the libraries.
- Source: https://github.com/LWJGL/lwjgl3 and
  https://github.com/libffi/libffi

## OpenAL Soft + FreeType (native pack, downloaded pack)

- What: OpenAL Soft 1.24.3 (`libopenal.so`, OpenSL backend) and
  FreeType 2.13.3 (`libfreetype.so`), built from upstream tags by
  `scripts/build-openal-freetype.sh` with the Android NDK.
- License: OpenAL Soft LGPL-2.0, FreeType License (FTL). The pack
  ships `LICENSE-openal.txt` and `LICENSE-freetype.txt`.
- Source: https://github.com/kcat/openal-soft and
  https://github.com/freetype/freetype
