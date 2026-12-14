# Sprites

Fontes dos sprites, desenhados com o NoctAssetForge. O app usa só os arquivos exportados em `public/sprites`.

Para alterar, com `NOCT` apontando para a pasta do NoctAssetForge e a partir da raiz deste repositório:

```bash
mkdir -p "$NOCT/projects/agenthub" && cp -r art/STYLE.md art/source "$NOCT/projects/agenthub/"
OUT="$PWD/public/sprites" && (cd "$NOCT" && npm run check -- agenthub && npm run export -- agenthub --out-dir "$OUT")
```
