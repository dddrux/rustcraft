# Assets (layout idêntico ao resource pack 1.12.2)
```
assets/minecraft/
  blockstates/<bloco>.json     bloco -> modelo
  models/block/<bloco>.json    modelo -> textura
  textures/blocks|items|gui|entity/*.png
  sounds/<grupo>/*.wav         (1.12 usa .ogg; aqui .wav gerado)
  lang/en_us.lang
```
Tudo é **gerado por nós** (`rc-texgen`, `rc-soundgen`, rodados pelo `build.sh`) — nada da Mojang.
Um resource pack externo do usuário pode sobrescrever qualquer arquivo com o mesmo caminho.
