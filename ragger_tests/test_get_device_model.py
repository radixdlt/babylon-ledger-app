CLA = 0xAA
INS = 0x11

# Orden de la gama, de menor a mayor (src/utilities/version.rs).
MODEL = {
    "nanosp": "01",
    "nanox": "02",
    "flex": "03",
    "stax": "04",
    "apex_p": "05",
}


def test_get_device_model(firmware, backend):
    assert backend.exchange(cla=CLA, ins=INS).data.hex() == MODEL[firmware.device]
