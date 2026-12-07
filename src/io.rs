//! Capa de IO de la app Radix sobre `ledger_device_sdk::io::Comm` (io_legacy, SDK 1.47.x).
//!
//! Sustituye a la copia propia del IO del SDK antiguo (usaba ble/ccid/seph::handle_* y
//! G_io_app, que ya no existen). Mantiene la MISMA API pública que el resto de la app usa
//! (`crate::io::{Comm, Event, UxEvent, Reply, StatusWords, ApduHeader}`), para que los
//! ~30 archivos que la importan no cambien.
//!
//! Compatibilidad de protocolo (lo que el host/wallet ve) que se conserva a propósito:
//! - Status words propios de la app (UserCancelled = 0x6E04, no el 0x6985 del SDK).
//! - INS desconocido -> 0x6E01 (BadIns): requiere el cambio en command.rs (ver notas).
//! - CLA libre (0xAA/0xAB/0xAC los valida CommandClass): NO se usa `set_expected_cla`.

use core::ops::{Deref, DerefMut};

use ledger_device_sdk::uxapp::UxEvent as SdkUxEvent;
use ledger_device_sdk::sys::{BOLOS_UX_CONTINUE, BOLOS_UX_IGNORE, BOLOS_UX_OK};

pub use ledger_device_sdk::io::{ApduHeader, Event, Reply};

use crate::app_error::AppError;
use crate::command::Command;

/// Status words de la app. Se mantienen los valores originales: difieren del SDK
/// (p.ej. UserCancelled 0x6E04 aquí, 0x6985 en el SDK) y el host depende de ellos.
#[derive(Copy, Clone)]
#[repr(u16)]
pub enum StatusWords {
    Ok = 0x9000,
    NothingReceived = 0x6982,
    BadCla = 0x6e00,
    BadIns = 0x6e01,
    BadP1P2 = 0x6e02,
    BadLen = 0x6e03,
    UserCancelled = 0x6e04,
    Unknown = 0x6d00,
    Panic = 0xe000,
    DeviceLocked = 0x5515,
}

impl From<StatusWords> for Reply {
    fn from(sw: StatusWords) -> Reply {
        Reply(sw as u16)
    }
}

const WORK_BUFFER_LEN: usize = 128;

// NBGL guarda un puntero al `Comm` del SDK para recibir APDUs mientras enseña una
// pantalla, así que tiene que vivir en memoria estática y no moverse.
ledger_device_sdk::define_comm!(SDK_COMM);

/// `Comm` del SDK + el `work_buffer` que usa la app para firmas (ed25519/secp256k1).
/// Deref/DerefMut exponen `append`, `get_data`, `reply`, `reply_ok`,
/// `get_apdu_metadata`, `next_event` y el campo `rx` del SDK sin reescribirlos.
pub struct Comm {
    inner: &'static mut ledger_device_sdk::io::Comm,
    pub work_buffer: [u8; WORK_BUFFER_LEN],
}

impl Comm {
    /// Crea el `Comm` estático del SDK y lo registra en NBGL.
    /// Solo se puede llamar una vez (el SDK hace panic en la segunda).
    pub fn new() -> Self {
        Self {
            inner: ledger_device_sdk::nbgl::init_static_comm(&SDK_COMM),
            work_buffer: [0u8; WORK_BUFFER_LEN],
        }
    }

    pub fn append_work_buffer(&mut self, len: usize) {
        let Self { inner, work_buffer } = self;
        inner.append(&work_buffer[..len]);
    }

    pub fn append_work_buffer_from_to(&mut self, start_idx: usize, end_idx: usize) {
        let Self { inner, work_buffer } = self;
        inner.append(&work_buffer[start_idx..end_idx]);
    }

    fn sdk(&mut self) -> &mut ledger_device_sdk::io::Comm {
        &mut *self.inner
    }
}

impl Deref for Comm {
    type Target = ledger_device_sdk::io::Comm;
    fn deref(&self) -> &Self::Target {
        &*self.inner
    }
}

impl DerefMut for Comm {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut *self.inner
    }
}

//--------------------------------------------------------------
// Salvapantallas / bloqueo por PIN
//--------------------------------------------------------------

/// Misma API que la versión anterior de la app (wakeup / enter_screen_lock),
/// implementada con `ledger_device_sdk::uxapp::UxEvent`.
pub enum UxEvent {}

impl UxEvent {
    pub fn wakeup() {
        if SdkUxEvent::Event.request() == BOLOS_UX_OK {
            SdkUxEvent::WakeUp.request();
        }
    }

    /// Devuelve `true` si el dispositivo estaba bloqueado (y ya se ha desbloqueado).
    /// Mientras está bloqueado, cualquier APDU recibido se responde con NothingReceived,
    /// como hacía la versión anterior.
    pub fn enter_screen_lock(comm: &mut Comm) -> bool {
        if SdkUxEvent::Event.request() == BOLOS_UX_OK {
            return false;
        }
        loop {
            let (ret, event) = SdkUxEvent::block_and_get_event::<Command>(comm.sdk());
            if let Some(Event::Command(_)) = event {
                comm.reply(AppError::NothingReceived);
                continue;
            }
            if ret != BOLOS_UX_IGNORE && ret != BOLOS_UX_CONTINUE {
                return true;
            }
        }
    }
}
