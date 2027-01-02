---
title: "サンプル"
description: 実際の .crn ファイル集。家具まで置いた建築から、言語の一部分だけを見せる小さなファイルまで。
---

どのファイルも [`examples/`](https://github.com/kage1020/Cairn/tree/main/examples) にあります。最初のグループは、家具まで置いた、中を歩ける建築です。残りは言語の一部分だけを見せるよう、あえて最小限の内容にしています。[まずはここから](#まずはここから)の 5 つと `manor.crn` は、[チュートリアル](/ja/tutorial/)で順番に解説しています。

> どのファイルも、現在のコンパイラでコンパイルできます。`logic` を持つファイルは、床下に回路が組み上がります。

## 建築

| ファイル | 内容 |
|---|---|
| [`farmhouse.crn`](https://github.com/kage1020/Cairn/blob/main/examples/farmhouse.crn) | 石の土台に載った木組みの家と寄棟屋根。テーマのセレクタ行で角の柱と開口の枠を作り、`stair` の帯で土台の周りに段を巡らせ、家具ライブラリの暖炉を置く。煙突は本体に置いた `def` なので屋根のあとに積まれ、屋根を貫く。 |
| [`manor.crn`](https://github.com/kage1020/Cairn/blob/main/examples/manor.crn) | 箱 1 つに収まらない屋敷。広間、翼、角の塔を、それぞれ `at=` と `size=` で敷地と壁と屋根を持つ `level` として書く。重なるところは 1 つの部屋につながり、屋根は谷で出会う。塔の上の階は広間の屋根より上に立ち、玄関ポーチの屋根は 2 本の柱に載る。 |
| [`watchtower.crn`](https://github.com/kage1020/Cairn/blob/main/examples/watchtower.crn) | `level` で重ねた 3 層。石の 2 層と木の見張り台のそれぞれに `floor` で床を張り、ガラスを入れない細い窓と開口を開け、`to_level=` で見張り台を指した `ladder` が途中の床を抜けて登る。 |
| [`longhouse.crn`](https://github.com/kage1020/Cairn/blob/main/examples/longhouse.crn) | 両端にドアがあり、それぞれの内側の小卓の下にレバーのある広間。`xor` で 2 つのレバーを切り替えスイッチにするので、どちらを倒しても床のランプが切り替わる。`column` の柱と、ファイル内の `def` を長椅子と卓として置く `place`。 |
| [`garden.crn`](https://github.com/kage1020/Cairn/blob/main/examples/garden.crn) | 屋根のない、壁で囲んだ庭。`arch` の門、`def` の水盤、`fill` の木と生け垣。ランプは空の明るさで点く。`not` で日照センサーの信号を夜の信号に変え、`or` で門の脇の腰掛けの下のレバーから昼間も点けられるようにする。 |
| [`vault.crn`](https://github.com/kage1020/Cairn/blob/main/examples/vault.crn) | 3 つのレバーが決まった 1 通りの並びになったときだけ鉄のドアが開く金庫室。並びは `and` と `not` で書く。宝石の前の感圧板を踏むと警報のランプが点き、`latch` で保持されるので、正しい並びにするまで消えない。 |
| [`farmstead.crn`](https://github.com/kage1020/Cairn/blob/main/examples/farmstead.crn) | `site`。1 つの `def` を 2 つのテーマで建てた家、納屋、井戸を位置関係で並べ、`connect` の通路で結ぶ。 |

回路のある建築は床下の層に回路を持つので、構造ファイルは床よりその層の数だけ下から始まります。何ブロック下に置けばよいかは、各ファイルの冒頭のコメントに書いてあります。`farmstead.crn` は `site` なので、建物と通路ごとに構造ファイルが書き出され、それぞれの原点はロックファイルに並びます。`cairn compile` は最後に、それらを置くコマンドを表示し、`cairn install --lock` はそのコマンドを 1 つの関数にまとめます ([チュートリアル](/ja/tutorial/#6-複数の建物を並べる))。

## まずはここから

| ファイル | 内容 |
|---|---|
| [`cottage.crn`](https://github.com/kage1020/Cairn/blob/main/examples/cottage.crn) | 実用的な最小のビルド。`struct`、`theme`、スロット。 |
| [`themed-tower.crn`](https://github.com/kage1020/Cairn/blob/main/examples/themed-tower.crn) | 抽象マテリアルトークン、階ごとの `level`、階をつなぐ `staircase`、上書きによる意図への昇格。 |
| [`bungalow.crn`](https://github.com/kage1020/Cairn/blob/main/examples/bungalow.crn) | 1 つの階に 3 部屋。`fill` の内壁、壁の `id=` を指して切り込むドアと窓、台所へ広く抜ける `arch`。 |
| [`redstone-door.crn`](https://github.com/kage1020/Cairn/blob/main/examples/redstone-door.crn) | 論理で書くレッドストーン。信号の割り当て、`circuit` 領域、アサーション。 |
| [`village.crn`](https://github.com/kage1020/Cairn/blob/main/examples/village.crn) | `site` と位置関係で結ぶ `connect` による、複数の建物の配置。 |

## 屋根の種類

| ファイル | 内容 |
|---|---|
| [`roof-shed.crn`](https://github.com/kage1020/Cairn/blob/main/examples/roof-shed.crn) | `kind=shed slope_to=front`。正面の壁に向かって高くなる片流れの屋根と、その下まで立ち上がる壁。 |
| [`roof-hip.crn`](https://github.com/kage1020/Cairn/blob/main/examples/roof-hip.crn) | 正方形の敷地に `kind=hip`。4 つの斜面が 1 つの頂部に集まる寄棟屋根。 |
| [`roof-flat.crn`](https://github.com/kage1020/Cairn/blob/main/examples/roof-flat.crn) | `kind=flat`。1 層の平らな屋根と、それを壁の外まで広げる軒の出 (overhang)。 |
| [`pavilion.crn`](https://github.com/kage1020/Cairn/blob/main/examples/pavilion.crn) | 壁のない屋根。`column` を並べた柱に載り、頂部の上には `fill` の飾りが立つ。 |

## 通路とポート

| ファイル | 内容 |
|---|---|
| [`l-walkway.crn`](https://github.com/kage1020/Cairn/blob/main/examples/l-walkway.crn) | 縦横どちらの位置も異なる 2 つのポートを、まっすぐな 2 本をつないだ L 字の道で結ぶ。 |
| [`at-side-walkway.crn`](https://github.com/kage1020/Cairn/blob/main/examples/at-side-walkway.crn) | `at=left` / `at=right`。2 つの塀それぞれの、向かい合う側の端に置いたドアと、その 2 つのポートを結ぶ道。 |
| [`window-walkway.crn`](https://github.com/kage1020/Cairn/blob/main/examples/window-walkway.crn) | 窓のポートへの道。ポートは窓の幅の中央、地面の高さに立つ。 |

## ブロックステート

| ファイル | 内容 |
|---|---|
| [`storeroom.crn`](https://github.com/kage1020/Cairn/blob/main/examples/storeroom.crn) | 壁を背にした `chest`。どのチェストも背にした壁から離れる向きを向き、並んだ 2 つは連結し、`size=single` で 2 つを別々に保つ。 |
| [`workshop.crn`](https://github.com/kage1020/Cairn/blob/main/examples/workshop.crn) | `beam`、`trapdoor`、`note_block`、`bed`、`sign`。ドアと窓の上と左右の壁の上端に渡した原木、壁に沿って開いたトラップドアと座標の 3 つ組の位置で上半分に置いたトラップドア、行に書いた音と楽器を持ち、ゲームがその楽器を与えるブロックの上に置いた音符ブロック、頭を奥の壁に付けた茶色のベッド、ドアの横に掛けた、行に書いた文字を持つ看板。 |
| [`control-room.crn`](https://github.com/kage1020/Cairn/blob/main/examples/control-room.crn) | 壁のそばに置いたすべてのセンサーとアクチュエーター。壁から離れる向きに掛けたレバーとボタン、日照センサー、上を向けたオブザーバーと粘着ピストン、ランプ、外を向いたディスペンサー、パッチで結び付けたピストン。回路が開けたままにする場所は、壁の周りの石の段と床のスイッチの上の棚で覆う。 |
| [`mailroom.crn`](https://github.com/kage1020/Cairn/blob/main/examples/mailroom.crn) | 手で置く Tier 0 の部品。背後の手紙のチェストを読む `comparator`、その信号を強める `repeater`、それをランプまで運ぶ `redstone_dust`、ブロックに掛けて信号を反転し、もう 1 つのランプを点ける `redstone_torch`。 |
| [`aquarium.crn`](https://github.com/kage1020/Cairn/blob/main/examples/aquarium.crn) | `fill`。マテリアルで水槽の正面のガラスと砂の床を塗り、水槽に置いたものの周りに水を注ぐ。仕切りの板ガラスと 1 つのチェストは水を含み、`waterlogged=false` のもう 1 つは乾いたまま残る。 |
| [`cloister.crn`](https://github.com/kage1020/Cairn/blob/main/examples/cloister.crn) | `column`、`arch`、アーチ形の `window`。正面の壁を貫き、逆さの階段から立ち上がる 3 つのアーチ、広間に並ぶシラカバの柱、各アーチの向かいに開けたアーチ形の窓、そして各アーチにランタンを吊るす `raw_repeat`。 |

## エンティティ

| ファイル | 内容 |
|---|---|
| [`trading-post.crn`](https://github.com/kage1020/Cairn/blob/main/examples/trading-post.crn) | 奥の壁のそばに立ち、2 つの取引を持つ司書の村人、左右の壁に掛けた絵画と額縁、座標の 3 つ組の位置に立てた防具立て、ドアの上の `hologram`。hologram は、エディションごとのテーマがそれぞれのやり方で組み上げ、Java ではテキストの display、Bedrock では光る看板になる。 |
| [`gallery.crn`](https://github.com/kage1020/Cairn/blob/main/examples/gallery.crn) | 台座に載せた `block_display` と 2 つの `item_display`、`spawn` で置く猫。display と Java の猫は `nbt=` に合わせて Java の `@edition` ガードの下に、Bedrock の猫は Bedrock のガードの下に置く。Bedrock には display エンティティがないので、Bedrock のビルドには部屋と台座と、Bedrock の猫が残る。 |

## コンポーネントと編集

| ファイル | 内容 |
|---|---|
| [`tavern.crn`](https://github.com/kage1020/Cairn/blob/main/examples/tavern.crn) | 家具ライブラリの `def` をすべて struct の中に組み立てる `place`。2 つの本棚に挟まれ、脇に松明を掛けた暖炉、ランタンの下のテーブルと 2 脚の椅子、片側の壁沿いの台所と、反対側の壁のそばの書見台。ファイルのテーマで、テーブルにクロスを掛ける。 |
| [`townhouse.crn`](https://github.com/kage1020/Cairn/blob/main/examples/townhouse.crn) | `staircase` でつないだ 2 階建てと、ビルドの後に書く `edit` の行。`level=` を含むセレクタで上の階の窓をアーチにし、アドレスで下の階の窓を緑のガラスにし、`id=` のセレクタでドアの蝶番を反対側に付け替える。 |

## 境界のケース

| ファイル | 内容 |
|---|---|
| [`edition-fallback.crn`](https://github.com/kage1020/Cairn/blob/main/examples/edition-fallback.crn) | 1 つのスロットを、Java では立てた看板に、Bedrock では壁掛けの看板に束縛するエディション別のテーマバリアント。エディションごとに綴りの違うブロックは `@edition` ガードで分ける。宙に浮かぶ文字は、`trading-post.crn` のように `hologram` で組み上げる。 |
| [`crossbar.crn`](https://github.com/kage1020/Cairn/blob/main/examples/crossbar.crn) | 2 枚の感圧板が両方のゲートに入り、ゲートの出力が両端のドアを動かすので、2 本の配線が交差する例。`void=4` では一方が 1 層上でもう一方を越え、`void=3` ではルーターが `E_ROUTE_CONGESTION` で拒否します。 |
