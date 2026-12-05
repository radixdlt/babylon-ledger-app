#[repr(u8)]
pub enum SignType {
    TX,
    Proof,
    PreAuthHash,
}

// TODO(nbgl fases 3-4): confirmación final del review. Mientras tanto rechaza siempre.
pub fn ask_user(_sign_type: SignType) -> bool {
    false
}
