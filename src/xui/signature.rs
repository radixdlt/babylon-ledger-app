use crate::xui::titled_message;

/// ROLA y pre-auth ya confirman en su propia revisión (fase 3); solo queda SignTx.
#[repr(u8)]
pub enum SignType {
    TX,
}

pub fn ask_user(sign_type: SignType) -> bool {
    match sign_type {
        SignType::TX => titled_message::finish("Sign transaction"),
    }
}
