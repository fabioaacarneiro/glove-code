# Glove Code

The code editor and IDE of [Glove OS](https://github.com/fabioaacarneiro/glove), written in Rust
on [glove-ui](https://github.com/fabioaacarneiro/glove-ui) (everything drawn on the GPU).

- The editing of VS Code: its shortcuts, several cursors, the command palette (Ctrl+Shift+P),
  Go to File (Ctrl+P), find and replace with regular expressions, in the file and in the project.
- Language servers (LSP): completion, errors, go to definition, references, rename, format.
- Java: Maven and Gradle projects, Eclipse and IntelliJ projects, run and debug.
- Glove Forms screens (`.gform`): the Code, Split and Design modes on top of the tab, as in
  Android Studio, with the same designer as `gforms` (anchors, margins, Organize, chains,
  preview sizes). See [the designer guide](https://github.com/fabioaacarneiro/glove-forms/blob/master/docs/designer.md)
  and [the format](https://github.com/fabioaacarneiro/glove-ui/blob/main/docs/gform.md).
  New Project ▸ Rust ▸ Glove Forms makes an app with its screen in `screens/main.gform`.
- Git, an integrated terminal (Ctrl+`), Zed extensions and themes, the Claude agent.
- Its settings in the format of Zed (`settings.json`, `keymap.json`); imports those of VS Code and Zed.

It runs on Glove OS and on any Linux desktop with Wayland.

## Install

- **Glove OS:** comes with the system (from its apt repository).
- **Debian, Ubuntu:** the `.deb` of the [latest release](https://github.com/fabioaacarneiro/glove-code/releases/latest):
  `sudo apt install ./glove-code_*.deb`

## Use

`gcode [folder] [file[:line[:column]]]…` works as the `code` of VS Code: `gcode .` opens the folder,
`-n` a new window, `-w` waits for the tab to close (for `git commit`), `-` reads the standard input.

## Build

```sh
git clone --recursive https://github.com/fabioaacarneiro/glove-code
cd glove-code
cargo build --release          # target/release/gcode
cargo test --release
sh packaging/deb.sh            # pacotes/glove-code_<version>_amd64.deb
```

Needs Rust 1.89 or newer cmake and the `libxkbcommon-dev` headers.

## Translations

The texts in the code are in Portuguese; `locales/en.po` has them in English (the language of
the system chooses). Those of glove-ui come from its repository.

## License

GPL-3.0-or-later. The built-in file icons (`data/fileicons.tar.gz`) come from the Material Icon
Theme (MIT) with the mapping of the Zed extension (Apache-2.0); their licenses go inside the archive.
