pub mod main_menu {
    use crate::settings::{Settings, SETTINGS_COUNT};
    use crate::xui::logo::LOGO;
    use ledger_device_sdk::nbgl::NbglHomeAndSettings;

    /// Mismo orden que los índices de `crate::settings`.
    /// En Nano, NBGL descarta la descripción y el estado si la descripción ocupa más de 2 líneas
    /// (nbgl_layoutAddSwitch en nbgl_layout_nanos.c).
    #[cfg(any(ledger_device = "nanox", ledger_device = "nanosplus"))]
    const SETTINGS_STRINGS: [[&str; 2]; SETTINGS_COUNT] = [
        ["Verbose mode", "Show every instruction"],
        ["Blind signing", "Allow hash-only signing"],
    ];
    #[cfg(not(any(ledger_device = "nanox", ledger_device = "nanosplus")))]
    const SETTINGS_STRINGS: [[&str; 2]; SETTINGS_COUNT] = [
        [
            "Verbose mode",
            "Show every instruction of the transaction.",
        ],
        [
            "Blind signing",
            "Allow signing transactions and pre-authorizations shown only as a hash.",
        ],
    ];
    
    pub fn create() -> NbglHomeAndSettings {
        NbglHomeAndSettings::new()
            .glyph(&LOGO)
            .app_name(env!("CARGO_PKG_DESCRIPTION"))
            .info_list(&[
                ("Version", env!("CARGO_PKG_VERSION")),
                ("Developer", "RDX Works Ltd."),
            ])
            // SAFETY: única referencia mutable al almacenamiento de ajustes; el resto de la app
            // solo lo lee con `Settings::get()`.
            .nvm_settings(unsafe { Settings::storage() }, &SETTINGS_STRINGS)
    }
}
