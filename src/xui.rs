pub mod address;
pub mod auth_details;
pub mod fee;
pub mod hash;
pub mod introductory_screen;
pub mod menu;
pub mod pre_auth_hash_details;
pub mod signature;
pub mod titled_message;
pub mod transfer;

use core::sync::atomic::{AtomicBool, Ordering};

/// Se pone a `true` cuando una pantalla de `xui` sustituye al home. El bucle principal
/// vuelve a enseñar el home después de responder al APDU.
/// (Solo load/store: thumbv6m, el de nanox, no tiene operaciones atómicas de lectura-escritura.)
static SCREEN_CHANGED: AtomicBool = AtomicBool::new(false);

pub fn mark_screen_changed() {
    SCREEN_CHANGED.store(true, Ordering::Relaxed);
}

pub fn take_screen_changed() -> bool {
    let changed = SCREEN_CHANGED.load(Ordering::Relaxed);
    SCREEN_CHANGED.store(false, Ordering::Relaxed);
    changed
}
