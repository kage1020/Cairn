---
title: "ワールドに置く"
description: コンパイルした構造ファイルを Minecraft のワールドに入れます。Java では cairn install、Bedrock ではストラクチャーブロックかビヘイビアーパックを使います。
---

`cairn compile` が作るのは構造ファイルまでです。このページでは、そのファイルを [Java](#java-版) と [Bedrock](#bedrock-版) のワールドに入れます。例には[チュートリアル](/ja/tutorial/)の `cottage` を使いますが、自分のファイルでも手順は同じです。

どちらのエディションでも、次の 2 つは共通です。

- **ワールドでチートを有効にしておきます。** コマンドを実行できるようにするためです。クリエイティブモードにもしておいてください。
- **構造は、いちばん小さい角の位置で置きます。** 指定した点から東と南へ、軒の出も含めて建ち、正面は南を向きます。いちばん下の段は床なので、`~ ~-1 ~` とすると、立っている地面と床の高さがそろいます。

## Java 版

`cairn install` で、ファイルをワールドのフォルダに入れます。

```sh
cairn install cottage.nbt --world ~/.minecraft/saves/MyWorld
```

フォルダはワールドの名前で、次の `saves` フォルダの中にあります。

| システム | `saves` フォルダ |
|---|---|
| Windows | `%APPDATA%\.minecraft\saves` (PowerShell では `$env:APPDATA\.minecraft\saves`) |
| macOS | `~/Library/Application Support/minecraft/saves` |
| Linux | `~/.minecraft/saves` |

サーバーのワールドは、`.jar` の隣の `world` フォルダです。空白の入ったパスは引用符で囲んでください。

次に、ゲームの中で実行します。

```text
/place template minecraft:cottage ~ ~-1 ~
```

位置のあとには `clockwise_90` のような回転も書けます。`--replace` を付けて前のファイルに上書きしたときは、先に `/reload` を実行してください。開いているワールドは、一度読んだファイルを覚えているからです。

**ファイルは、ワールドのバージョンに合わせます。** `cairn install` は、ワールドを最後に保存したリリースを読みます。別のリリース向けのファイルは入れず、コンパイルに使う `--target` を示します ([バージョンとエディション](/ja/spec/versioning-editions/#バージョンをまたいだ適用))。

**ストラクチャーブロック** でも同じファイルを読み込めます。`/give @s structure_block` で手に入れて置き、ロードモードに切り替えて、名前に `minecraft:cottage` と書きます。ボタンを 1 回押すと範囲が表示され、もう 1 回押すと建ちます。

**schematic の mod** は別の形式を読みます。`cairn compile --structure-format litematic` は Litematica 向けの、`--structure-format schem` は WorldEdit と、その schematic を読むツール向けのファイルを書き出します。

**site** は、建物と通路ごとに 1 つのファイルになります。`cairn install` にロックファイルと一緒に全部渡すと、まとめて置く関数も入ります ([チュートリアル](/ja/tutorial/#6-複数の建物を並べる))。

## Bedrock 版

Bedrock 向けにコンパイルすると、`cottage.mcstructure` ができます。

```sh
cairn compile cottage.crn --edition bedrock --target 1.21.60
```

### Windows: ストラクチャーブロック

1. `/give @s structure_block` を実行し、ブロックを置いて開きます。
2. モードを **ロード** (Load) に切り替え、**インポート** (Import) を押して `cottage.mcstructure` を選びます。
3. 枠が、建つ場所を示します。オフセットで動かし、回転で向きを変えられます。
4. **ロード** を押します。

インポートのボタンがあるのは Windows のゲームだけです。スマートフォンやタブレットで遊ぶときと、同じ建物を何度も置くときは、パックを使います。

### どのシステムでも: ビヘイビアーパック

ビヘイビアーパックは、ゲームがワールドに加えるファイルのフォルダです。構造ファイルを入れたパックを作ります。

```text
cairn-builds/
├── manifest.json
└── structures/
    └── cottage.mcstructure
```

`manifest.json` の中身は、これで全部です。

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

ゲームは 2 つの `uuid` でパックを見分けます。2 つ目のパックには、新しい値を 2 つ書いてください。macOS と Linux では `uuidgen`、PowerShell では `New-Guid` が表示します。

1. `manifest.json` と `structures` の 2 つを、外側のフォルダは含めずに zip ファイルに圧縮し、名前を `cairn-builds.mcpack` に変えます。macOS と Linux では次のとおりです。

   ```sh
   cd cairn-builds && zip -r ../cairn-builds.mcpack manifest.json structures
   ```

2. 遊ぶ端末でそのファイルを開きます。Minecraft が起動して取り込みます。
3. ワールドの設定の **ビヘイビアーパック** で「Cairn builds」を有効にし、ワールドを開きます。
4. 次を実行します。

   ```text
   /structure load "mystructure:cottage" ~ ~-1 ~
   ```

`mystructure` は、`structures` の直下に置いたファイルの名前空間です。位置のあとには `90_degrees` のような回転も書けます。

パックに入れた建物を変えるときは、ファイルを差し替え、2 つの `version` の最後の数字を上げて、もう一度取り込みます。Windows では、作っている間はもっと手軽な方法があります。フォルダそのものを `%APPDATA%\Minecraft Bedrock\users\shared\games\com.mojang\development_behavior_packs` に置くと、ワールドを開くたびにゲームがファイルを読み直します。

**site** は建物と通路ごとに 1 つのファイルになり、`cairn compile` は最後に、それらを置く `/structure load` の行を表示します。全部のファイルを `structures` に入れ、同じ位置からその行を順に実行してください。行の先頭の `/` を取ってパックの `functions/hamlet.mcfunction` に保存すれば、`/function hamlet` でまとめて実行できます。
