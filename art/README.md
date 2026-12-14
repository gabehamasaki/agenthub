# Sprites

Fontes dos sprites, desenhados com o NoctAssetForge. O app usa só os arquivos exportados em `public/sprites`.

Para alterar, com `NOCT` apontando para a pasta do NoctAssetForge e a partir da raiz deste repositório:

```bash
mkdir -p "$NOCT/projects/agenthub" && cp -r art/STYLE.md art/source "$NOCT/projects/agenthub/"
OUT="$PWD/public/sprites"
(cd "$NOCT" && npm run check -- agenthub && for part in characters room; do npm run export -- agenthub "$part" --out-dir "$OUT"; done)
```

O ícone do app sai da mesma arte, mas não vai para `public`. O Tauri gera os tamanhos, e só os listados em `tauri.conf.json` (mais o `icon.png`) ficam em `src-tauri/icons`:

```bash
(cd "$NOCT" && npm run export -- agenthub app/icon)
pnpm tauri icon "$NOCT/projects/agenthub/assets/app/icon.png" -o /tmp/agenthub-icons
```

A logo do README também sai daqui: `npm run export -- agenthub app/logo`, copiada para `docs/assets/logo.png`.
