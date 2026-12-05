import tomllib
from pathlib import Path

CLA = 0xAA
INS = 0x10

def _cargo_version() -> bytes:
    cargo = Path(__file__).resolve().parent.parent / "Cargo.toml"
    v = tomllib.loads(cargo.read_text())["package"]["version"]
    return bytes(int(x) for x in v.split("."))

def test_get_version(backend):
    assert backend.exchange(cla=CLA, ins=INS).data == _cargo_version()
