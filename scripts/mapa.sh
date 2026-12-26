#!/usr/bin/env bash
# Mapa barato do projeto (use ANTES de abrir arquivos). ./scripts/mapa.sh = linhas por arquivo; ./scripts/mapa.sh <crate|arquivo> = API pública com arquivo:linha.
cd "$(dirname "$0")/.."
if [ -z "${1:-}" ]; then find crates bins tools -name '*.rs' -not -path '*/target/*' | xargs wc -l | sort -k2 | awk '{printf "%5d %s\n",$1,$2}'; exit; fi
grep -rnHE '^\s*pub (fn|struct|enum|trait|const|mod|type|static)|^\s*(impl|fn main|#\[test\] fn)' $(find crates bins tools -path "*$1*" -name '*.rs' -not -path '*/target/*') | cut -c1-120
