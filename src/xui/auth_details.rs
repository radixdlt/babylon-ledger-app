use crate::xui::logo::LOGO;
use ledger_device_sdk::nbgl::{
    Field, NbglReview, NbglReviewStatus, StatusType, TransactionType,
};

/// Revisión ROLA: origin, dirección de la dApp y nonce. Devuelve true si el usuario firma.
pub fn display(address: &[u8], origin: &[u8], nonce_hex: &[u8]) -> bool {
    // Si algún campo no es UTF-8 válido no se puede mostrar: no se firma.
    let (Ok(address), Ok(origin), Ok(nonce)) = (
        core::str::from_utf8(address),
        core::str::from_utf8(origin),
        core::str::from_utf8(nonce_hex),
    ) else {
        return false;
    };

    let fields = [
        Field { name: "Origin", value: origin },
        Field { name: "dApp Address", value: address },
        Field { name: "Nonce", value: nonce },
    ];

    let approved = NbglReview::new().glyph(&LOGO)
        .tx_type(TransactionType::Message)
        .titles("Review ownership proof", "", "Sign ownership proof")
        .show(&fields);

    NbglReviewStatus::new()
        .status_type(StatusType::Message)
        .show(approved);

    crate::xui::mark_screen_changed();

    approved
}
