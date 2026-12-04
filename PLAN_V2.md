# Zedless v2 Experimental Plan (Vibe-Coding Focus)

Branch: `v2-experimental` (branched from `public`)

## Goal
Build an ultra-lightweight local IDE tailored for vibe coding with AI CLI tools alongside the editor, keeping essential coding & remote workflows while cutting dead/unused subsystems and heavy runtime bloat.

## Kept
- Editor core (rope, multi-cursor, vim mode)
- Terminal (`terminal_view`)
- Git panel & Diff viewer (`git_ui`)
- Tree-sitter + LSP (`languages`, `language_tools`)
- Project panel, Search, File finder, Outline, Open GitHub Project
- Remote SSH (`remote`)
- Markdown preview (`markdown_preview`), Image viewer (`image_viewer`)
- Themes, Keymaps, Settings

## Removed / Disabled
- **Fase 1 (Build flags, allocator & dead-weight cleanup):**
  - Unwind tables (`-C force-unwind-tables=no`, `-fno-unwind-tables -fno-asynchronous-unwind-tables`) + `--strip-all`
  - Keep system glibc allocator (`mimalloc` tested & reverted: triggered 96 MB Linux `AnonHugePages`, increasing idle PSS from ~51 MB to 137 MB)
  - Remove `gpui/profiler`, `gpui_platform/screen-capture` (moved to test features only)
  - Remove dead/internal crates from `crates/zed`: `codestral`, `language_model`, `component_preview`, `inspector_ui`, `miniprofiler_ui`, `input_latency_ui`, `auto_update`, `auto_update_ui`, `crashes`, `hang_telemetry`, `language_onboarding`
- **Fase 2 (Non-vibe-coding features):**
  - Debugger stack: `debugger_ui`, `debugger_tools`, `dap_adapters`, `debug_adapter_extension`
  - Jupyter REPL (`repl`), Audio (`audio`), Dev Containers (`dev_container`), Extensions UI (`extensions_ui`)
  - Extras: `journal`, `tabular_data_preview`, `svg_preview`
- **Fase 3 (WASM & Threading):**
  - `extension_host`: make `wasmtime` / `wasmtime-wasi` / `wasmparser` optional (`wasm` feature, off by default) and stub `wasm_host`
  - `language`: disable `tree-sitter/wasm` feature and `WasmStore` so `wasmtime` / `cranelift` are completely unlinked
  - `gpui_linux`: cap background worker threads (`clamp(MIN_THREADS, 4)`)
- **v2.1 (Zero-Feature-Cut Polish):**
  - Remove remaining `tree-sitter/wasm` features (`migrator`, `edit_prediction_context`, `languages`, `multi_buffer`, `language_tools`) so `wasmtime` & `cranelift` are 100% gone from dependency tree
  - Disconnect leaked `audio`, `codestral`, `cpal` from `settings_ui` and `edit_prediction` (`copilot`) from `language_tools`
  - Apply `-C force-unwind-tables=no` across all Linux crates via `.cargo/bundle-config.toml`
  - Add `libc::malloc_trim(0)` on idle trim (`crates/zed/src/main.rs`) and `MALLOC_ARENA_MAX=2` in launcher (keep Rayon thread count uncapped)
