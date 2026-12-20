# AinoCraft Launcher — Plan

Created 2026-12-20. Status: planning, no code yet.

## Goal

Play Minecraft: Java Edition on Android, with your own Microsoft
account that owns the game. No game files distributed, no cracked
accounts.

## The two routes

### Route A — Fork Amethyst-Android (recommended)

PojavLauncher (the launcher that proved Java Edition on Android) is
archived; its repository names AngelAuraMC/Amethyst-Android as the
successor. Forking it gives us, on day one:

- Java runtimes that run on Android (multiple versions, matched to
  the Minecraft version being launched)
- Graphics translation layers for mobile GPUs
- Microsoft account sign-in and version downloading
- Touch controls, mod loader support (Fabric/Forge)

Our work then goes where players feel it: first-run setup, control
layout, performance defaults for low-end phones (Adreno 610 class),
and the Ainsoft interface. License obligations stay: source open,
upstream credits and notices kept. This repo is GPL-3.0; LGPL-3.0
upstream code can be combined under GPL-3.0 as the LGPL permits,
with its notices intact.

Cost: we inherit a large codebase we did not write, and must learn it
before changing it safely.

### Route B — From scratch

Write our own launcher UI, account flow, version manager, and then
still solve the Java runtime and graphics translation problems —
which are the hard 90% and took the PojavLauncher team years.

Cost: months before the game even opens. Not recommended as the
first version; possible later once we understand the stack from
Route A.

## Phases (Route A)

1. **Repo + fork.** Create `CallMeFinner/AinoCraft-Launcher`, fork
   Amethyst-Android into it (or start from its code with history and
   credits), confirm it builds in GitHub Actions.
2. **First phone test.** Install the unmodified build on the OPPO
   A3x, sign in, launch a version, record FPS and problems. This is
   the known-good baseline; every later change compares against it.
3. **Rebrand.** Name, icon (Aino), interface theme. Mockup approved
   before code, per project rules.
4. **Low-end defaults.** Renderer choice, memory allocation, render
   distance and control layout tuned for Adreno 610-class phones,
   measured on device, one change at a time.
5. **Release.** Signed APK through GitHub Releases, with honest
   device requirements and the account-ownership rule up front.

Each phase needs a device PASS before the next one starts.

## Rules

- Own Microsoft account that owns Minecraft: Java Edition, always.
- No game files, assets, or accounts distributed by this project.
- Upstream license and credits are kept, never removed.
- One change at a time; compare against the last known-good build;
  revert first if a change makes the phone result worse.
- Pushed is not verified: build green and phone test are separate
  claims, reported separately.
