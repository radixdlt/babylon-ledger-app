use crate::sign::instruction_processor::InstructionProcessor;
use sbor::print::tx_summary_detector::TransferDetails;

// TODO(nbgl fase 4): resumen de transferencia (From, To, Resource, Amount, Fee).
pub fn display<T: Copy>(_details: &TransferDetails, _processor: &mut InstructionProcessor<T>) {}
