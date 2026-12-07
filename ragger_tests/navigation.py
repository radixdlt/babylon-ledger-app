"""Navegación NBGL común a todos los tests (Nano y táctiles).

Textos y coordenadas leídos en Speculos (/events) el 2026-12-06.
"""
from pathlib import Path

from ledgered.devices import DeviceType
from ragger.navigator import NavIns, NavInsID

ROOT_SCREENSHOT_PATH = Path(__file__).parent.resolve()

# Centro de la fila "Blind signing" en la página de ajustes (toda la fila es táctil).
BLIND_SIGNING_ROW = {
    DeviceType.STAX: (99, 307),
    DeviceType.FLEX: (119, 318),
    DeviceType.APEX_P: (74, 214),
}


def is_nano(backend) -> bool:
    return backend.device.type in (DeviceType.NANOSP, DeviceType.NANOX)


def enable_blind_signing(backend, navigator):
    """Desde la home: activa Blind signing y sale de los ajustes."""
    if is_nano(backend):
        for text in ("App settings", "Blind signing", "Back"):
            navigator.navigate_until_text(NavInsID.RIGHT_CLICK, [NavInsID.BOTH_CLICK], text,
                                          screen_change_before_first_instruction=False)
    else:
        navigator.navigate([NavInsID.USE_CASE_HOME_SETTINGS,
                            NavIns(NavInsID.TOUCH, BLIND_SIGNING_ROW[backend.device.type]),
                            NavInsID.USE_CASE_SETTINGS_SINGLE_PAGE_EXIT],
                           screen_change_before_first_instruction=False)


def review_and_approve(backend, navigator, test_name, nano_text, snap_start_idx=0,
                       screen_change_before_first_instruction=True):
    """Revisión de firma (ROLA, pre-auth, SignTx) hasta el final, y firmar."""
    if is_nano(backend):
        navigator.navigate_until_text_and_compare(
            NavInsID.RIGHT_CLICK, [NavInsID.BOTH_CLICK], nano_text,
            ROOT_SCREENSHOT_PATH, test_name, snap_start_idx=snap_start_idx,
            screen_change_before_first_instruction=screen_change_before_first_instruction)
    else:
        navigator.navigate_until_text_and_compare(
            NavInsID.USE_CASE_REVIEW_TAP,
            [NavInsID.USE_CASE_REVIEW_CONFIRM, NavInsID.USE_CASE_STATUS_DISMISS],
            "Hold to sign", ROOT_SCREENSHOT_PATH, test_name, snap_start_idx=snap_start_idx,
            screen_change_before_first_instruction=screen_change_before_first_instruction)


def accept_blind_signing_warning(backend, navigator):
    """Advertencia "Blind signing ahead": Nano, los dos botones; táctil, "Continue anyway"."""
    if is_nano(backend):
        navigator.navigate([NavInsID.BOTH_CLICK])
    else:
        navigator.navigate([NavInsID.USE_CASE_CHOICE_REJECT])


def confirm_address(backend, navigator, test_name):
    """Revisión de dirección hasta "Confirm", y confirmar."""
    if is_nano(backend):
        navigator.navigate_until_text_and_compare(
            NavInsID.RIGHT_CLICK, [NavInsID.BOTH_CLICK], "Confirm",
            ROOT_SCREENSHOT_PATH, test_name)
    else:
        navigator.navigate_until_text_and_compare(
            NavInsID.USE_CASE_REVIEW_TAP,
            [NavInsID.USE_CASE_ADDRESS_CONFIRMATION_CONFIRM, NavInsID.USE_CASE_STATUS_DISMISS],
            "Confirm", ROOT_SCREENSHOT_PATH, test_name)


def reject_blind_signing_choice(backend, navigator, test_name):
    """Aviso de blind signing desactivado: fotografía el aviso y pulsa "Reject transaction".

    No espera al cambio de pantalla tras pulsar: la app responde 0x6E38 en ese momento y ragger
    cortaría la navegación con ese error (así fue como un botón equivocado pasaba el test).
    Lo que pasa después se comprueba fuera del APDU con check_back_home().
    """
    if is_nano(backend):
        navigator.navigate_until_text_and_compare(
            NavInsID.RIGHT_CLICK, [NavInsID.BOTH_CLICK], "Reject transaction",
            ROOT_SCREENSHOT_PATH, test_name, screen_change_after_last_instruction=False)
    else:
        navigator.navigate_and_compare(
            ROOT_SCREENSHOT_PATH, test_name, [NavInsID.USE_CASE_CHOICE_REJECT],
            screen_change_after_last_instruction=False)


def check_back_home(navigator, test_name):
    """Tras rechazar, el dispositivo tiene que estar en la home (no en ajustes).

    Falla si no llega a la home, y guarda una foto de la pantalla final en <test_name>_after.
    """
    navigator.navigate([NavInsID.WAIT_FOR_HOME_SCREEN],
                       screen_change_before_first_instruction=False,
                       screen_change_after_last_instruction=False)
    navigator.navigate_and_compare(ROOT_SCREENSHOT_PATH, f"{test_name}_after", [],
                                   screen_change_before_first_instruction=False)
