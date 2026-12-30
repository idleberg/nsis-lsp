# nsis-lsp

![Crates.io License](https://img.shields.io/crates/l/nsis-lsp?style=for-the-badge)
[![Crates.io Version](https://img.shields.io/crates/v/nsis-lsp?style=for-the-badge)](https://crates.io/crates/nsis-lsp)
[![npm Version](https://img.shields.io/npm/v/@nsis/lsp?style=for-the-badge)](https://www.npmjs.org/package/@nsis/lsp)
[![CI](https://img.shields.io/github/actions/workflow/status/idleberg/nsis-lsp/ci.yml?style=for-the-badge)](https://github.com/idleberg/nsis-lsp/actions)

> An opinionated language server for NSIS.

## Description

While still in an **experimental stage**, this language server already provides some useful features:

- code actions
- code formatting
- compiler diagnostics
- completions
- document symbols
- find references
- go-to-definition
- on-hover information
- rename symbol
- signature help
- syntax highlighting

## Installation

### Cargo

```sh
cargo install nsis-lsp
```

### Scoop

```sh
scoop bucket add nsis https://github.com/NSIS-Dev/scoop-nsis
scoop install nsis/lsp
```

### Homebrew

```sh
brew install idleberg/asahi/nsis-lsp
```

### Source

```sh
git clone https://github.com/idleberg/nsis-lsp.git
cd nsis-lsp
cargo build --release
```

The binary is at `target/release/nsis-lsp`.

## Configuration

The language server accepts settings via LSP `initializationOptions`:

| Setting                       | Type             | Default | Description                                                                             |
| ----------------------------- | ---------------- | ------- | --------------------------------------------------------------------------------------- |
| `diagnostics.preprocess_mode` | `string \| null` | `"ppo"` | Preprocessor mode for `makensis`: `"ppo"`, `"safe_ppo"`, or `null` for full compilation |
| `diagnostics.enabled_on_save` | `boolean`        | `true`  | Run compiler diagnostics on save                                                        |
| `formatter.comment_style`     | `string`         | —       | Marker for single-line comments: `"hash"` or `"semi"` (omit to keep each as written)    |
| `formatter.end_of_line`       | `string`         | —       | Line endings for formatted output: `"lf"` or `"crlf"`                                   |
| `formatter.print_width`       | `number`         | `0`     | Maximum line width before breaking with `\` continuations (`0` disables wrapping)       |
| `formatter.single_quote`      | `boolean`        | `false` | Prefer single quotes over double quotes                                                 |
| `formatter.trim_empty_lines`  | `boolean`        | `true`  | Collapse runs of blank lines                                                            |
| `makensis.path`               | `string`         | `""`    | Custom path to the `makensis` binary (uses `PATH` when empty)                           |

Indentation is not configurable here — the formatter takes it from the `tabSize`
and `insertSpaces` values the editor sends with each formatting request.

## Transports

The server speaks LSP over stdio unless told otherwise. The socket flags only ever use `127.0.0.1`.

```sh
nsis-lsp               # stdio, for editors that start the server themselves
nsis-lsp --socket 6009 # connects to an editor that is already listening, e.g. vscode-languageclient
nsis-lsp --port 6009   # listens and serves the first client to connect, e.g. when the server runs under a debugger
```

## Checking a script

To see what the server finds in a script without opening an editor, for example in CI or for a bug report:

```sh
nsis-lsp --check installer.nsi
```

Diagnostics are printed to stdout as `file:line:column: severity: message`, everything else goes to stderr. The check uses the default settings and the `makensis` found in `PATH`.

| Exit code | Meaning                                                                     |
| --------- | --------------------------------------------------------------------------- |
| `0`       | No problems found                                                           |
| `1`       | At least one warning or error, even if the check was incomplete             |
| `2`       | Nothing found, but the check is incomplete (no `makensis`, unreadable file) |

## Integrations

The following Editor extensions integrate `nsis-lsp`:

- [vscode-nsis](https://github.com/idleberg/vscode-nsis)
- [sublime-lsp-nsis](https://github.com/idleberg/sublime-lsp-nsis)
- [zed-nsis](https://github.com/idleberg/zed-nsis-extension)
- [atom-language-nsis](https://github.com/idleberg/atom-language-nsis)
- [nova-nsis](https://github.com/idleberg/nova-nsis)

## License

This work is licensed under the [Apache License, Version 2.0](LICENSE-APACHE) or [The MIT License](LICENSE-MIT).
