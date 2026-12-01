#!/usr/bin/env bash
# Atualiza a edição SMAYKDJ do openDJ e abre o app, num comando só:
# traz o que foi enviado ao GitHub, envia para a sua cópia e roda.
#
# Instalação (uma vez):
#   chmod +x ~/dev/opendj/scripts/opendj-atualizar.sh
#   echo 'alias opendj-atualizar="~/dev/opendj/scripts/opendj-atualizar.sh"' >> ~/.zshrc
#   source ~/.zshrc
#
# Uso:
#   opendj-atualizar            # perfil rápido de compilação (dia a dia)
#   opendj-atualizar --release  # versão final, mais otimizada
#
# Variáveis opcionais:
#   OPENDJ_DIR     pasta do projeto (padrão: ~/dev/opendj)
#   OPENDJ_REMOTE  remoto do GitHub (padrão: smaykdj)
#   OPENDJ_BRANCH  branch a trazer (padrão: o branch atual)
set -euo pipefail

DIR="${OPENDJ_DIR:-$HOME/dev/opendj}"
REMOTE="${OPENDJ_REMOTE:-smaykdj}"
cd "$DIR"
BRANCH="${OPENDJ_BRANCH:-$(git rev-parse --abbrev-ref HEAD)}"

echo "▸ Trazendo $REMOTE/$BRANCH…"
git pull --no-edit "$REMOTE" "$BRANCH"

echo "▸ Enviando para a sua cópia no GitHub…"
git push || echo "  (não deu para enviar agora; seguindo assim mesmo)"

PROFILE=(--profile fast)
if [[ "${1:-}" == "--release" ]]; then
  PROFILE=(--release)
fi

echo "▸ Compilando e abrindo o openDJ…"
exec cargo run "${PROFILE[@]}" -p opendj --bin opendj
