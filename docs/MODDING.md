# Mods

## Usar um mod
1. Copie uma pasta ou um `.zip` para `mods/`.
2. Abra o launcher e entre na aba **Mods**, que relê a pasta.
3. Use o botão **Ligado/Desligado**. No PC, a troca vale no próximo JOGAR.

Os desligados ficam em `mods/desativados.txt`, um nome de arquivo por linha. Mods `.jar` (Forge/Fabric) não rodam.

## O que é lido hoje
| Arquivo | Uso |
|---|---|
| `mod.toml` | `name = "..."` e `description = "..."`, uma linha cada (opcional) |
| `pack.mcmeta` | descrição, se não houver `mod.toml` |
| `icon.png` ou `pack.png` | foto na lista |
| `assets/minecraft/emf/cem/` ou `optifine/cem/` | `player.jem` e `player_slim.jem` (braços) |

A aba Mods mostra o efeito de cada um: **Muda os braços**, **Modelo .jem com erro** ou **Sem efeito no jogo ainda**. Ela indica o que o mod traz, mesmo que esteja desligado.

A descrição do `pack.mcmeta` pode ser texto, lista ou objeto (`text`/`extra`); códigos de cor `§` são removidos.

Sem `name`, vale o nome do arquivo. No `.zip`, os caminhos ficam na raiz (não zipe a pasta de fora).

## Criar um mod simples
```
mods/meu_mod/
  mod.toml
  icon.png
  assets/minecraft/emf/cem/player.jem
```
```toml
name = "Meu mod"
description = "Braços novos"
```

## Modelo de braços (`.jem`)
- Partes lidas: `right_arm`, `left_arm`, `right_sleeve`, `left_sleeve`. As demais são ignoradas.
- Os dois braços precisam ter ao menos uma caixa, com no máximo 128 por braço (mangas contam).
- Cada caixa precisa de `coordinates` e dos seis `uvNorth`, `uvSouth`, `uvEast`, `uvWest`, `uvUp`, `uvDown`. Se faltar algum, o modelo inteiro é ignorado.
- `sizeAdd` aumenta a caixa. `submodels` aceita um nível, com `translate` e `rotate`.
- O UV aponta para a skin do jogador (64x64). Textura própria não é lida.
- Skin fina usa `player_slim.jem`; sem ele, usa `player.jem`.
- Dois mods com braços: vale o primeiro em ordem alfabética.
- A armadura mantém o formato padrão. Zumbis não usam o modelo.

## Multiplayer
Os mods são de cada jogador: nada é enviado pela rede. Quem tem o mod ligado vê os braços novos em si e nos outros jogadores.

Navegador, Android e iOS levam o pack dos dedos dentro do binário. No navegador não dá para gravar a escolha de desligar.

## Limites
- `.zip` de até 64 MB, sem senha, com arquivos armazenados ou em deflate.
- Cada arquivo lido: até 8 MB.
- Foto: PNG sem entrelaçamento, até 1024x1024, 8 bits por canal (ou paleta).

## Quando não funciona
| Sintoma | Conferir |
|---|---|
| Mod não aparece | é pasta ou `.zip` dentro de `mods/`; zip dentro dos limites |
| Sem foto | nome `icon.png`/`pack.png`, na raiz, dentro dos limites |
| Braços não mudam | mod ligado; caminho do `.jem`; os seis UVs em toda caixa; outro mod antes na ordem |

## Para quem programa
- `crates/game/src/mods.rs`: varredura, zip, JSON e `.jem`.
- `model.rs` (`mod_arm`): desenho e dobra no cotovelo; `hand.rs`: 1ª pessoa.
- `launcher.rs`: aba Mods.
- Testes: `cargo test -p rc-game --lib mods::`
- Mods em código: implemente `rc_modapi::Mod` (`init` registra blocos). Eles são compilados junto com o jogo; veja `Example` em `crates/modapi`.

Blocos, itens e receitas por arquivos de dados em `mods/` **ainda não existem** (ver `PENDENCIAS.md`).
