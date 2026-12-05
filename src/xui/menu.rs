pub mod main_menu {
    use crate::settings::{Settings, SETTINGS_COUNT};
    use ledger_device_sdk::include_gif;
    use ledger_device_sdk::nbgl::{NbglGlyph, NbglHomeAndSettings};

    #[cfg(any(ledger_device = "nanox", ledger_device = "nanosplus"))]
    const LOGO: NbglGlyph =
        NbglGlyph::from_include(include_gif!("glyphs/home_nano_radix.png", NBGL));
    #[cfg(any(ledger_device = "stax", ledger_device = "flex"))]
    const LOGO: NbglGlyph =
        NbglGlyph::from_include(include_gif!("glyphs/home_radix_64x64.gif", NBGL));
    #[cfg(ledger_device = "apex_p")]
    const LOGO: NbglGlyph =
        NbglGlyph::from_include(include_gif!("glyphs/home_radix_48x48.png", NBGL));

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
