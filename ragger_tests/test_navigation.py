from pathlib import Path

from ragger.navigator import NavInsID

from navigation import is_nano

ROOT_SCREENSHOT_PATH = Path(__file__).parent.resolve()


def test_dashboard_navigation(firmware, backend, navigator, test_name):
    if is_nano(backend):
        # Carrusel de la home: "Radix Babylon is ready" → App settings → App info → Quit
        instructions = [NavInsID.RIGHT_CLICK, NavInsID.RIGHT_CLICK, NavInsID.RIGHT_CLICK]
    else:
        # Home → info (versión, developer) → home → ajustes → home
        instructions = [NavInsID.USE_CASE_HOME_INFO, NavInsID.USE_CASE_SETTINGS_SINGLE_PAGE_EXIT,
                        NavInsID.USE_CASE_HOME_SETTINGS, NavInsID.USE_CASE_SETTINGS_SINGLE_PAGE_EXIT]

    navigator.navigate_and_compare(ROOT_SCREENSHOT_PATH, test_name, instructions,
                                   screen_change_before_first_instruction=False)
