CLA = 0xAA
INS = 0x11
from ledgered.devices import DeviceType

# Orden de la gama, de menor a mayor (src/utilities/version.rs).
MODEL = {
    DeviceType.NANOSP: "01",
    DeviceType.NANOX: "02",
    DeviceType.FLEX: "03",
    DeviceType.STAX: "04",
    DeviceType.APEX_P: "05",
}


def test_get_device_model(backend):
    assert backend.exchange(cla=CLA, ins=INS).data.hex() == MODEL[backend.device.type]
