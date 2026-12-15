#!/bin/sh
# Guarda o estado atual da edição SMAYKDJ antes de qualquer atualização,
# para poder voltar a ele depois.
#
#   ./scripts/salvar-versao.sh            # nome com a data e hora
#   ./scripts/salvar-versao.sh meu-nome   # nome escolhido
#
# Para voltar a uma versão guardada:
#   git tag -l 'smaykdj-*'                 # lista as versões guardadas
#   git checkout -b voltar smaykdj-<nome>  # abre uma branch nela
set -e
cd "$(dirname "$0")/.."
if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
    echo "Há mudanças sem commit; faça o commit antes de guardar a versão." >&2
    exit 1
fi
nome="smaykdj-${1:-$(date +%Y-%m-%d-%H%M)}"
git tag -a "$nome" -m "Edição SMAYKDJ guardada em $(date '+%d/%m/%Y %H:%M')"
echo "Versão guardada: $nome ($(git log -1 --format='%h %s'))"
echo "Para enviar ao GitHub: git push smaykdj $nome"
