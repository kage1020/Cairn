---
title: "インストール"
description: Windows、macOS、Linux のビルド済みアーカイブから cairn コンパイラを入れ、動くことを確かめます。
---

`cairn` はターミナルで動かす 1 つのプログラムです。下の手順で入れるか、先に[プレイグラウンド](/ja/playground/)で試してください。プレイグラウンドはブラウザで動き、何もインストールしません。

## リリースをダウンロードする

[リリース](https://github.com/kage1020/Cairn/releases/latest)には、システムごとのアーカイブが 1 つずつ付いています。自分のシステムの名前が入ったものを選んでください。

| システム | アーカイブ |
|---|---|
| Windows | `cairn-<バージョン>-x86_64-pc-windows-msvc.zip` |
| Windows (Arm) | `cairn-<バージョン>-aarch64-pc-windows-msvc.zip` |
| macOS (Apple シリコン) | `cairn-<バージョン>-aarch64-apple-darwin.tar.gz` |
| macOS (Intel) | `cairn-<バージョン>-x86_64-apple-darwin.tar.gz` |
| Linux (x86-64) | `cairn-<バージョン>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux (64 ビット Arm) | `cairn-<バージョン>-aarch64-unknown-linux-gnu.tar.gz` |

中には同じ名前のフォルダがあり、`cairn` と、エディタが使う言語サーバーの `cairn-lsp` が入っています。次のコマンドは、アーカイブを取ってきて展開し、どのフォルダからでも 2 つを実行できるようにします。

### Windows

PowerShell で実行します。スタートメニューで「PowerShell」と検索すると見つかります。

```powershell
$name = "cairn-2027.1.0-x86_64-pc-windows-msvc"
curl.exe -LO "https://github.com/kage1020/Cairn/releases/download/v2027.1.0/$name.zip"
Expand-Archive "$name.zip" -DestinationPath .
New-Item -ItemType Directory -Force "$HOME\cairn" | Out-Null
Copy-Item "$name\*" "$HOME\cairn"
[Environment]::SetEnvironmentVariable("Path", [Environment]::GetEnvironmentVariable("Path", "User") + ";$HOME\cairn", "User")
```

最後の行は、そのフォルダを `Path` に加えます。新しい PowerShell のウィンドウを開くと反映されます。

### macOS と Linux

ターミナルで、`name` を表の名前に替えて実行します。

```sh
name=cairn-2027.1.0-aarch64-apple-darwin
curl -LO "https://github.com/kage1020/Cairn/releases/download/v2027.1.0/$name.tar.gz"
tar -xzf "$name.tar.gz"
sudo mkdir -p /usr/local/bin
sudo cp "$name/cairn" "$name/cairn-lsp" /usr/local/bin/
```

macOS では、上のように `curl` で取ってきてください。ブラウザでダウンロードしたプログラムは、システムが実行を止めます。Linux のビルドには glibc 2.34 以降が必要です。Ubuntu 22.04 と Debian 12 は満たしています。

## Cargo でビルドする

[Rust](https://rustup.rs/) が入っていれば、次のコマンドでも入れられます。

```sh
cargo install cairn-lang-cli
cargo install cairn-lang-lsp    # エディタ用の言語サーバー
```

## 動くことを確かめる

```
$ cairn --version
cairn 2027.1.0
```

`cairn` が見つからないと言われたら、ターミナルを開き直すか、`~/cairn/cairn` のようにパスで実行してください。動いたら、[チュートリアル](/ja/tutorial/)で家を建てましょう。

`cairn docs` は、インストールしたリリースの時点でのこのサイトのページをターミナルに表示します。`cairn help` はコマンドの一覧です。

## エディタを用意する

`.crn` ファイルは、どのテキストエディタでも書けます。Visual Studio Code では、色分け、補完、入力中の誤りの表示も使えます。

1. 拡張機能を入れます。拡張機能ビューで「Cairn」を検索するか、`code --install-extension kage1020.cairn-lang` を実行してください。VSCodium などの派生エディタでは [Open VSX](https://open-vsx.org/extension/kage1020/cairn-lang) にあります。
2. 拡張機能は、上で入れた `cairn-lsp` を動かします。`Path` にないときは、設定 `cairn.serverPath` にフルパスを書きます。
3. 設定 `cairn.edition` と `cairn.target` に、遊んでいる Minecraft を `java` と `1.21.4` のように書くと、ブロック名も調べます。

言語サーバーに対応したほかのエディタでも、`.crn` ファイルに `cairn-lsp` を使えます。標準入出力で Language Server Protocol を話します。
