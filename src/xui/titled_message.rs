//! Revisión de transacciones (SignTx) en streaming.
//!
//! Toda la salida de SignTx pasa por aquí: las instrucciones (verbose, vía LedgerTTY),
//! la comisión, la transferencia y el hash. La revisión se abre con el primer campo
//! (start diferido): en modo resumen así ya se sabe si va con aviso de blind signing.
//!
//! `display` se llama desde sbor por un puntero que no devuelve nada, así que el rechazo
//! se guarda en REJECTED y tx_state lo consulta después de cada paquete.
use crate::xui::logo::LOGO;

use core::sync::atomic::{AtomicBool, Ordering};
use ledger_device_sdk::nbgl::{
    Field, NbglReviewStatus, NbglStreamingReview, StatusType, TransactionType,
};

static STARTED: AtomicBool = AtomicBool::new(false);
static REJECTED: AtomicBool = AtomicBool::new(false);
static BLIND: AtomicBool = AtomicBool::new(false);

const REVIEW_TITLE: &str = "Review transaction";

/// La configuración solo la usa `start`; `next` y `finish` no leen nada del objeto.
fn review() -> NbglStreamingReview {
    let review = NbglStreamingReview::new().glyph(&LOGO).tx_type(TransactionType::Transaction);
    if BLIND.load(Ordering::Relaxed) {
        review.blind()
    } else {
        review
    }
}

/// Marca el rechazo y enseña la pantalla de estado una sola vez.
fn reject() {
    REJECTED.store(true, Ordering::Relaxed);
    NbglReviewStatus::new()
        .status_type(StatusType::Transaction)
        .show(false);
    crate::xui::mark_screen_changed();
}

/// Abre la revisión si aún no está abierta. Devuelve false si ya hay rechazo.
fn ensure_started() -> bool {
    if REJECTED.load(Ordering::Relaxed) {
        return false;
    }
    if !STARTED.load(Ordering::Relaxed) {
        STARTED.store(true, Ordering::Relaxed);
        // No se marca screen_changed aquí: en verbose la revisión dura varios APDU y
        // main.rs pintaría la home encima entre paquetes (en táctil, finish acaba leyendo
        // un contexto machacado). Se marca al terminar: finish, reject o reset.

        if !review().start(REVIEW_TITLE, None) {
            reject();
            return false;
        }
    }
    true
}

/// La siguiente transacción (hash) va con aviso de blind signing. Antes del primer campo.
pub fn set_blind() {
    BLIND.store(true, Ordering::Relaxed);
}

pub fn is_rejected() -> bool {
    REJECTED.load(Ordering::Relaxed)
}

/// Limpia el estado. Lo llama TxState::reset (inicio y fin de cada operación).
/// Si la revisión seguía abierta (la TX abortó con un error a mitad), hay que volver a la home.
pub fn reset() {
    if STARTED.load(Ordering::Relaxed) {
        crate::xui::mark_screen_changed();
    }
    STARTED.store(false, Ordering::Relaxed);
    REJECTED.store(false, Ordering::Relaxed);
    BLIND.store(false, Ordering::Relaxed);
}


/// Añade un campo "título: valor" a la revisión.
pub fn display(title: &[u8], message: &[u8]) {
    if !ensure_started() {
        return;
    }

    // Lo que no se puede mostrar no se firma.
    let (Ok(title), Ok(value)) = (core::str::from_utf8(title), core::str::from_utf8(message))
    else {
        reject();
        return;
    };
    // Los títulos de BAGL acaban en ':'; en NBGL el nombre del campo va sin él.
    let name = title.trim_end().trim_end_matches(':');
    // `next` siempre entrega a C un skip callback, y en Nano aparece entonces
    // "press both to skip", que vuelve como Skipped: el usuario creería saltar un texto
    // largo y rechazaría la transacción. `continue_review` no lo entrega: sin pantalla de skip.
    #[allow(deprecated)]
    let approved = review().continue_review(&[Field { name, value }]);
    if !approved {
        reject();
    }

}

/// Última pantalla: firmar o rechazar. Enseña el estado y devuelve la respuesta.
pub fn finish(finish_title: &str) -> bool {
    // Una TX sin campos mostrables llega aquí sin start: se abre ahora.
    if !ensure_started() {
        return false;
    }

    if review().finish(finish_title) {
        NbglReviewStatus::new()
            .status_type(StatusType::Transaction)
            .show(true);
        crate::xui::mark_screen_changed();
        true
    } else {
        reject();
        false
    }
}
