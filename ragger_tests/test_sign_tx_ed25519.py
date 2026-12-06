from pathlib import Path
from ragger.bip import pack_derivation_path
from ragger.error import ExceptionRAPDU
from cryptography.hazmat.primitives.asymmetric import ed25519

from navigation import review_and_approve, reject_blind_signing_choice, check_back_home

CLA1 = 0xAA
CLA2 = 0xAC
INS = 0x41

# Respuesta de la app a una TX no desglosable con blind signing desactivado.
BAD_TX_SIGN_HASH_SIGN_STATE = 0x6E38

DATA_PATH = str(Path(__file__).parent.joinpath("data").absolute()) + "/"
ROOT_SCREENSHOT_PATH = Path(__file__).parent.resolve()

def read_file(file):
    with open(DATA_PATH + file, "rb") as f:
        return f.read()


def send_derivation_path(backend, path, navigator):
    # Con NBGL este APDU no enseña ninguna pantalla.
    backend.exchange(cla=CLA1, ins=INS, data=pack_derivation_path(path))


def send_tx_intent(txn, click_count, backend, navigator, firmware, test_name):
    num_chunks = len(txn) // 255 + 1

    for i in range(num_chunks):
        chunk = txn[i * 255:(i + 1) * 255]

        if i != num_chunks - 1:
            cls = 0xAB
            backend.exchange(cla=cls, ins=INS, p1=0, p2=0, data=chunk)
        elif click_count > 0:
            cls = 0xAC
            with backend.exchange_async(cla=cls, ins=INS, p1=0, p2=0, data=chunk) as response:
                review_and_approve(backend, navigator, test_name, "Sign transaction")
        else:
            # call_function: no se puede desglosar y blind signing está desactivado.
            # La app tiene que enseñar el aviso, responder 0x6E38 al rechazar y volver a la home.
            cls = 0xAC
            try:
                with backend.exchange_async(cla=cls, ins=INS, p1=0, p2=0, data=chunk) as response:
                    reject_blind_signing_choice(backend, navigator, test_name)
            except ExceptionRAPDU as e:
                assert e.status == BAD_TX_SIGN_HASH_SIGN_STATE, \
                    f"Se esperaba 0x{BAD_TX_SIGN_HASH_SIGN_STATE:04X}, llegó 0x{e.status:04X}"
            else:
                raise AssertionError(
                    f"Se esperaba 0x{BAD_TX_SIGN_HASH_SIGN_STATE:04X} y la app firmó")
            check_back_home(navigator, test_name)
            return None
    return backend.last_async_response.data


def sign_tx_ed25519(firmware, backend, navigator, click_count, file_name, test_name):
    send_derivation_path(backend, "m/44'/1022'/12'/525'/1460'/0'", navigator)
    txn = read_file(file_name)

    rc = send_tx_intent(txn, click_count, backend, navigator, firmware, test_name)
    if click_count == 0:
        return

    pubkey = ed25519.Ed25519PublicKey.from_public_bytes(bytes(rc[64:96]))
    try:
        pubkey.verify(bytes(rc[0:64]), bytes(rc[96:128]))
    except Exception as e:
        print("Invalid signature ", e)
        raise


def test_sign_tx_ed25519_call_function(firmware, backend, navigator, test_name):
    sign_tx_ed25519(firmware, backend, navigator, 0, "call_function.txn", test_name)


def test_sign_tx_ed25519_simple_transfer(firmware, backend, navigator, test_name):
    sign_tx_ed25519(firmware, backend, navigator, 13, "simple_transfer.txn", test_name)


def test_sign_tx_ed25519_simple_transfer_new_format(firmware, backend, navigator, test_name):
    sign_tx_ed25519(firmware, backend, navigator, 10, "simple_transfer_new_format.txn", test_name)


def test_sign_tx_ed25519_simple_transfer_nft(firmware, backend, navigator, test_name):
    sign_tx_ed25519(firmware, backend, navigator, 13, "simple_transfer_nft.txn", test_name)


def test_sign_tx_ed25519_simple_transfer_nft_by_id(firmware, backend, navigator, test_name):
    sign_tx_ed25519(firmware, backend, navigator, 13, "simple_transfer_nft_by_id.txn", test_name)


def test_sign_tx_ed25519_simple_transfer_nft_new_format(firmware, backend, navigator, test_name):
    sign_tx_ed25519(firmware, backend, navigator, 13, "simple_transfer_nft_new_format.txn", test_name)


def test_sign_tx_ed25519_simple_transfer_nft_by_id_new_format(firmware, backend, navigator, test_name):
    sign_tx_ed25519(firmware, backend, navigator, 13, "simple_transfer_nft_by_id_new_format.txn", test_name)


def test_sign_tx_ed25519_simple_transfer_with_multiple_locked_fees(firmware, backend, navigator, test_name):
    sign_tx_ed25519(firmware, backend, navigator, 10, "simple_transfer_with_multiple_locked_fees.txn", test_name)
