# AinoCraft Launcher

An Android launcher for Minecraft: Java Edition, by Ainsoft.

> Status: planning. No release yet, no code in this repository yet.
> This README describes the goal and the rules the project will follow,
> not a finished product.

## What it is

AinoCraft Launcher aims to let you play Minecraft: Java Edition on an
Android phone: sign in with your own Microsoft account, pick a game
version, and play with touch controls designed for mobile.

## What it is not

- It is not Minecraft, and it is not made by Mojang or Microsoft.
- It does not include the game. You must own Minecraft: Java Edition
  on the Microsoft account you sign in with.
- It does not provide free or cracked accounts, and it never will.

## Why this is hard (in plain words)

Minecraft: Java Edition was made for computers. A phone is missing two
things the game expects:

1. A desktop Java runtime to run the game code.
2. Desktop OpenGL graphics, which mobile GPUs do not provide directly.

A mobile launcher has to supply both: a Java runtime that runs on
Android, and a graphics translation layer that converts the game's
drawing calls into ones a mobile GPU understands. Touch controls then
have to stand in for keyboard and mouse.

## Direction

Built from scratch with a pure Rust core: launcher logic, interface,
account flow, downloading, and touch controls are all Rust, written
for this project. Three existing open-source components are bundled
because the game itself demands them and they cannot be Rust: an
OpenJDK Java runtime (only a JVM can run a Java game), LWJGL native
libraries, and a desktop-OpenGL-to-mobile graphics translation layer.
Their licenses and credits stay intact. See `PLAN.md`.

## Target device

Developed and tested first on a low-end Android phone
(OPPO A3x, Adreno 610, 90 Hz). If it runs well there, it runs well
almost anywhere.

## License

This repository is GPL-3.0 (see `LICENSE`). Bundled third-party
components (OpenJDK, LWJGL, graphics translation) keep their own
licenses and copyright notices, listed in the app and in this repo
as they are added.
