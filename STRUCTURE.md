# RCompress - Estrutura Organizada ✅

## 📦 Crates

```
RCompress/
├── Cargo.toml                      # Workspace root
│
├── crates/
│   ├── rcompress-core/            # ✅ Core library (shared)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── models.rs
│   │       ├── compression.rs
│   │       ├── video_compression.rs
│   │       ├── file_handler.rs
│   │       └── config.rs
│   │
│   ├── rcompress-cli/             # ✅ CLI (Command Line Interface)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       └── main.rs
│   │
│   └── rcompress-tui/             # ✅ TUI (Terminal UI - Ratatui)
│       ├── Cargo.toml
│       └── src/
│           └── main.rs
│
└── src-tauri/                     # ✅ GUI (Tauri + Vue.js)
    ├── Cargo.toml                 # Package: rcompress-gui
    └── src/
        ├── main.rs
        └── lib.rs
```

## 🎯 Binários Gerados

```bash
target/release/
├── rcompress           # CLI (6.2MB)
├── rcompress-tui       # TUI (603KB)
└── rcompress-gui       # GUI (11MB)
```

## 🔧 Compilação

```bash
# Compilar tudo
cargo build --release --workspace

# Compilar individual
cargo build --release -p rcompress-core
cargo build --release -p rcompress-cli
cargo build --release -p rcompress-tui
cargo build --release -p rcompress-gui
```

## 🚀 Uso

### CLI
```bash
# Verbose com keep
./target/release/rcompress --input photos/ --quality 75 --verbose --keep

# Overwrite
./target/release/rcompress --input photo.jpg --quality 80 --overwrite

# Padrão (salvar ao lado)
./target/release/rcompress --input photos/ --quality 75
```

### TUI
```bash
./target/release/rcompress-tui
```

### GUI
```bash
./target/release/rcompress-gui
# ou
pnpm tauri dev
```

## ✨ Novos Recursos

### CLI Verbose Mode
- Mostra status de cada arquivo individualmente
- `--verbose` ou `-v`

### Modos de Salvamento
1. **Padrão**: Salva ao lado com `-compressed` no nome
2. **--keep**: Cria subfolder `compressed/` e salva lá
3. **--overwrite**: Substitui o arquivo original

### Exemplos

```bash
# Verbose + Keep
rcompress --input photos/ --quality 75 --verbose --keep
# Output: photos/compressed/photo1-compressed.webp

# Overwrite
rcompress --input photo.jpg --quality 80 --overwrite
# Output: photo.jpg (substituído)

# Padrão
rcompress --input photo.jpg --quality 75
# Output: photo-compressed.webp (ao lado)
```

## 📊 Estrutura de Dependências

```
rcompress-core (biblioteca base)
    ├── image, oxipng, webp, mozjpeg
    ├── walkdir, rayon, serde
    └── anyhow, thiserror

rcompress-cli (CLI)
    ├── rcompress-core
    ├── clap (argumentos)
    ├── indicatif (progress)
    └── colored (output)

rcompress-tui (TUI)
    ├── rcompress-core
    ├── ratatui (UI)
    └── crossterm (terminal)

rcompress-gui (GUI)
    ├── rcompress-core
    ├── tauri 2.x
    └── tauri-plugin-opener
```

## ✅ Status

- ✅ **rcompress-core**: Compilando
- ✅ **rcompress-cli**: Compilando e testado
- ✅ **rcompress-tui**: Compilando
- ✅ **rcompress-gui**: Compilando
- ✅ Estrutura organizada
- ✅ Nomes padronizados (rcompress-*)
- ✅ Verbose mode funcionando
- ✅ --keep e --overwrite funcionando

## 🎨 Nomenclatura Padronizada

Todos os crates seguem o padrão `rcompress-*`:
- `rcompress-core` - Biblioteca compartilhada
- `rcompress-cli` - Interface de linha de comando
- `rcompress-tui` - Interface terminal (Ratatui)
- `rcompress-gui` - Interface gráfica (Tauri)

---

**Versão**: 0.4.0  
**Status**: ✅ 100% Organizado e Funcional
