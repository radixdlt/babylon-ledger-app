use crate::xui::titled_message;

#[cfg(not(ledger_device = "stax"))]
pub fn display(message_hex: &[u8]) {
    titled_message::display(b"Pre-auth Hash:", message_hex);
}

#[cfg(ledger_device = "stax")]
pub fn display(message_hex: &[u8]) {}
