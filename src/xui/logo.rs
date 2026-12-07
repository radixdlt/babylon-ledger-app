//! Icono de la app para la home y las revisiones NBGL.
//!
//! Táctiles: generados con LedgerHQ/embedded-application-tools (icons/resize_icon.sh) desde
//! icons/source/radix_mark.png (marca de Radix_Logo_black_white.svg del brand pack oficial).
//! Nano: el icono original de Radix (14×14, 1 bit), el mismo del dashboard.
use ledger_device_sdk::include_gif;
use ledger_device_sdk::nbgl::NbglGlyph;

#[cfg(any(ledger_device = "nanox", ledger_device = "nanosplus"))]
pub const LOGO: NbglGlyph =
    NbglGlyph::from_include(include_gif!("icons/nanox_app_radix.gif", NBGL));
#[cfg(any(ledger_device = "stax", ledger_device = "flex"))]
pub const LOGO: NbglGlyph = NbglGlyph::from_include(include_gif!("glyphs/radix_64px.png", NBGL));
#[cfg(ledger_device = "apex_p")]
pub const LOGO: NbglGlyph = NbglGlyph::from_include(include_gif!("glyphs/radix_48px.png", NBGL));
