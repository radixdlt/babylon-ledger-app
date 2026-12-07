use crate::xui::logo::LOGO;
use ledger_device_sdk::nbgl::{
    Field, NbglReview, NbglReviewStatus, StatusType, TransactionType,
};

/// Revisión de pre-autorización: solo se ve el hash, por eso va con aviso de blind signing.
/// Devuelve true si el usuario firma.
pub fn display(message_hex: &[u8]) -> bool {
    let Ok(hash) = core::str::from_utf8(message_hex) else {
        return false;
    };

    let fields = [Field { name: "Pre-auth Hash", value: hash }];

    let approved = NbglReview::new().glyph(&LOGO)
        .tx_type(TransactionType::Operation)
        .blind()
        .titles("Review pre-authorization", "", "Sign pre-authorization")
        .show(&fields);

    NbglReviewStatus::new()
        .status_type(StatusType::Operation)
        .show(approved);

    crate::xui::mark_screen_changed();

    approved
}

