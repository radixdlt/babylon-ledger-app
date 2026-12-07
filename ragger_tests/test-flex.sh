mkdir -p ../build/flex/bin/
cp ../target/flex/release/babylon-ledger-app ../build/flex/bin/app.elf
pytest -v --tb=short --device flex "$@"
