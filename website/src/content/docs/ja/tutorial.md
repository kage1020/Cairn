---
title: "チュートリアル"
description: 1 棟のコテージから始めて、テーマ付きの塔、いくつかの部屋に分けた家、レッドストーン仕掛けの門番小屋、村へと進みます。
---

1 棟のコテージから村まで、考え方を 1 つずつ加えながら建てていきます。上から順に読んでください。先に [`cairn` をインストール](/ja/install/)しておきます。コードを[プレイグラウンド](/ja/playground/)に貼り付けても試せます。

コードはどれも、それだけで完結した 1 つのファイルです。示した名前で好きなフォルダに保存し、そのフォルダで、コードの下のコマンドを実行してください。

## 1. コテージを建てる

`cottage.crn` という名前で保存します。

```
@cairn 2026.06
@requires version>=1.20

theme medieval:
  slot floor -> @oak_planks
  slot wall  -> @cobblestone
  slot roof  -> @spruce_stairs
  slot glass -> @glass_pane

struct cottage size=9x7
  floor  mat_slot=floor
  walls  class=outer mat_slot=wall height=4 to_roof=true
  door   side=front at=center
  window class=small side=front offset=2 y=2 size=1x2 sym=true mat_slot=glass
  roof   kind=gable mat_slot=roof overhang=1
```

遊んでいる Minecraft に合わせてコンパイルします。`--target` はそのバージョンです。Cairn が対応するバージョンは `cairn info cottage.crn` が一覧にします。

```sh
cairn compile cottage.crn --edition java    --target 1.21.4
cairn compile cottage.crn --edition bedrock --target 1.21.60
```

1 行目は Java が読み込む `cottage.nbt` を、2 行目は Bedrock が読み込む `cottage.mcstructure` を書き出します。どちらも、ゲームに入れる手順は[ワールドに置く](/ja/worlds/)にあります。Java なら、ワールドのフォルダを指定してもう 1 つコマンドを実行し、ゲームの中で `/place template minecraft:cottage` を実行するだけです。

```sh
cairn install cottage.nbt --world ~/.minecraft/saves/MyWorld
```

これは Linux での場所です。Windows では `%APPDATA%\.minecraft\saves`、macOS では `~/Library/Application Support/minecraft/saves` の中にワールドのフォルダがあります。

**書きながら確かめます。** `cairn check` は、どこが間違いで、何なら正しく、どう直せばよいかを知らせます。ファイルは書き出しません。`cairn lower` は、ビルドの各層をターミナルに描きます。

```sh
cairn check cottage.crn --edition java --target 1.21.4
cairn lower cottage.crn
```

**Minecraft のバージョンはソースでは決めません。** バージョンは `--target` で指定し、`--edition` も必ず一緒に指定します。ソースに書けるのは、ターゲットが満たすべき下限を示す `@requires`、作者が想定しているバージョンをヒントとして示す `@intended_targets`、このファイルが対象とする言語バージョンを示す `@cairn` です。

**struct は「どこに」を、theme は「何で」を書きます。** `mat_slot=wall` はブロック名ではなく、素材を差し込む場所を表します。そこにブロックを割り当てるのが theme です。`theme medieval` を別のテーマに差し替えても、形は変わりません。CSS の考え方をブロックに当てはめたものです。

**位置は意味で指定します。** `side=front`、`offset=2`、`y=2`、`at=center` は、どれも壁を基準にした位置です。絶対座標を書く場面はどこにもありません。

**壁は屋根まで届きます。** `height=4` は、どの面の壁にも共通の段数です。切妻屋根はそこから上がっていくので、そのままでは 2 つの妻壁が斜面の下で開いたままになります。`to_roof=true` と書くと、壁はそれぞれ真上の屋根まで続きます。

**書く順番は問いません。** `window` の行を `walls` より前に移しても、壁の開口としてきちんと切り抜かれます。コンパイラは評価の前にコマンドを固定のフェーズに振り分けるので、読みやすい順に書いて構いません。

**ブロックステートは導出されます。** 屋根の階段の `facing`、`half`、`shape` は、どれも書いていません。コンパイラが、それぞれの階段が屋根のどこにあるかから求めます。ドアも同じように置かれます。小屋の内側を向き、蝶番の側は左右の壁から決まります。ガラス板のつながりも同じように導出します。どのガラス板も左右の壁につながります。

## 2. 抽象マテリアルと階

次の塔は、同じような形に 4 つの考え方を加えます。`keep.crn` という名前で保存します。

```
theme keep_dark:
  slot floor -> @floor.wood.broadleaf   # 抽象トークン
  slot wall  -> @wall.stone.cobble
  slot roof  -> @roof.dark_wood

struct keep size=11x9
  floor  mat_slot=floor
  walls  mat_slot=wall height=5
  roof   kind=gable mat_slot=roof overhang=1

  level id=floor1 y=0
    door   side=front at=center
    window side=front y=2 offset=2 size=2x2
    staircase id=flight at=inside.back offset=2

  level id=floor2 y=5
    floor  mat_slot=floor
    walls  mat_slot=wall height=4 to_roof=true
    window side=front offset=3 repeat=3 step=2 y=2 size=1x2
    stair  id=eave kind=stairs mat_slot=roof side=front half=top facing=out shape=outer_left
```

```sh
cairn compile keep.crn --edition java --target 1.21.4
```

**トークンには 2 種類あります。** `@oak_planks` は *正規ブロックトークン* です。特定のブロックを意味し、黙って別のブロックにダウングレードされることはありません。`@floor.wood.broadleaf` は *抽象マテリアルトークン* です。見た目の好みを表すもので、ターゲットに応じてテーマがオークにもシラカバにも解決できます。

**`level y=5` は、上の階に独自の `y=0` を与えます。** 2 階の窓の `y=2` は、地面からではなく、その階の床から測った高さになります。

**`staircase` は次の階まで登ります。** 最初の段は後ろの壁の内側の `offset=2` に立ち、残りの段は壁に沿って 1 列ずつ進みながら 1 段ずつ上がり、上の階の床と同じ高さで終わります。床の穴はコンパイラが切り抜きます。階段を置く場所がなければ、1 列で済む `ladder` を使います。例は [`watchtower.crn`](https://github.com/kage1020/Cairn/blob/main/examples/watchtower.crn) にあります。

**ブロックステートを書くと、意図 (intent) に昇格します。** `stair id=eave` の行は `half=top facing=out shape=outer_left` を明示しています。これらの値はコンパイラではなく、あなたが決めたものになります。ルールは「既定では導出し、意図になりうるブロックステートはすべて上書きできる」です。

続きは[マテリアルとテーマ](/ja/spec/materials-themes/)と[ブロックステート](/ja/spec/blockstate/)で。

## 3. 部屋に分ける

次の平屋は、1 つの階を広間、寝室、台所に分けます。`bungalow.crn` という名前で保存します。

```
theme bright:
  slot floor  -> @oak_planks
  slot wall   -> @white_terracotta
  slot inner  -> @birch_planks
  slot roof   -> @smooth_stone_slab
  slot glass  -> @glass_pane
  slot spring -> @birch_stairs

struct bungalow size=13x9
  floor  mat_slot=floor
  walls  mat_slot=wall height=4
  roof   kind=flat mat_slot=roof overhang=1
  door   id=entry side=front at=center

  fill id=across  from=1,1,4 to=11,4,4 mat_slot=inner
  fill id=between from=6,1,1 to=6,4,3  mat_slot=inner

  door   id=bedroom side=across offset=2 facing=south
  window side=between offset=1 y=3 size=1x1 mat_slot=glass
  arch   id=kitchen from=8,1,4 to=10,3,4 mat_slot=spring
```

```sh
cairn compile bungalow.crn --edition java --target 1.21.4
```

サンプルの [`bungalow.crn`](https://github.com/kage1020/Cairn/blob/main/examples/bungalow.crn) は、同じ家に家具を入れたものです。

**内壁は、厚みが 1 セルの `fill` です。** `from=` と `to=` は箱の両方の角で、後ろの壁と左の壁が出会う床の角から測った `x,y,z` です。`y=0` は床なので、壁は `y=1` から始めます。`size=13x9` の家の内側は、`x` が 1 から 11、`z` が 1 から 7 です。

**ドアと窓の `side=` には、その壁の `id=` を書きます。** `offset=` は壁の `x` か `z` の小さい側の端から数えます。開口を切り抜き、ドアの向きと蝶番を決めるのは、外側の壁と同じくコンパイラです。ドアを反対側へ開かせたいときは `facing=` で向きを変えます。

**`arch` は開けたままの通り道です。** 両方の角の間の箱を切り抜き、上端を階段ブロックで丸めます。だから台所にドアは要りません。

続きは[構文](/ja/spec/syntax/#54-セレクタ)で。

## 4. 箱 1 つに収まらない建物

`size=` は 1 つの長方形です。次の屋敷は角に塔のある L 字で、箱ごとに `level` を 1 つ使います。`manor.crn` という名前で保存します。

```
theme slate:
  slot floor -> @spruce_planks
  slot wall  -> @calcite
  slot keep  -> @stone_bricks
  slot roof  -> @deepslate_tile_stairs
  slot glass -> @glass_pane

struct manor size=19x14
  level id=hall at=4,0,0 size=15x8
    floor  mat_slot=floor
    walls  mat_slot=wall height=5 to_roof=true
    roof   kind=gable mat_slot=roof overhang=1
    door   side=front offset=5

  level id=wing at=12,0,6 size=7x8
    floor  mat_slot=floor
    walls  mat_slot=wall height=4 to_roof=true
    roof   kind=gable mat_slot=roof overhang=1
    window side=front offset=2 y=2 size=3x2 mat_slot=glass

  level id=tower at=0,0,1 size=6x6
    floor  mat_slot=floor
    walls  mat_slot=keep height=6
    ladder at=inside.left offset=1 to_level=lookout

  level id=lookout at=0,6,1 size=6x6
    floor  mat_slot=floor
    walls  mat_slot=keep height=4 to_roof=true
    roof   kind=hip mat_slot=roof overhang=1
    window side=left offset=2 y=2 size=2x2 mat_slot=glass
```

```sh
cairn compile manor.crn --edition java --target 1.21.4
```

**`level at=x,y,z size=WxH` は、それだけで 1 つの箱です。** `at=` は小さい側の角で、struct の左端から右へ何セル、何段上、後ろの端から手前へ何セルかを書きます。その下のメンバーは、struct の `size=` の代わりにこの箱を読みます。だから広間のドアは広間の前の壁の 5 列目に立ち、`roof` はそれぞれ自分の箱を覆って自分の壁に載ります。struct の `size=` は、全部を囲む長方形です。

**重なった箱は 1 つの部屋につながります。** 翼は広間の中へ 2 列入ったところから始まるので、どちらも間に壁を作らず、屋根は谷で出会います。1 列だけ重なる箱は、そこの壁を共有して部屋が分かれます。1 つの部屋にするには 2 列重ねてください。

**箱は別の箱の上にも立ちます。** `at=0,6,1` は見張り台を段 6、つまり塔の壁の上に置き、見張り台は自分の窓と屋根を持ちます。下の箱より小さければ引っ込んだ階に、大きければ張り出した階になります。

続きは[コンパイルモデル](/ja/spec/compilation/#自分の敷地を持つ-level)で。

## 5. レッドストーンを信号のグラフとして書く

ダストやリピーターを置く代わりに、何が何に依存するかを宣言します。`gatehouse.crn` という名前で保存します。

```
theme entry:
  slot wall -> @oak_planks

struct gatehouse size=7x5
  floor mat_slot=wall
  walls class=outer mat_slot=wall height=3
  roof  kind=flat mat_slot=wall overhang=1
  door  id=front side=front at=center

  pressure_plate id=plate at=front.outside offset=3 y=0 -> sig.step
  pressure_plate id=inner at=inside.front  offset=2 y=1 -> sig.exit

  logic sig.open = sig.step or sig.exit
  door[id=front] opened_by=sig.open

  circuit region=floor void=3

  assert truth(sig.step, sig.exit -> sig.open) { 00->0; 01->1; 10->1; 11->1 }
  assert latency(sig.step -> sig.open) <= 3
  assert always(sig.step -> eventually sig.open within 3)
```

```sh
cairn compile gatehouse.crn --edition java --target 1.21.4
```

**壁の外のプレートは、屋根の軒の出の下に置かれます。** `at=front.outside` は、`offset=3` で壁の前にあるセル、つまりドアのすぐ外側を取ります。このセルは、屋根の `overhang=1` の分だけ壁の周りに広がるリングの中にあります。軒の出がなければ struct は壁で終わるので、プレートの置き場がなく、`E_INVALID_MEMBER` で拒否されます。`at=inside.front` はすぐ内側の、床の上に載る `y=1` のセルを取ります。壁の内側では段 `y=0` が床そのもので、外側では地面だからです。内側のプレートをドアから 1 列ずらしているのは、ドアの正面に置いたプレートの下のダストが、ドアを開けるトーチの隣に来てしまうからです。

**センサーが信号を出し、アクチュエーターが受け取ります。** `-> sig.step` はセンサーの出力、`opened_by=sig.open` はアクチュエーターの入力です。その間の依存関係を書くのが `logic` です。

**tick の計算は書きません。** 論理式は時間をいっさい持ちません。数値が tick を表すのは、アサーションの `<= 3` と `within 3` だけです。遅延は、回路を配置して配線するまで分からないからです。tick はレッドストーン tick で、ゲーム tick 2 つ分、つまり 0.1 秒なので、`within 3` は 0.3 秒です。

**`circuit region=floor void=3` は床下に 3 層を確保します。** `cairn compile` はそこにダスト、トーチ、リピーターを実寸で組み上げ、門番小屋はその上へ 3 層持ち上がります。回路が収まらなければ、修正案付きの `E_ROUTE_CONGESTION` が出ます。黙って領域からはみ出すことはありません。壁の高い位置のレバーのように、床下の回路が届かないセンサーやアクチュエーターは `E_ROUTE_UNREACHABLE_COMPONENT` になります。

**アサーションは 3 種類です。** 組み合わせ論理を検証する `truth(…)`、遅延の上限を検証する `latency(in -> out) <= N`、時間の範囲を区切った時相論理を検証する `always(in -> eventually out within N)` です。完全な LTL は意図的に持たず、tick 単位のシミュレータで安く判定できるものだけに絞っています。回路を組み上げるどのコマンドも、ビルドするエディションについて敷いた回路で 3 つすべてを検査し、守れないものを `E_SIM_ASSERTION_FAILED` で拒否します。レイテンシの上限は回路の最も遅い経路に沿って数え、`truth` と `always` は、落ち着いた状態から感圧板の踏み方のすべての組み合わせで回路を動かして検査します。ここの OR はリピーター 2 つで 1 tick で、信号をドアまで持ち上げる 2 本のトーチがさらに 2 tick かかるので、踏んでから 3 tick でドアが開きます。

**エディションの違いは、言語ではなくセルライブラリが吸収します。** この OR はどちらのエディションでも `RepeaterOR` ですが、`and` は、[`crossbar.crn`](https://github.com/kage1020/Cairn/blob/main/examples/crossbar.crn) のように、Java では `ComparatorAND` セルに、Bedrock では `TorchAND` セルになります。疑似接続 (quasi-connectivity) やブロック更新の順序に依存する回路は、気付かないうちに壊れる仕掛けを残すのではなく、コンパイルエラー `E_NO_PORTABLE_IMPL` になります。たとえば、回路が開けるドアを見張るオブザーバーや、Java でレバーが真上のセルを通して動力を与える、回路が駆動するピストンです。

続きは[レッドストーン](/ja/spec/redstone/)で。

## 6. 複数の建物を並べる

コテージが 1 棟できたら、あとは使い回すだけです。`village.crn` という名前で保存します。

```
theme medieval:
  slot floor -> @oak_planks
  slot wall  -> @cobblestone
  slot roof  -> @spruce_stairs
  slot glass -> @glass_pane

def cottage size=9x7:
  floor  id=floor mat_slot=floor
  walls  id=walls class=outer mat_slot=wall height=4 to_roof=true
  door   id=entry class=entry side=front at=center
  window id=front side=front y=2 offset=2 size=1x2 sym=true mat_slot=glass
  roof   id=roof  kind=gable mat_slot=roof overhang=1

site hamlet:
  place id=home1 use=cottage theme=medieval at=origin
  place id=home2 use=cottage theme=medieval east_of=home1 gap=4
  place id=home3 use=cottage theme=medieval north_of=home1 gap=5

  connect home1.entry to home2.entry path=@gravel
  connect home1.entry to home3.entry path=@gravel
```

**`def` は再利用できるコンポーネントです。** `theme` や `site` と同じスロットの仕組みの上に作られているので、編集、テーマの適用、複数の建物の配置のどこでも、同じ方法で参照できます。

**配置は位置関係で書きます。** `east_of=home1 gap=4` は制約で、それを座標に変換するのはコンパイラの仕事です。これで、LLM がもっとも間違えやすい座標計算のミスがまるごとなくなります。

**struct はポートを公開します。** `home1.entry` は `def` で宣言したドアのメンバーで、`connect` は 2 つのポートを通路で結びます。

**48³ というストラクチャーブロックの制限はなくなります。** 1 つのストラクチャーブロックに収まらない村も、`site` の上で複数の `def` を組み合わせれば作れます。

コンパイルすると、建物と通路ごとに構造ファイルが書き出され、最後に、それらを同じ位置から置くコマンドが表示されます。Java では、`cairn install` がそのコマンドを 1 つの関数にまとめるので、村を一度に建てられます。ワールドを保存したリリースに合わせて村をコンパイルし、ソースの隣のロックファイルと一緒にインストールします。

```sh
cairn compile village.crn --edition java --target 1.21.4 --out village
cairn install village/*.nbt --lock village.crn.lock --world ~/.minecraft/saves/MyWorld
```

ゲームの中で、村を建て始めたい位置に立ち、`/reload`、`/function minecraft:hamlet` の順に実行してください。Bedrock では、ファイルを[ビヘイビアーパック](/ja/worlds/#bedrock-版)に入れ、コンパイルの最後に表示される `/structure load` のコマンドを実行します。

続きは[コンポーネント・編集・複数建築](/ja/spec/components-editing-sites/)で。

## 次に読むもの

| したいこと | 読む場所 |
|---|---|
| このチュートリアルにない家を書く | [自分の家を書く](/ja/authoring/)。すべてのメンバーとそのキー、階、部屋、家具、明かりのレシピがあります |
| 全体を書き直さずに一部だけ変える | [編集モデル §9.2](/ja/spec/components-editing-sites#92-編集モデル)。例: `edit window[class=vent] set y=2` |
| ファイルがどの Minecraft バージョンで動くかを知る | [バージョンとエディション §10.5](/ja/spec/versioning-editions#105-どのバージョン向けかの答えは-3-つある)。`cairn info` が報告する内容 |
| 既存の schematic を Cairn に取り込む | [エコシステム連携 §12.2](/ja/spec/ecosystem-interop/#122-逆方向の変換-コンパイラは写し取りllm-がリフトする)。`cairn import` が生のメンバーとして書き出し、LLM がそれを壁や窓やテーマへリフトしたものを `cairn diff-blocks` が確かめる |
| 他の種類の屋根を試す | [サンプル](/ja/examples/)の `roof-shed` / `roof-hip` / `roof-flat` |
| 用語を調べる | [用語集](/ja/spec/glossary/) |
