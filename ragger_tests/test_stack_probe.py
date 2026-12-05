"""Mide la pila de la app Radix en los flujos reales (requiere build con --features stack_probe).

Uso (dentro de ragger_tests/):
    ./test-nanox.sh -k stack_probe -s
El -s es para ver los print() con los resultados.
"""

import pytest
from ragger.error import ExceptionRAPDU

@pytest.fixture(autouse=True)
def _require_stack_probe(backend):
    try:
        backend.exchange(cla=0xAA, ins=0xF0, p1=0, p2=0, data=b"")  # StackPaint
    except ExceptionRAPDU as e:
        if e.status == 0x6E01:
            pytest.skip("app compilada sin --features stack_probe")
        raise


import struct
from pathlib import Path

from ragger.bip import pack_derivation_path
from ragger.navigator import NavInsID

DATA_PATH = Path(__file__).parent / "data"
PATH = "m/44'/1022'/12'/525'/1460'/0'"          # Ed25519 (como test_sign_tx_ed25519.py)
PATH_SECP_PUBKEY = "m/44'/1022'/0'/0/0'"             # como test_get_public_key_secp256k1.py
PATH_SECP_TX = "m/44'/1022'/10'/525'/1238'"          # como test_sign_tx_secp256k1.py
CLA_PROBE = 0xAA
INS_PAINT = 0xF0
INS_MEASURE = 0xF1

# (fichero, nº de RIGHT_CLICK) — mismos valores que test_sign_tx_*.py
TXNS = [
    # call_function.txn se omite: con blind signing desactivado la app responde 0x6E38
    # (BadTxSignHashSignState). Los tests originales lo tratan como fallo esperado (click_count == 0).
    ("simple_transfer.txn", 13),
    ("simple_transfer_new_format.txn", 10),
    ("simple_transfer_nft.txn", 13),
    ("simple_transfer_nft_by_id.txn", 13),
    ("simple_transfer_nft_new_format.txn", 13),
    ("simple_transfer_nft_by_id_new_format.txn", 13),
    ("simple_transfer_with_multiple_locked_fees.txn", 10),
]

RESULTS = []


def paint(backend):
    total, painted = struct.unpack(">II", bytes(backend.exchange(cla=CLA_PROBE, ins=INS_PAINT).data))
    return total


def measure(backend):
    return struct.unpack(">III", bytes(backend.exchange(cla=CLA_PROBE, ins=INS_MEASURE).data))


def record(name, backend):
    total, used, free = measure(backend)
    RESULTS.append((name, total, used, free))
    flag = "  <-- POCO MARGEN" if free < 1024 else ""
    print(f"\n[STACK] {name:<48} total {total:>6} | máx usada {used:>6} | libre mín {free:>6}{flag}")


def sign_tx(backend, navigator, ins, txn, clicks, path):
    with backend.exchange_async(cla=0xAA, ins=ins, data=pack_derivation_path(path)):
        navigator.navigate([NavInsID.RIGHT_CLICK])
    nav = [NavInsID.RIGHT_CLICK] * clicks + [NavInsID.BOTH_CLICK] if clicks > 0 else [NavInsID.RIGHT_CLICK]
    n = len(txn) // 255 + 1
    for i in range(n):
        chunk = txn[i * 255:(i + 1) * 255]
        if i != n - 1:
            backend.exchange(cla=0xAB, ins=ins, data=chunk)
        else:
            with backend.exchange_async(cla=0xAC, ins=ins, data=chunk):
                navigator.navigate(nav)


def test_stack_probe_baseline(backend):
    paint(backend)
    backend.exchange(cla=0xAA, ins=0x10)  # GetAppVersion
    record("baseline GetAppVersion", backend)


def test_stack_probe_get_pubkey(backend):
    paint(backend)
    backend.exchange(cla=0xAA, ins=0x21, data=pack_derivation_path(PATH))
    record("GetPubKeyEd25519", backend)
    paint(backend)
    backend.exchange(cla=0xAA, ins=0x31, data=pack_derivation_path(PATH_SECP_PUBKEY))
    record("GetPubKeySecp256k1", backend)


def test_stack_probe_sign_tx(backend, navigator, firmware):
    for ins, curve, path in ((0x41, "ed25519", PATH), (0x51, "secp256k1", PATH_SECP_TX)):
        for fname, clicks in TXNS:
            txn = (DATA_PATH / fname).read_bytes()
            paint(backend)
            sign_tx(backend, navigator, ins, txn, clicks, path)
            record(f"SignTx {curve} {fname}", backend)


def test_stack_probe_summary():
    if RESULTS:
        worst = max(RESULTS, key=lambda r: r[2])
        print(f"\n[STACK] PEOR CASO: {worst[0]} — máx usada {worst[2]} B, libre mín {worst[3]} B de {worst[1]} B")
