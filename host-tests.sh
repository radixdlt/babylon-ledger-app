#!/usr/bin/env bash
# Tests unitarios en el host. .cargo/config.toml (build-std) es solo para el dispositivo:
# lo apartamos mientras corren los tests, igual que hace el CI con `rm -rf .cargo`.
set -u
cd "$(dirname "$0")"
mv .cargo .cargo.off
trap 'mv .cargo.off .cargo' EXIT
rc=0
for c in sbor simple-bigint; do
  echo "== $c"
  (cd "$c" && cargo test 2>&1 | grep -E '^test result|Running|FAILED|panicked') || rc=1
  
done
exit $rc
