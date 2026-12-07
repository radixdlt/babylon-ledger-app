use ledger_device_sdk::nbgl::NbglChoice;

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
