#!/usr/bin/env bash
# Compila e abre o openDJ gravando o log em logs/ dentro do repositório
# (logs/opendj.log, com a hora de cada linha; as 5 sessões anteriores ficam
# como opendj.1.log … opendj.5.log). Tudo continua aparecendo no terminal.
#
# Usa o perfil `fast` (ver CONTRIBUTING.md): roda liso como o release e
# recompila rápido. Um `cargo run` simples roda devagar demais para avaliar
# a interface ou as ondas.
# Uso: scripts/rodar-com-log.sh            (perfil fast)
#      scripts/rodar-com-log.sh --release  (o que vai para os usuários)
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p logs
export OPENDJ_LOG_DIR="$PWD/logs"
echo "Log em: $OPENDJ_LOG_DIR/opendj.log"
if [ "${1:-}" = "--release" ]; then
  exec cargo run --release --bin opendj
fi
exec cargo run --profile fast --bin opendj "$@"
