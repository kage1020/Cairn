---
title: Install
description: Get the cairn compiler on Windows, macOS or Linux from a prebuilt archive, and check that it runs.
---

`cairn` is one program you run in a terminal. Download it below, or try Cairn first in the
[playground](/playground/), which runs in the browser and installs nothing.

## Download a release

Every [release](https://github.com/kage1020/Cairn/releases/latest) carries one archive for each
system. Take the one whose name holds yours:

| System | Archive |
|---|---|
| Windows | `cairn-<version>-x86_64-pc-windows-msvc.zip` |
| Windows on Arm | `cairn-<version>-aarch64-pc-windows-msvc.zip` |
| macOS, Apple silicon | `cairn-<version>-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `cairn-<version>-x86_64-apple-darwin.tar.gz` |
| Linux, x86-64 | `cairn-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux, 64-bit Arm | `cairn-<version>-aarch64-unknown-linux-gnu.tar.gz` |

Each holds a folder of the same name with `cairn` and `cairn-lsp`, the language server an editor
runs. The commands below fetch the archive, unpack it and make both run from any folder.

### Windows

In PowerShell, which the Start menu finds by name:

```powershell
$name = "cairn-2027.1.0-x86_64-pc-windows-msvc"
curl.exe -LO "https://github.com/kage1020/Cairn/releases/download/v2027.1.0/$name.zip"
Expand-Archive "$name.zip" -DestinationPath .
New-Item -ItemType Directory -Force "$HOME\cairn" | Out-Null
Copy-Item "$name\*" "$HOME\cairn"
[Environment]::SetEnvironmentVariable("Path", [Environment]::GetEnvironmentVariable("Path", "User") + ";$HOME\cairn", "User")
```

The last line puts that folder on your `Path`. Open a new PowerShell window, which reads it.

### macOS and Linux

In a terminal, with the name from the table:

```sh
name=cairn-2027.1.0-aarch64-apple-darwin
curl -LO "https://github.com/kage1020/Cairn/releases/download/v2027.1.0/$name.tar.gz"
tar -xzf "$name.tar.gz"
sudo mkdir -p /usr/local/bin
sudo cp "$name/cairn" "$name/cairn-lsp" /usr/local/bin/
```

On macOS, fetch it with `curl` as above: the system blocks a program a browser downloaded. The
Linux builds need glibc 2.34 or later, as Ubuntu 22.04 and Debian 12 have.

## Or build it with Cargo

With [Rust](https://rustup.rs/) installed:

```sh
cargo install cairn-lang-cli
cargo install cairn-lang-lsp    # the language server, for an editor
```

## Check that it runs

```
$ cairn --version
cairn 2027.1.0
```

If the terminal does not find `cairn`, open a new one, or run it by its path, such as
`~/cairn/cairn`. Then build a house with the [tutorial](/tutorial/).

`cairn docs` prints this site's pages in the terminal as they stood in the release you installed,
and `cairn help` lists the commands.

## Set up an editor

Any text editor writes a `.crn` file. Visual Studio Code also colours it, completes it and marks
mistakes as you type:

1. Install the extension: search the Extensions view for "Cairn", or run
   `code --install-extension kage1020.cairn-lang`. VSCodium and other forks find it on
   [Open VSX](https://open-vsx.org/extension/kage1020/cairn-lang).
2. It runs the `cairn-lsp` installed above. If it is not on your `Path`, give its full path in the
   `cairn.serverPath` setting.
3. Set `cairn.edition` and `cairn.target` to the Minecraft you play, such as `java` and `1.21.4`,
   and it checks block names too.

Any other editor with a language server client can start `cairn-lsp` for `.crn` files. It speaks the
Language Server Protocol over standard input and output.
