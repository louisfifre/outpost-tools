# Outpost Tools

<!-- Header picture, to come: a pillager outpost in the game, the world stretching far behind it.
     Save it as docs/shots/outpost.png, then replace this comment with:
     ![A pillager outpost in Minecraft, the world stretching far behind it](docs/shots/outpost.png) -->

Outpost Tools is a launcher for Minecraft: Java Edition, on Windows. You add the modpacks you play, you press Play, and the game starts. A few tools for the game live in the same window.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/shots/home-dark.png"><img alt="Home: the profiles, each with its play button, and the servers" src="docs/shots/home-light.png" width="700"></picture>

## What it does

- **It plays your modpacks.** Give it a pack's file and it downloads the mods. Each pack becomes a profile with its own play button.
- **It keeps a profile's mods in order.** Update a mod, remove one, or add one from [Modrinth](https://modrinth.com/mods).
- **It stays in its folder.** It installs nothing in Windows. To remove it, delete its folder.

Two more tools are on the way: a server on your own PC, and a map of a world before anyone explores it.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/shots/preview-dark.png"><img alt="The world preview: a map of a world, drawn before anyone explores it" src="docs/shots/preview-light.png" width="700"></picture>

## Install

You need a PC with Windows 10 or 11, and a Microsoft account that owns Minecraft: Java Edition.

1. **Download** `outpost-tools-<version>-windows-x64.zip` from the [Releases page](https://github.com/louisfifre/outpost-tools/releases/latest).
2. **Extract** the zip into a folder of its own, for example in Documents.
3. **Start** `outpost-tools.exe`. Windows warns about an unknown app the first time: choose More info, then Run anyway.
4. **Follow the set-up.** It downloads Java and Prism Launcher, the program that starts the game, then asks you to sign in with your Microsoft account.

   <picture><source media="(prefers-color-scheme: dark)" srcset="docs/shots/setup-dark.png"><img alt="The set-up, at its first step" src="docs/shots/setup-light.png" width="700"></picture>

5. **Add your pack.** On Home, choose From a file and pick the pack's file. Its name ends in `.mrpack`.

   <picture><source media="(prefers-color-scheme: dark)" srcset="docs/shots/from-file-dark.png"><img alt="A pack read from its file, with its mods and the Add button" src="docs/shots/from-file-light.png" width="700"></picture>

6. **Play.** Press the play button on the pack's line. The first start downloads the game, which takes a while.

If something goes wrong, the file `data\launcher.log` in the program's folder says what happened.

## An early version

Outpost Tools is young. It is not signed, so Windows warns once. It does not update itself: a new version is a new download.

[docs/development.md](docs/development.md) tells what is not built yet, how the program works and how to build it.

## Licence

Outpost Tools is made by [louisfifre](https://github.com/louisfifre), under the [GNU General Public License v3.0](LICENSE). Third-party parts keep their own licences: see [THIRD-PARTY.md](THIRD-PARTY.md).

Minecraft is a trademark of Mojang. Outpost Tools is not an official Minecraft product, and is not approved by or associated with Mojang or Microsoft.
