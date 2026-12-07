//! Medición de pila — SOLO con la feature `stack_probe` (nunca en builds de release).
//!
//! Layout (link.ld del SDK 1.19): .bss { ...; app_stack_canary (4 B); _stack .. _estack }.
//! La pila crece hacia abajo desde _estack.
//!
//! INS 0xF0 (paint):   pinta [_stack, SP-256) con 0xA5.
//!                      Responde [total u32 BE][pintado u32 BE].
//! INS 0xF1 (measure): busca desde _stack el primer byte != 0xA5.
//!                      Responde [total u32 BE][max_usado u32 BE][libre_min u32 BE].

use core::ptr::{addr_of, read_volatile, write_volatile};

use crate::app_error::AppError;
use crate::io::Comm;

#[allow(non_upper_case_globals)]
extern "C" {
    static _stack: u8;
    static _estack: u8;
}

const PATTERN: u8 = 0xA5;
const MARGIN: usize = 256;

#[inline(always)]
fn sp() -> usize {
    let s: usize;
    unsafe { core::arch::asm!("mov {}, sp", out(reg) s) };
    s
}

fn bounds() -> (usize, usize) {
    unsafe { (addr_of!(_stack) as usize, addr_of!(_estack) as usize) }
}

pub fn handle_paint(comm: &mut Comm) -> Result<(), AppError> {
    let (start, end) = bounds();
    let limit = sp() - MARGIN;
    let mut a = start;
    while a < limit {
        unsafe { write_volatile(a as *mut u8, PATTERN) };
        a += 1;
    }
    comm.append(&((end - start) as u32).to_be_bytes());
    comm.append(&((limit - start) as u32).to_be_bytes());
    Ok(())
}

pub fn handle_measure(comm: &mut Comm) -> Result<(), AppError> {
    let (start, end) = bounds();
    let mut a = start;
    while a < end && unsafe { read_volatile(a as *const u8) } == PATTERN {
        a += 1;
    }
    comm.append(&((end - start) as u32).to_be_bytes());
    comm.append(&((end - a) as u32).to_be_bytes());
    comm.append(&((a - start) as u32).to_be_bytes());
    Ok(())
}
