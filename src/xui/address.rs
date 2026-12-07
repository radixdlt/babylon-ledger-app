use crate::xui::logo::LOGO;
use ledger_device_sdk::nbgl::{NbglAddressReview, NbglReviewStatus, StatusType};

/// Muestra la dirección para que el usuario la compare con la de la wallet.
/// Devuelve true si el usuario confirma y false si rechaza.
pub fn display(message: &[u8]) -> bool {
    // La dirección bech32 es ASCII; si no fuera UTF-8 válido, no se muestra y se rechaza.
    let Ok(address) = core::str::from_utf8(message) else {
        return false;
    };

    let approved = NbglAddressReview::new().glyph(&LOGO)
        .review_title("Verify Radix address")
        .show(address);

    // Pantalla de estado: dirección verificada o verificación cancelada.
    NbglReviewStatus::new()
        .status_type(StatusType::Address)
        .show(approved);

    // La revisión ha sustituido a la home: main.rs tiene que volver a pintarla.
    crate::xui::mark_screen_changed();

    approved
}
