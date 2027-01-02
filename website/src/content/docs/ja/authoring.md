---
title: 自分の家を書く
description: 家を 1 軒書くのに必要なことを 1 ページにまとめました。セルの位置、すべてのメンバーとそのキー、そして上の階、部屋、家具、明かり、家並みのレシピです。
---

家を書き、家具を入れ、通りに何軒も並べるのに必要なことを、このページにまとめました。できあがった家が 1 軒、家を作るメンバーをすべて載せた表、その家を変えるレシピがあります。同じ考え方を 1 つずつ説明するのは[チュートリアル](/ja/tutorial/)です。

## 1 軒の家

`house.crn` という名前で保存します。

```
theme warm:
  slot floor -> @spruce_planks
  slot wall  -> @white_terracotta
  slot roof  -> @dark_oak_stairs
  slot glass -> @glass_pane

struct house size=11x9
  floor  mat_slot=floor
  walls  id=shell mat_slot=wall height=4 to_roof=true
  door   id=entry side=front at=center
  window id=front side=front offset=2 y=2 size=2x2 sym=true mat_slot=glass
  window id=back side=back offset=3 y=2 size=5x2 mat_slot=glass
  roof   id=top kind=gable mat_slot=roof overhang=1
```

```sh
cairn check house.crn --edition java --target 1.21.4
cairn lower house.crn --edition java --target 1.21.4
cairn compile house.crn --edition java --target 1.21.4
```

`check` は、どこが間違いで、何なら正しく、どう直せばよいかを知らせます。`lower` は各層を描きます。`compile` は `house.nbt` を書き出すので、それを[ワールドに置きます](/ja/worlds/)。

- `theme` は各スロットにブロックを割り当てます。メンバーは、`mat_slot=` で名指ししたスロットのブロックで作られます。struct は、ファイルにただ 1 つあるテーマで作られます。
- 1 行は、キーワードと `key=value` の組です。組も行も、どの順に書いても構いません。字下げを空白 2 つ増やすと、上の行の下に入ります。`#` からはコメントです。
- 階段やガラス板やドアの向きは、コンパイラが求めます。

## どこに何があるか

`size=11x9` は、`x` に 11 セル、`z` に 9 セルです。次の図は、この家の `y=2` の段を上から見たもので、`x` は 0 から 10 までです。`#` は壁、`=` はガラス、`D` はドアです。

```text
y=2        back
  z=0   ###=====###
  z=1   #.........#
  z=2   #.........#
  z=3   #.........#
  z=4   #.........#  right
  z=5   #.........#
  z=6   #.........#
  z=7   #.........#
  z=8   ##==#D#==##
           front
```

- **段。** `y=0` は床そのもので、`y=1` はその上です。`height=4` の壁は 1 段目から 4 段目までを占めるので、次の階の床は 5 段目に置きます。
- **内側。** いちばん外側のセルは壁です。部屋は `x` が 1 から 9、`z` が 1 から 7 です。
- **面。** `front` は `z` の大きい側で南、`right` は `x` の大きい側で東です。
- **壁に沿った位置。** `offset=` は、外から見た壁の左端の角を 0 として数えます。`front` では `x`、`left` では `z` と同じです。`back` と `right` では逆向きになり、この後ろの壁の `offset=3` は `x=7` です。

## すべてのメンバーとそのキー

`key!` は必ず書きます。ほかのキーは省けます。省いたときの結果は `=` のすぐ後ろのもので、値として書くものでなければ `(…)` で示します。`or` は、どちらか一方を書く 2 つのキーをつなぎます。行が 2 つあるキーワードは、そのどちらかの書き方をします。`id=` と `class=` はどの行にも書けます。

`N` は整数、`X,Y,Z` はセル、`SIDE` は `front`、`back`、`left`、`right` のどれかです。`WALL` は `SIDE` か内壁の `id=`、`FACE` は壁に接するセルで `inside.SIDE` か `SIDE.outside`、`COMPASS` は `north`、`south`、`east`、`west` のどれか、`SLOT` はテーマのスロットです。

```text
floor       mat_slot!=SLOT
walls       height!=N mat_slot!=SLOT to_roof=false|true
roof        kind!=gable|hip|flat overhang=0 mat_slot=@spruce_stairs footprint=struct bounds=expand
roof        kind!=shed slope_to!=SIDE overhang=0 mat_slot=@spruce_stairs
door        side!=WALL at!=center|left|right or offset!=N mat_slot=@door.default open=false|true
            hinge=(導出)|left|right facing=(内向き)|COMPASS opened_by=(信号なし)|sig.NAME
window      side!=WALL y!=N size!=WxH offset=0 mat_slot=(開いた穴)|SLOT shape=rect|arch
            sym=false|true repeat=1 step=(窓は1つ)|N anchor=bottom_left|bottom_center|center|(ほか6つ)
level       y!=N
level       at!=X,Y,Z size!=WxH
fill        from!=X,Y,Z to!=X,Y,Z mat_slot!=SLOT
fill        from!=X,Y,Z to!=X,Y,Z fluid!=water kind=source
column      at!=X,Y,Z height!=N mat_slot=@column.default repeat=1 step=(柱は1本)|X,Y,Z
arch        from!=X,Y,Z to!=X,Y,Z mat_slot=@arch.default axis=(長い辺)|x|z repeat=1
            step=(アーチは1つ)|X,Y,Z
beam        kind!=pillar at!=SIDE.top|ID.top mat_slot=@beam.default axis=(壁に沿う)|x|y|z
stair       kind!=stairs side!=SIDE y=0 half=top|bottom facing=out|in mat_slot=@spruce_stairs
            shape=(導出)|straight|inner_left|inner_right|outer_left|outer_right
            waterlogged=(水なし)|true|false|auto
staircase   at!=inside.SIDE offset!=N facing=right|left to_level=(1つ上の階)|ID
            mat_slot=@staircase.default
ladder      at!=inside.SIDE offset!=N to_level=(1つ上の階)|ID
place       use!=DEF at!=inside.SIDE offset!=N y=0
place       use!=DEF at!=X,Y,Z facing=south|north|east|west
place       id!=NAME use!=DEF theme!=THEME at!=origin
place       id!=NAME use!=DEF theme!=THEME east_of!=ID or north_of!=ID gap=0
chest       at!=FACE offset=0 y=0 mat_slot=@chest.default
            facing=(壁の反対)|in|out|left|right size=(隣のチェストと対)|single
            waterlogged=(水なし)|true|false|auto
bed         at!=FACE offset=0 y=0 mat_slot=@bed.default facing=(枕が壁側)|left|right
bed         at!=X,Y,Z facing!=COMPASS mat_slot=@bed.default
trapdoor    at!=FACE offset=0 y=0 mat_slot=@trapdoor.default half=bottom|top open=false|true
            facing=(壁の反対)|in|out|left|right waterlogged=(水なし)|true|false|auto
trapdoor    at!=X,Y,Z facing=(ブロックのまま)|COMPASS mat_slot=@trapdoor.default half=bottom|top
            open=false|true
sign        at!=FACE offset=0 y=0 mat_slot=@sign.oak text=(空白)|"TEXT"|["LINE","LINE"]
            back=(空白)|"TEXT" glowing=false|true
sign        at!=X,Y,Z facing=(床に立つ)|COMPASS mat_slot=@sign.oak text=(空白)|"TEXT"
painting    at!=FACE offset=0 y=0 variant!=NAME nbt=(作られるまま)
painting    at!=X,Y,Z facing!=COMPASS variant!=NAME
item_frame  at!=FACE offset=0 y=0 item=(空)|ITEM glowing=false|true nbt=(作られるまま)
item_frame  at!=X,Y,Z facing!=COMPASS|up|down item=(空)|ITEM glowing=false|true
lamp        at!=FACE offset=0 y=0 lit_by=(信号なし)|sig.NAME
lever       at!=FACE offset=0 y=0 facing=(壁の反対)|in|out|left|right|up|down
button      at!=FACE offset=0 y=0 facing=(壁の反対)|in|out|left|right|up|down
            mat_slot=@button.default
pressure_plate at!=FACE offset=0 y=0 mat_slot=@pressure_plate.default
daylight    at!=FACE offset=0 y=0
circuit     region!=NAME void!=N
```

`lever`、`button`、`pressure_plate`、`daylight` の行は、送る信号 `-> sig.NAME` で終わります。`circuit` の行は、配線の場所を床下に空けます。`theme=` のある `place` は `site` の行です。

## レシピ

どのレシピも `house.crn` に加える行です。空行があれば、その上の行は `theme` に入れます。残りは `struct` に入れます。同じ名前のスロットや同じ `id=` の行がすでにあれば、置き換えます。

### 大きさ、ドア、窓

```
struct house size=15x9
  door   id=entry side=front offset=3
  window id=front side=front offset=6 y=2 size=1x2 repeat=4 step=2 mat_slot=glass
  window id=back side=back offset=5 y=2 size=5x2 mat_slot=glass
```

```text
y=2
  z=0   #####=====#####
  z=1   #.............#
  z=8   ###D##=#=#=#=##
```

`repeat=4 step=2` は、2 セルずつ離して窓を 4 つ切ります。`sym=true` は、壁の中央で折り返した位置にもう 1 つ切ります。

### ほかのブロック、角の柱、枠

```
  slot wall -> @bricks
  slot roof -> @blackstone_stairs
  slot oak  -> @dark_oak_door
  walls[id=shell] -> trim=@stripped_oak_log
  door[id=entry]  -> frame=@stripped_oak_log

  door id=entry side=front at=center mat_slot=oak
```

```text
y=2
  z=0   P##=====##P
  z=8   P#==PDP==#P
```

`@` の後ろには、Minecraft のどのブロック名も書けます。`minecraft:` は付けません。状態を決めたいときは `@spruce_log[axis=x]` のように角括弧で書きます。そのバージョンにないブロックは `check` が知らせます。傾斜のある `roof` には `…_stairs` のブロックが要ります。`flat` にはハーフブロックもフルブロックも使えます。

### 土台、別のブロックの帯

```
  slot footing -> @cobblestone

  walls id=footing mat_slot=footing height=1
  level id=ground y=1
    walls id=shell mat_slot=wall height=3 to_roof=true
```

```text
z=8
  y=4   ###########
  y=3   ##==###==##
  y=2   ##==#D#==##
  y=1   oooooDooooo
  y=0   fffffffffff
```

`level y=1` は、その下の行を 1 段持ち上げるので、そこの壁は土台の壁の上に立ちます。

### 階段、はしご、2 階

```
  walls id=shell mat_slot=wall height=4
  staircase at=inside.right offset=2
  level id=upper y=5
    floor  mat_slot=floor
    walls  mat_slot=wall height=3 to_roof=true
    window side=front offset=2 y=2 size=2x2 sym=true mat_slot=glass
```

```text
y=5
  z=0   fffffffffff
  z=1   fffffffffff
  z=2   fffffffffSf
  z=3   fffffffff.f
  z=4   fffffffff.f
  z=5   fffffffff.f
  z=6   fffffffffff
```

下の壁は 4 段なので、level は 5 段目から始まります。その中の `y=` は、その階の床から数えます。階段は 1 セル進むごとに 1 段上がり、床の穴も自分で切り抜きます。入りきらないところでは、`ladder at=inside.right offset=2` が 1 列で済みます。屋根に届くのは最上階の壁だけなので、`to_roof=true` もそこにだけ書きます。

### 部屋を分ける壁

```
  slot inner -> @birch_planks

  fill id=partition mat_slot=inner from=1,1,4 to=9,4,4
  door side=partition offset=2
```

```text
y=2
  z=3   #.........#
  z=4   #iiDiiiiii#
  z=5   #.........#
```

内壁は、`id=` を付けた、厚みが 1 セルの `fill` です。それに沿った `offset=` は、`x` か `z` の小さい端から数えます。ドアのない通り道は `arch` で切り抜きます。

### ベッド、チェスト、テーブル、椅子

```
  slot blanket -> @bed.blue

  bed   at=inside.left offset=1 y=1 mat_slot=blanket
  chest at=inside.right offset=7 y=1
  place use=furnace at=inside.right offset=1 y=1
  place use=table at=4,1,4
  place use=chair at=3,1,4 facing=east
  place use=chair at=5,1,4 facing=west
```

```text
y=1
  z=1   #BB......C#
  z=4   #..hTh....#
  z=7   #........F#
```

家具は `y=1` に置きます。`y=` を省くと `y=0` になり、床に埋まります。`bed` は 2 セルを使います。2 つのメンバーが同じセルを使うと警告になります。

### 松明、ランタン、ランプ

```
  slot joist -> @spruce_log[axis=z]

  place use=wall_torch at=inside.left offset=4 y=3
  fill  mat_slot=joist from=5,4,1 to=5,4,7
  place use=lantern at=5,3,4
  lamp  at=inside.right offset=4 y=1 lit_by=sig.on
  lever at=inside.front offset=6 y=1 facing=up -> sig.on
  circuit region=floor void=3
```

```text
y=3
  z=4   #t...L....#
```

ランタンは真上のブロックから下がります。ここでは梁です。レバーは、家の下の 3 段に置かれる配線を通してランプをつけます。松明で足りるなら、最後の 3 行は要りません。

### 玄関ポーチ、柱、柵、門: 壁の外側

壁は `size=` の端に立つので、その外には何も置けません。大きい struct の中に、家を自分の敷地を持つ `level` として置きます。`yard.crn` という名前で保存します。

```
theme oak:
  slot floor -> @oak_planks
  slot wall  -> @white_terracotta
  slot roof  -> @spruce_stairs
  slot grass -> @grass_block
  slot post  -> @oak_log
  slot fence -> @oak_fence
  slot gate  -> @oak_fence_gate[facing=south]

struct cabin size=9x11
  level id=hut at=1,0,0 size=7x5
    floor mat_slot=floor
    walls mat_slot=wall height=3 to_roof=true
    door  side=front at=center
    roof  kind=gable mat_slot=roof overhang=1

  level id=porch at=1,0,5 size=7x2
    floor  mat_slot=floor
    column at=0,1,1 height=2 repeat=2 step=6,0,0 mat_slot=post
    roof   kind=flat mat_slot=floor

  fill mat_slot=grass from=0,0,7 to=8,0,10
  fill mat_slot=fence from=0,1,7 to=0,1,10
  fill mat_slot=fence from=8,1,7 to=8,1,10
  fill mat_slot=fence from=1,1,10 to=3,1,10
  fill mat_slot=gate  from=4,1,10 to=4,1,10
  fill mat_slot=fence from=5,1,10 to=7,1,10
```

```sh
cairn compile yard.crn --edition java --target 1.21.4
```

```text
y=1
  z=4   .###D###.
  z=5   .........
  z=6   .P.....P.
  z=7   x.......x
  z=8   x.......x
  z=9   x.......x
  z=10  xxxxGxxxx
```

このような level の中のセルは、その `at=` から数えます。2 段ぶん重なる 2 つの level は、1 つの部屋につながります。L 字の家や塔はこうして作ります。例はチュートリアルの[屋敷](/ja/tutorial/#4-箱-1-つに収まらない建物)です。

## 家具ライブラリ

struct の中の `place use=NAME` は、次のどれかを作ります。壁ぎわでは、壁に背を向けて置きます。

| 名前 | `size=` | 何か |
|---|---|---|
| `table` | `1x1` | 柵の上に感圧板を載せたもの。 |
| `chair` | `1x1` | 座れる向きの階段ブロック。 |
| `fireplace` | `3x1` | 焚き火を囲む、高さ 3 段のレンガの暖炉。 |
| `bookcase` | `1x1` | 高さ 3 段の本棚。 |
| `crafting_table`、`furnace`、`barrel`、`lectern` | `1x1` | そのブロック。 |
| `wall_torch` | `1x1` | 後ろの壁に掛けた松明。 |
| `lantern` | `1x1` | 真上のブロックから下がるランタン。 |

ほかのものは、`@white_carpet` や `@cauldron` のように、そのブロックの `fill` で置きます。`fill` の行だけでできた自分の `def` も、同じように置けます。

## 用途で選ぶマテリアル

スロットには、ブロックの代わりに用途も書けます。どちらのエディションでも、どのバージョンでも作れます。

| トークン | 作られるブロック |
|---|---|
| `@floor.wood.broadleaf`、`@wall.wood.broadleaf`、`@wood.warm` | `oak_planks` |
| `@floor.wood.conifer`、`@wall.wood.conifer`、`@wood.cool` | `spruce_planks` |
| `@wood.dark` | `dark_oak_planks` |
| `@wood.light` | `birch_planks` |
| `@floor.stone.cobble`、`@wall.stone.cobble` | `cobblestone` |
| `@floor.stone.smooth`、`@wall.stone.smooth` | `stone_bricks` |
| `@roof.warm_wood` | `oak_stairs` |
| `@roof.cool_wood` | `spruce_stairs` |
| `@roof.dark_wood` | `dark_oak_stairs` |
| `@roof.light_wood` | `birch_stairs` |

`@bed.white`、`@bed.light_blue` など、染料の色ごとにベッドのトークンがあります。

## 何軒かの家と道

`struct` は建物 1 つです。`def` は、`site` が何度でも置ける建物です。`street.crn` という名前で保存します。

```
theme white:
  slot floor -> @oak_planks
  slot wall  -> @calcite
  slot roof  -> @dark_oak_stairs

theme red:
  slot floor -> @oak_planks
  slot wall  -> @bricks
  slot roof  -> @spruce_stairs

def hut size=7x7:
  floor mat_slot=floor
  walls mat_slot=wall height=3 to_roof=true
  door  id=entry side=front at=center
  roof  kind=gable mat_slot=roof overhang=1

site street:
  place id=one   use=hut theme=white at=origin
  place id=two   use=hut theme=red   east_of=one gap=4
  place id=three use=hut theme=white north_of=one gap=6
  connect one.entry to two.entry path=@gravel
```

```sh
cairn compile street.crn --edition java --target 1.21.4 --out street
```

`house.crn` を通りに並べるなら、`struct house size=11x9` の代わりに `def house size=11x9:` と書きます。`place` は、前に置いたものの `east_of=` か `north_of=` に、`gap=` セル離して建ちます。`connect` は、2 つのドアの間に道を敷きます。ドアは `id=` で指します。compile は家と道をそれぞれ 1 つのファイルに書き出します。全部を一度に置く方法は[ワールドに置く](/ja/worlds/)にあります。

## 次に読むもの

| したいこと | 読むところ |
|---|---|
| 村人、アーマースタンド、浮かぶ文字、手で置くレッドストーン | [キーワード一覧](/ja/spec/syntax/#56-キーワード一覧)。すべてのキーワードがあります |
| ドア、窓、内壁をくわしく | [セレクタ](/ja/spec/syntax/#54-セレクタ) |
| ほかの屋根、屋根と壁の出会い方 | [切妻屋根のボクセル規則](/ja/spec/compilation/#43-切妻屋根のボクセル規則) |
| 階、重なる箱 | [level によるまとまりと体積の導出](/ja/spec/compilation/#47-level-によるまとまりと体積の導出) |
| 状態を自分で決める | [既定では導出し、上書きで昇格する](/ja/spec/blockstate/#61-既定では導出し上書きで昇格する) |
| 自分の家具 | [本体に置く `def`](/ja/spec/components-editing-sites/#911-本体に置く-def) |
| 1 つの家を 2 つのスタイルで、または両方のエディションで | [依存性注入としてのスロット](/ja/spec/materials-themes/#71-依存性注入としてのスロット) |
| スイッチで動くドア、ランプ、ピストン | [門番小屋](/ja/tutorial/#5-レッドストーンを信号のグラフとして書く)、続いて[レッドストーン](/ja/spec/redstone/) |
| エラーの意味、お手本になる建物 | [Lint](/ja/spec/lint/)と[サンプル](/ja/examples/) |
