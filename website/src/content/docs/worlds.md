---
title: Put it in your world
description: Take a compiled structure file into a Minecraft world, with cairn install on Java and with a structure block or a behavior pack on Bedrock.
---

`cairn compile` ends at a structure file. This page takes that file into a world, on
[Java](#java-edition) or on [Bedrock](#bedrock-edition). It uses the `cottage` of the
[tutorial](/tutorial/); your own file goes the same way.

Two things are the same in both editions:

- **The world needs cheats turned on**, which lets you run commands. Be in Creative mode too.
- **A structure is placed by its low corner.** It stands to the east and south of the point you
  name, its overhang included, with its front facing south. Its bottom row is the floor, so
  `~ ~-1 ~` lays the floor level with the ground you stand on.

## Java Edition

`cairn install` copies the file into the world's folder:

```sh
cairn install cottage.nbt --world ~/.minecraft/saves/MyWorld
```

The folder has the world's name, in the `saves` folder of your system:

| System | `saves` folder |
|---|---|
| Windows | `%APPDATA%\.minecraft\saves`, which PowerShell writes `$env:APPDATA\.minecraft\saves` |
| macOS | `~/Library/Application Support/minecraft/saves` |
| Linux | `~/.minecraft/saves` |

A server keeps its world in the folder `world` beside its `.jar`. Put a path that holds a space in
quotes.

Then, in the game:

```text
/place template minecraft:cottage ~ ~-1 ~
```

`/place template` takes a rotation after the position, such as `clockwise_90`. When you install the
file again over an older one, with `--replace`, run `/reload` first: a world that is open keeps the
one it has read.

**The file has to fit the world's version.** `cairn install` reads which release last saved the
world. It refuses a file built for another one and names the `--target` to compile for
([Versioning and Editions](/spec/versioning-editions/#cross-version-application)).

**A structure block** loads the same file. Get one with `/give @s structure_block`, place it, switch
it to Load, and give it the name `minecraft:cottage`. The first press of its button shows the
outline, and the second builds.

**A schematic mod** reads another format. `cairn compile --structure-format litematic` writes one
for Litematica, and `--structure-format schem` one for WorldEdit and the tools that read its
schematics.

**A site** compiles to one file per building and path. `cairn install` takes them all with the
lockfile, and adds one function that places them
([Tutorial](/tutorial/#6-several-buildings)).

## Bedrock Edition

Compile for Bedrock, which writes `cottage.mcstructure`:

```sh
cairn compile cottage.crn --edition bedrock --target 1.21.60
```

### On Windows: a structure block

1. Run `/give @s structure_block`, place the block and open it.
2. Switch it to **Load**, press **Import**, and pick `cottage.mcstructure`.
3. The outline shows where the build will stand. Move it with the offset, and turn it with the
   rotation.
4. Press **Load**.

Only the Windows game has the Import button. On a phone or a tablet, and for a build you place
often, use a pack.

### On any system: a behavior pack

A behavior pack is a folder of files the game adds to a world. Make one with the structure in it:

```text
cairn-builds/
├── manifest.json
└── structures/
    └── cottage.mcstructure
```

`manifest.json` is the whole of this:

```json
{
  "format_version": 2,
  "header": {
    "name": "Cairn builds",
    "description": "Structures compiled with Cairn",
    "uuid": "30b6cb72-4168-4920-883f-f8881db9340c",
    "version": [1, 0, 0],
    "min_engine_version": [1, 21, 0]
  },
  "modules": [
    {
      "type": "data",
      "uuid": "07abfaba-1d81-44b0-ad67-0ac3b99a3626",
      "version": [1, 0, 0]
    }
  ]
}
```

The two `uuid`s are how the game tells packs apart. For a second pack write two new ones, which
`uuidgen` prints on macOS and Linux, and `New-Guid` in PowerShell.

1. Compress `manifest.json` and `structures` into a zip file, those two and not the folder round
   them, and rename it to `cairn-builds.mcpack`. On macOS and Linux:

   ```sh
   cd cairn-builds && zip -r ../cairn-builds.mcpack manifest.json structures
   ```

2. Open that file on the device you play on. Minecraft starts and imports it.
3. In the world's settings, activate "Cairn builds" under **Behavior Packs**, and open the world.
4. Run:

   ```text
   /structure load "mystructure:cottage" ~ ~-1 ~
   ```

`mystructure` is the namespace of every file that lies straight in `structures`. The command takes a
rotation after the position, such as `90_degrees`.

To change a build that is in a pack, replace its file, raise the last number of both `version`s, and
import the pack again. On Windows there is a shorter way while you work: keep the folder itself in
`%APPDATA%\Minecraft Bedrock\users\shared\games\com.mojang\development_behavior_packs`, where the
game reads its files anew each time it opens the world.

**A site** compiles to one file per building and path, and `cairn compile` ends with the
`/structure load` lines that place them. Put every file in `structures` and run the lines from one
spot. Or save the lines, without the `/`, as `functions/hamlet.mcfunction` in the pack, and
`/function hamlet` runs them all.
