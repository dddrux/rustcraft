<p align="center"><img src="docs/banner.png" alt="Rustcraft" width="100%"></p>

<p align="center"><b>Um jogo de blocos inspirado na jogabilidade do Minecraft 1.12.2, escrito em Rust.</b><br>
Clean-room · renderização própria (OpenGL, Vulkan ou só CPU) · do PC ao Raspberry Pi e ao celular.</p>

<p align="center">
<a href="https://github.com/dddrux/rustcraft/releases/latest"><img alt="Versão" src="https://img.shields.io/github/v/release/dddrux/rustcraft?label=vers%C3%A3o&style=for-the-badge&color=e07a3f&labelColor=0d1117"></a>
<img alt="Downloads" src="https://img.shields.io/github/downloads/dddrux/rustcraft/total?style=for-the-badge&color=4f9d45&labelColor=0d1117">
<img alt="Rust" src="https://img.shields.io/badge/100%25-Rust-a8582c?style=for-the-badge&logo=rust&labelColor=0d1117">
</p>

<p align="center"><a href="#-baixar-e-jogar">Baixar</a> · <a href="#-controles">Controles</a> · <a href="#-compilar">Compilar</a> · <a href="#-para-quem-desenvolve">Desenvolver</a></p>

---

## ⬇ Baixar e jogar

| Sistema | Download |
|---|---|
| **Windows** | [64 bits][w64] · [32 bits][w32] |
| **Linux (.deb)** | [x86 64][d64] · [x86 32][d32] · [ARM 64][da64] · [ARM 32][da32] |
| **Linux portátil** | [x86 64][t64] · [x86 32][t32] · [ARM 64][ta64] · [ARM 32][ta32] |
| **Raspberry Pi 3B** | [64 bits (.deb)][p64] · [32 bits (.deb)][p32] |
| **Android** | [ARM 64][a64] · [ARM 32][a32] · [x86][a86] · [x86 64][ax64] |
| **Ferrix OS** | [instalador .epe][fx] |

- **Windows:** extraia o `.zip` numa pasta sua e abra `rc-client.exe`.
- **Debian/Ubuntu:** `sudo apt install ./rustcraft-linux64.deb` e depois `rustcraft`.
- **Linux portátil:** `mkdir rustcraft && tar -xf rustcraft-linux64.tar.gz -C rustcraft && cd rustcraft && ./rc-client`
- **Android:** abra o APK e permita instalar desta fonte. Na dúvida, use ARM 64.

## 🔄 Atualização automática

Ao abrir, o jogo procura em segundo plano uma versão mais nova para a sua plataforma e avisa no chat.

| Instalação | O que acontece |
|---|---|
| Windows e Linux portátil | Baixa e instala. Basta reiniciar. |
| `.deb` | Baixa e pede sua senha para instalar. |
| Android | Abre o APK no navegador para você confirmar. |

Mundos e opções não fazem parte do pacote de atualização. Para desligar: `RC_NO_UPDATE=1`.

## ✨ O que há no jogo

- Modos sobrevivência e criativo, com inventário, fabricação e lixeira.
- Mundo salvo no **formato Anvil do 1.12.2** (`level.dat` + `region/*.mca`).
- Chat com comandos (`/help` lista), F3 de depuração e 3ª pessoa.
- Menu de opções: distância, FOV, sensibilidade, FPS, VSync, renderizador, escala e threads.
- Teclas configuráveis em **Controles**.
- Versão web para jogar no celular pela rede local ([guia](docs/WEB.md)).
- Mods em `mods/` (pastas ou `.zip`): braços CEM, como os dedos, e mods em código ([guia](docs/MODDING.md)).

## 📺 Telão multiplayer (estilo WebDisplays)

O anfitrião abre o mundo na rede local. Para a tela ocupar uma parede, faça um retângulo de um mesmo bloco (2×2 até 16×9) em pé, mire nele de perto e digite o comando; sem parede na mira, o telão aparece solto 7 blocos à frente.

| Ação | Como |
|---|---|
| Abrir site | `/tv youtube.com` |
| Vídeo com som em qualquer sistema | `/tv filme.mp4`, link direto, ou `/tv video <link do YouTube>` (precisa do yt-dlp) |
| Clicar / rolar | mire na tela: botão direito / roda do mouse |
| Digitar | mire e aperte `K` (Esc sai), ou `/tv digitar texto` e `/tv enter` |
| Navegar | `/tv voltar` · `/tv recarregar` · `/tv pausar` |
| Deixar os outros controlarem | `/tv liberar` · `/tv trancar` (padrão: trancado) |
| Volume (cada um) | `/tv volume 0-100` |
| Desligar | `/tv parar` ou quebrar a parede |

- **Só o anfitrião instala programas:** Chrome, Chromium ou Edge (sites), ffmpeg (vídeos) e, opcional, yt-dlp. Android só assiste e controla.
- **Som de sites:** só com anfitrião Linux com PulseAudio/PipeWire (`pactl`). No Windows o site aparece sem som transmitido; `/tv video` e arquivos têm som.
- **Segurança:** com o telão liberado, os convidados navegam usando a internet e a rede do anfitrião.
- Libere a porta do jogo **+ 1** (TCP). Feito para rede local.

## 🎮 Controles

| Tecla | Ação | Tecla | Ação |
|---|---|---|---|
| `W A S D` | Andar | `E` | Inventário |
| `Espaço` | Pular | `1`–`9` | Barra rápida |
| `Shift` | Agachar / desmontar | `Q` | Largar item |
| `Ctrl` | Correr | `F` | Segunda mão |
| `T` ou `/` | Chat / comando | `R` | Organizar (no inventário) |
| `F3` | Depuração | `F4` | Criativo / sobrevivência |
| `F5` | Trocar câmera | `J` | Diário |
| `Esc` | Pausa e opções | | |

## 🛠 Compilar

```bash
git clone https://github.com/dddrux/rustcraft.git && cd rustcraft
./run.sh        # compila e joga
./teste.sh      # testes headless
./build.sh      # menu de plataformas (saída em dist/)
```

> Os scripts `run`, `build` e `patch` chamam `autocommit.sh`, que faz commit e push. Leia-o antes de usar num fork.

`./build.sh` publica pelo `gh` a release do que tiver compilado (`RC_PUBLISH=0` não publica). iOS só compila no macOS. Detalhes em [docs/UPDATE.md](docs/UPDATE.md).

## 🧩 Para quem desenvolve

```
bins/      client e server
crates/    core · world · entity · gfx · audio · platform · modapi · game · tests
tools/     geradores de textura e som, empacotador, servidor web
```

[Arquitetura](docs/ARCHITECTURE.md) · [Portabilidade](docs/PORTING.md) · [Assets](docs/ASSETS.md) · [Regra 100% Rust](docs/RUST_ONLY.md) · [Guia de contribuição](docs/SKILL.md)

## 🚧 Estado atual

Projeto em desenvolvimento. Limitações conhecidas:

- O inventário ainda não é salvo.
- Blocos ainda não suportados viram ar ao abrir um mundo.
- O `rc-server` só responde à consulta de status (protocolo 340); ainda não dá para jogar nele.
- Ocultação de chunks, NPCs, terreno e marcos de bioma têm ajustes pendentes ([fila](PENDENCIAS.md)).

---

<sub>Projeto independente, sem vínculo com a Mojang ou a Microsoft. Minecraft é marca de seus donos.</sub>

[w64]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-win64.zip
[w32]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-win32.zip
[d64]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-linux64.deb
[d32]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-linux32.deb
[da64]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-linux-arm64.deb
[da32]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-linux-arm32.deb
[t64]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-linux64.tar.gz
[t32]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-linux32.tar.gz
[ta64]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-linux-arm64.tar.gz
[ta32]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-linux-arm32.tar.gz
[p64]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-pi3-64.deb
[p32]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-pi3-32.deb
[a64]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-android-arm64.apk
[a32]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-android-arm32.apk
[a86]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-android-x86.apk
[ax64]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-android-x64.apk
[fx]: https://github.com/dddrux/rustcraft/releases/latest/download/rustcraft-ferrix.epe
