## Zedless 2.0.0

Vibe-coding focused local release. No account, no agent panel, no extension store, no telemetry — now smaller (`96.3 MB`), lighter on RAM (`43.3 MB` idle PSS, `50.6 MB` project open), and with **Open GitHub Project**.

### Downloads

| Platform | Asset |
|---|---|
| Linux x86_64 | `zedless-linux-x86_64.tar.gz` |
| Windows x86_64 | `zedless-windows-x86_64.zip` |
| Checksums | `SHA256SUMS.txt` |

### Linux

```sh
tar -xzf zedless-linux-x86_64.tar.gz
cd zedless-linux-x86_64
./install.sh
```

Installs to `~/.local` (binary in `~/.local/lib/zedless`, launcher `zedless` with `MALLOC_ARENA_MAX=2`, desktop entry and icon). Uninstall instructions are in the README.

### Windows

Extract `zedless-windows-x86_64.zip` and run `zedless.exe`. The build is
portable. It is unsigned, so SmartScreen will warn; verify the SHA-256 before
running.

### Highlights

- **Open GitHub Project** under **Open Local Folders** with `owner/repo` shorthand and automatic workspace open.
- Vibe-coding trim: removed debugger (DAP), Jupyter REPL, audio, dev containers, extensions UI, dead AI/dev crates, and the `wasmtime` / `tree-sitter/wasm` runtime while keeping editor core, terminal, LSP, tree-sitter, git/diff, Remote SSH, markdown preview, and image viewer.
- Lower resource floor on Linux: **43.3 MB** idle PSS (**50.6 MB** project open), **37** threads (down from 61), and **96.3 MB** binary (down from 111 MB) via `malloc_trim(0)`, `MALLOC_ARENA_MAX=2`, global `-C force-unwind-tables=no`, and `--strip-all`.

### Known limitations

- `client` and `channel` remain linked to the editor core; removing them requires API rework.
- WASM extensions and custom `.wasm` grammars are disabled in 2.0.0.
- Windows builds are unsigned.
- macOS is not built.

### License and attribution

GPL-3.0-or-later, inherited from Zed. Based on Zed `v1.26.2`
(`c427327`). Zedless is an unofficial fork, not affiliated with Zed Industries.
See `NOTICE` and `LICENSE`.

Checksums are published in `SHA256SUMS.txt`.
