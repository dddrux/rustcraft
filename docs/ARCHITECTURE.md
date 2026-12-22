# Arquitetura

```
bins/client,server   executáveis finos (só montam as peças)
crates/core          tipos base, registry (sem deps)
crates/platform      ÚNICA camada dependente de SO  -> portar = implementar trait Platform
crates/gfx           DrawList + trait Backend       -> soft(TinyGL-like) | gl | vulkan
crates/audio         síntese procedural de sons
crates/world         blocos, chunks, luz, geração, save próprio (`save.rs`; Anvil é futuro)
crates/entity        IA por goals (modelo vanilla) com LOD
crates/modapi        mods por dados + trait Mod (WASM no futuro)
crates/game          loop 20 TPS fixo + render livre
tools/               geradores de assets (sons, texturas) — nada da Mojang
```

## Regras
1. Dependências só descem (game -> ... -> core). Nunca o contrário.
2. Zero crates externas no núcleo: compila offline em qualquer alvo.
3. Tudo dependente de SO/GPU fica atrás de trait (`Platform`, `Backend`).
4. Dados > código: blocos/itens/receitas em arquivos, mods sem recompilar.
5. Cada patch = 1 commit pequeno. `TODO(patch)` marca o próximo passo.

## Clean-room
Comportamento da 1.12.2 é reimplementado a partir de documentação pública/observação.
Nenhum código, textura ou som da Mojang. Sons/texturas são gerados por `tools/`.

## Roadmap de patches
P1 rasterizador soft | P2 janela por plataforma | P3 mesher+culling | P4 luz | P5 worldgen
P6 save Anvil | P7 mobs | P8 rede 340 | P9 GL | P10 Vulkan | P11 mods WASM
