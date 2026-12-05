use crate::sign::instruction_processor::InstructionProcessor;
use sbor::digest::digest::Digest;
use sbor::math::Decimal;

// TODO(nbgl fase 4): review con "TX Hash" (+ fee) y aviso de blind signing.
pub fn display<T: Copy>(
    _digest: &Digest,
    _fee: &Option<Decimal>,
    _processor: &mut InstructionProcessor<T>,
) {
}

// TODO(nbgl fase 4): "Blind signing must be enabled in Settings".
pub fn error() {}
