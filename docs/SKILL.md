# SKILL — como evoluir o Rustcraft (leia antes de qualquer mudança)

## 1. Regras de ouro
1. **100% Rust** → `docs/RUST_ONLY.md`. 2. Clean-room: zero código/asset da Mojang; sons e texturas vêm de `tools/`.
3. Dependências só descem: `game → … → core`. 4. SO/GPU só atrás de `Platform`/`Backend`.
5. Código curto, comentado, sem gambiarra e sem redundância. Dados > código.
6. Uma mudança = um patch pequeno. Marque pendências com `TODO(patch)`.

## 2. Protocolo de patch
- Nome: `patch-NN.zip` (NN com 2 dígitos, sequencial, lido de `patches/applied.txt` + 1).
- Conteúdo: **só** os arquivos novos/alterados, com caminhos relativos à raiz do projeto.
- Aplicar: `./patch.sh patch-NN.zip` → descompacta, roda `./teste.sh`, registra e commita `patch-NN`.
- (Só o patch-01 é aplicado à mão: `unzip -o patch-01.zip` e depois `./teste.sh`.)
- Ao reportar um bug, a resposta deve ser: **o patch-NN que corrige** (zip) + 3 linhas dizendo o que mudou.
- Todo patch inclui/ajusta testes da área tocada. Nenhum patch pode quebrar `./teste.sh`.
- Atualize `patches/INDEX.md` (número → área → status) em todo patch.

## 3. Mapa área → onde mexer
| Problema | Crate | Roadmap |
|---|---|---|
| render lento/errado | `gfx` | P13 rasterizador, P09 GL, P10 Vulkan |
| janela/input/SO | `platform` | P03 |
| blocos/chunks/luz/geração/save | `world` | P04–P07 |
| mobs/IA | `entity` | P08 |
| som | `audio`, `tools/soundgen` | sob demanda |
| mods | `modapi` | P11 |
| loop/FPS/ticks | `game` | sob demanda |
| rede/servidor | `bins/server` | P12 |

## 4. Testes (compactos, economizam tokens)
- Tudo em `crates/tests/tests/all.rs`: **1 função por área, casos em tabela**.
- `./teste.sh` imprime só 2–3 linhas (passou/falhou + erros). `./teste.sh -v` = saída completa.
- Novo caso = 1 linha na tabela, não uma função nova.

## 5. Scripts
`./build.sh [alvo]` compila+sons+commit · `./run.sh [--debug] [client|server]` roda · `./teste.sh` testes · `./patch.sh zip` aplica patch.

## 6. Performance (diretrizes)
Render sem limite de FPS, lógica 20 TPS fixo; chunks em seções 16³ lazy; IA com `interval` e LOD por distância;
mesher com culling de faces ocultas; loja de vértices compacta (16 B); poucos pipelines. Inspirações: Sodium (meshing/batching),
Lithium (IA/ticks), Starlight (luz), Phosphor, C2ME (chunks em paralelo) — reimplementar a ideia em Rust, nunca copiar código.

## 7. Pesquisa pendente (mega skill)
Compilar notas sobre TinyGL, Vulkan↔GL unificado, porting para kernel novo, formato Anvil, protocolo 340. Adicionar aqui via patch.
