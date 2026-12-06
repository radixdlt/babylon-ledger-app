use crate::sign::instruction_processor::InstructionProcessor;
use crate::xui::{fee, titled_message};
use ledger_device_sdk::nbgl::NbglChoice;
use sbor::digest::digest::Digest;
use sbor::math::Decimal;

/// Transacción que no se puede desglosar: solo el hash (+ comisión), con aviso de blind signing.
pub fn display<T: Copy>(
    digest: &Digest,
    fee: &Option<Decimal>,
    processor: &mut InstructionProcessor<T>,
) {
    titled_message::set_blind();
    titled_message::display(b"TX Hash:", &digest.as_hex());

    if let Some(fee) = fee {
        fee::display(fee, processor);
    }
}

/// Blind signing desactivado. Se rechaza siempre; el usuario puede ir directo a ajustes.
pub fn error() {
    let go_to_settings = NbglChoice::new().show(
        "This transaction cannot be clear-signed",
        "Enable blind signing in the settings to sign this transaction.",
        "Go to settings",
        "Reject transaction",
    );

    if go_to_settings {
        crate::xui::request_go_to_settings();
    }
    crate::xui::mark_screen_changed();
}
