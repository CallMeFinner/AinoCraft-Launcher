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

The reference point for this kind of launcher is PojavLauncher, which
is now archived; its own repository names Amethyst-Android as the
successor. Building the runtime and graphics layers from zero is years
of work, so the realistic route is to fork the maintained open-source
launcher, keep its license and credits intact, and improve the parts
players feel: setup, controls, performance defaults for low-end
phones, and a clean Ainsoft interface.

Final route (fork vs. from-scratch) is decided in `PLAN.md` before any
code lands.

## Target device

Developed and tested first on a low-end Android phone
(OPPO A3x, Adreno 610, 90 Hz). If it runs well there, it runs well
almost anywhere.

## License

This repository is GPL-3.0 (see `LICENSE`). If the project forks
LGPL-3.0 upstream code, upstream copyright and license notices are
kept intact, and the combined work is distributed under GPL-3.0 as
the LGPL permits.
