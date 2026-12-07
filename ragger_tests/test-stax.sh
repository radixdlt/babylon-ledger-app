mkdir -p ../build/stax/bin/
cp ../target/stax/release/babylon-ledger-app ../build/stax/bin/app.elf
pytest -v --tb=short --device stax "$@"
