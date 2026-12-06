#![feature(generic_const_exprs)]
#![allow(incomplete_features)]
#![no_std]
#![no_main]
#![feature(result_option_inspect)]
#![feature(asm_const)]
#![feature(cfg_version)]
#![feature(const_mut_refs)]
#![feature(core_intrinsics)]

use handler::dispatcher;

use crate::app_error::AppError;
use crate::io::{Comm, Event, UxEvent};
use crate::ledger_display_io::LedgerTTY;
use crate::sign::tx_state::TxState;
use ledger_device_sdk::nbgl::PageIndex;

mod app_error;
mod command;
mod command_class;
mod crypto;
mod handler;
mod io;
mod ledger_display_io;
mod settings;
mod sign;
mod utilities;
mod xui;

ledger_device_sdk::set_panic!(ledger_device_sdk::exiting_panic);

#[no_mangle]
extern "C" fn sample_main() {
    let mut comm = Comm::new();
    let mut state = TxState::new(LedgerTTY::new_tty());
    let mut home = xui::menu::main_menu::create();

    core::intrinsics::black_box(&mut comm);

    home.show_and_return();

    loop {
        let event = comm.next_event();

        match event {
            Event::Command(ins) => {
                // Prevent excessive optimization which causes stack overflow
                core::intrinsics::black_box(ins);

                UxEvent::wakeup();
                // Prevent excessive optimization which causes stack overflow
                match core::intrinsics::black_box(dispatcher::dispatcher(
                    &mut comm, ins, &mut state,
                )) {
                    Ok(()) => comm.reply_ok(),
                    Err(app_error) => comm.reply(app_error),
                };

                // Prevent excessive optimization which causes stack overflow
                core::intrinsics::black_box(ins);

                // Si el comando enseñó alguna pantalla (review, dirección...), volver al home.
                if xui::take_screen_changed() {
                    if xui::take_go_to_settings() {
                        // Aviso de blind signing desactivado → "Go to settings".
                        home.set_start_page(PageIndex::Settings(0));
                        home.show_and_return();
                        home.set_start_page(PageIndex::Home);
                    } else {
                        home.show_and_return();
                    }
                }


            }
            Event::Ticker => {
                if UxEvent::enter_screen_lock(&mut comm) {
                    home.show_and_return();
                }
            }
            // Botones (Nano) y toques (Stax/Flex/Apex P): el SDK ya se los pasa a NBGL.
            _ => {}
        }
    }
}
