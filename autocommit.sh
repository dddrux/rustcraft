#!/usr/bin/env bash
# Commit automático + push para https://github.com/dddrux/rustcraft.git
# Uso: ./autocommit.sh ["mensagem"]    commita se houver mudanças e tenta o push
#      ./autocommit.sh --watch [seg]   repete a cada N segundos (padrão 120) até Ctrl+C
# Rede/credencial ausente NÃO quebra nada: o commit fica local e sobe no próximo push.
# Credenciais: use as suas (gh auth login, SSH ou credential helper). Nenhum token é guardado neste repositório.
# Variáveis: RC_REMOTE (URL), RC_BRANCH (padrão main), RC_NO_PUSH=1 (só commita).
set -uo pipefail
cd "$(dirname "$0")"
URL=${RC_REMOTE:-https://github.com/dddrux/rustcraft.git}; BR=${RC_BRANCH:-main}

setup() {
  [ -d .git ] || git init -q -b "$BR"
  if git remote get-url origin >/dev/null 2>&1; then
    [ "$(git remote get-url origin)" = "$URL" ] || git remote set-url origin "$URL"
  else git remote add origin "$URL"; fi
  [ -f .gitignore ] || printf 'target/\n*.zip\n*.ppm\n' > .gitignore
  grep -qxF '/world.*' .gitignore || echo '/world.*' >> .gitignore   # save local do jogador
  grep -qxF 'saves/' .gitignore || echo 'saves/' >> .gitignore
  grep -qxF 'dist/' .gitignore || echo 'dist/' >> .gitignore   # pacotes vão na release, não no git
  git rm -r -q --cached --ignore-unmatch dist >/dev/null 2>&1
}
once() {
  setup
  git add -A
  if ! git diff --cached --quiet; then
    git -c user.name="$(git config user.name || echo rustcraft-auto)" -c user.email="$(git config user.email || echo auto@rustcraft.local)" \
        commit -qm "${1:-auto: $(date '+%F %T')}" && echo "commit: $(git log -1 --format='%h %s')"
  fi
  [ -n "${RC_NO_PUSH:-}" ] && return 0
  git rev-parse -q --verify HEAD >/dev/null || return 0   # nada commitado ainda
  GIT_TERMINAL_PROMPT=0 timeout 60 git push -q -u origin "HEAD:$BR" 2>/dev/null \
    && echo "push ok -> $URL ($BR)" || echo "push não feito (sem rede/credencial ou branch divergente); commit ficou local"
}
if [ "${1:-}" = "--watch" ]; then
  echo "autocommit a cada ${2:-120}s (Ctrl+C para sair)"; while true; do once; sleep "${2:-120}"; done
fi
once "$@"
exit 0
