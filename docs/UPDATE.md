# Atualização automática e releases (manter em todo patch)
- Toda `./build.sh` (uma plataforma ou várias) publica a release `vN` com os pacotes que deram certo (`scripts/release.sh`, via `gh`). `RC_PUBLISH=0` compila sem publicar.
- `NOTAS.md` = notas desta versão: atualize antes de publicar. Vai embutido no binário (aba Novidades do launcher) e no texto da release (lido por quem ainda está na versão antiga).
- Windows/Linux com janela: quem procura e instala a atualização é o launcher; o jogo aberto por ele (`rc-client --jogo`) não procura.
- N = minutos desde 1970 (tag, versão do .deb e versionCode do APK).
- O jogo (`bins/client/src/update.rs`) procura ao abrir, em segundo plano, a maior versão entre as 30 últimas releases que tenha o arquivo da plataforma (release parcial não afeta as outras). `RC_NO_UPDATE=1` desliga.
- Nomes fixos: `rustcraft-<id>.{tar.gz|zip|deb|apk}`. Mudar quebra a atualização de quem já instalou.
- Windows/Linux portátil: troca os arquivos na pasta do jogo. `.deb`: `pkexec apt-get install`. Android: abre o APK no navegador; o usuário confirma a instalação.
- Android: guarde `~/.android/debug.keystore`; com outra chave o APK novo não instala por cima.
