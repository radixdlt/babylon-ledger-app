use ledger_device_sdk::nvm::{AtomicStorage, SingleStorage};

/// Número de ajustes. Un byte por ajuste, como exige `NbglHomeAndSettings::nvm_settings`.
pub const SETTINGS_COUNT: usize = 2;

/// Índices en el almacenamiento. El orden es el de las líneas en la pantalla de ajustes.
pub const SETTING_VERBOSE_MODE: usize = 0;
pub const SETTING_BLIND_SIGNING: usize = 1;

// 0 = desactivado, distinto de 0 = activado (NBGL escribe OFF_STATE/ON_STATE).
// Valor inicial: los dos desactivados. Es el mismo valor por defecto que el formato
// anterior (u32 con bits invertidos, 3 = los dos desactivados).
ledger_device_sdk::nvm_data! {
    static mut SETTINGS: AtomicStorage<[u8; SETTINGS_COUNT]> = AtomicStorage::new(&[0u8; SETTINGS_COUNT]);
}

pub struct Settings {
    pub verbose_mode: bool,
    pub blind_signing: bool,
}

impl Settings {
    pub fn get() -> Self {
        let data = &raw const SETTINGS;
        // SAFETY: app de un solo hilo; solo se lee.
        let values = unsafe { *(*data).get_ref().get_ref() };

        Settings {
            verbose_mode: values[SETTING_VERBOSE_MODE] != 0,
            blind_signing: values[SETTING_BLIND_SIGNING] != 0,
        }
    }

    /// Almacenamiento para `NbglHomeAndSettings::nvm_settings`.
    ///
    /// # Safety
    /// Solo una referencia mutable a la vez: se llama una vez, al crear el menú principal.
    pub unsafe fn storage() -> &'static mut AtomicStorage<[u8; SETTINGS_COUNT]> {
        let data = &raw mut SETTINGS;
        unsafe { (*data).get_mut() }
    }

    /// Respuesta de GetAppSettings: [verbose, blind_signing], 0x00/0x01. Sin cambios.
    pub fn as_bytes(&self) -> [u8; 2] {
        [self.verbose_mode as u8, self.blind_signing as u8]
    }
}
