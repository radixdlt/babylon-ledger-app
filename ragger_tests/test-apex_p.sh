mkdir -p ../build/apex_p/bin/
cp ../target/apex_p/release/babylon-ledger-app ../build/apex_p/bin/app.elf
pytest -v --tb=short --device apex_p "$@"
