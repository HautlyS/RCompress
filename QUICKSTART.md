# RCompress - Quick Start

## 🚀 Compilação Rápida

```bash
# Tudo
cargo build --release --workspace

# Apenas CLI (mais rápido)
cargo build --release -p rcompress-cli
```

## 💡 Uso Rápido

### Comprimir uma foto
```bash
./target/release/rcompress --input photo.jpg --quality 75 --format webp
```

### Comprimir pasta inteira (paralelo)
```bash
./target/release/rcompress --input ./photos --quality 80 --parallel --format webp
```

### Ver presets disponíveis
```bash
./target/release/rcompress presets
```

### Estatísticas de uma pasta
```bash
./target/release/rcompress stats --path ./photos
```

## 🧪 Testar

```bash
./test.sh
```

## 📊 Resultados Esperados

- **Compressão**: 70-90% de redução
- **Output**: Sempre menor que input
- **Formatos**: WebP, AVIF, JPEG, PNG
- **Qualidade**: 1-100 (recomendado: 75-85)

## 🎯 Exemplos Reais

```bash
# Web otimizada (qualidade 60)
./target/release/rcompress --input site/images --quality 60 --parallel --format webp

# Balanceado (qualidade 80)
./target/release/rcompress --input photos --quality 80 --format webp

# Máxima qualidade (95)
./target/release/rcompress --input portfolio --quality 95 --format avif

# Tamanho mínimo (40)
./target/release/rcompress --input thumbnails --quality 40 --format webp
```

## 🔧 Opções Úteis

- `--parallel`: Usa todos os cores (mais rápido)
- `--recursive`: Processa subpastas
- `--overwrite`: Sobrescreve originais
- `--strip-metadata`: Remove EXIF
- `--max-width 1920`: Limita largura
- `--max-height 1080`: Limita altura

## 📦 Instalar

```bash
make install
# Instala em ~/.local/bin
```

## 🆘 Ajuda

```bash
./target/release/rcompress --help
```

## ✅ Verificar Instalação

```bash
# Deve mostrar versão 0.4.0
./target/release/rcompress --version

# Deve listar comandos
./target/release/rcompress --help
```
