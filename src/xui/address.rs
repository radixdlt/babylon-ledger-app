use crate::ui::single_message::SingleMessage;
use crate::xui::titled_message;

#[cfg(not(ledger_device = "stax"))]
pub fn display(message: &[u8]) {
    titled_message::display(b"Address:", message);
    SingleMessage::with_bold("\nDone\n").show_and_wait_both_click();
}

#[cfg(ledger_device = "stax")]
pub fn display(message: &[u8]) {}
