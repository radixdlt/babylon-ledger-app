use sbor::utilities::conversion::bytes_to_number;

// GetDeviceModel. Orden de la gama, de menor a mayor. 0 = Nano S (ya no soportado,
// reservado: hay perfiles de wallet antiguos que lo usan).
#[cfg(ledger_device = "nanosplus")]
pub const MODEL_DATA: [u8; 1] = [1];

#[cfg(ledger_device = "nanox")]
pub const MODEL_DATA: [u8; 1] = [2];

#[cfg(ledger_device = "flex")]
pub const MODEL_DATA: [u8; 1] = [3];

#[cfg(ledger_device = "stax")]
pub const MODEL_DATA: [u8; 1] = [4];

#[cfg(ledger_device = "apex_p")]
pub const MODEL_DATA: [u8; 1] = [5];

const VERSION_MAJOR: &[u8] = env!("CARGO_PKG_VERSION_MAJOR").as_bytes();
const VERSION_MINOR: &[u8] = env!("CARGO_PKG_VERSION_MINOR").as_bytes();
const VERSION_PATCH: &[u8] = env!("CARGO_PKG_VERSION_PATCH").as_bytes();

pub const VERSION_DATA: [u8; 3] = [
    bytes_to_number(VERSION_MAJOR),
    bytes_to_number(VERSION_MINOR),
    bytes_to_number(VERSION_PATCH),
];
