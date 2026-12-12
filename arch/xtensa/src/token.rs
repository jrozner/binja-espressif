//! Instruction text, in GNU objdump syntax.

use binaryninja::disassembly::{InstructionTextToken, InstructionTextTokenKind as K};
use xtensa_isa::{Instruction, Operand};

/// Mnemonics are padded to this width so operands line up.
const MNEMONIC_WIDTH: usize = 12;

pub fn tokens(insn: &Instruction) -> Vec<InstructionTextToken> {
    let mnemonic = insn.mnemonic().to_string();
    let operands = insn.text_operands();
    let mut out = Vec::with_capacity(2 + operands.len() * 2);
    let pad = MNEMONIC_WIDTH.saturating_sub(mnemonic.len()).max(1);
    out.push(InstructionTextToken::new(mnemonic, K::Instruction));
    if operands.is_empty() {
        return out;
    }
    out.push(InstructionTextToken::new(" ".repeat(pad), K::Text));
    for (i, op) in operands.iter().enumerate() {
        if i != 0 {
            out.push(InstructionTextToken::new(", ", K::OperandSeparator));
        }
        out.push(operand_token(op));
    }
    out
}

fn operand_token(op: &Operand) -> InstructionTextToken {
    let text = op.to_string();
    match *op {
        Operand::Imm(v) => InstructionTextToken::new(text, imm_kind(v)),
        Operand::Target(a) => InstructionTextToken::new(
            text,
            K::CodeRelativeAddress {
                value: a as u64,
                size: Some(4),
                operand: None,
            },
        ),
        Operand::Literal(a) => InstructionTextToken::new(
            text,
            K::PossibleAddress {
                value: a as u64,
                size: Some(4),
                operand: None,
            },
        ),
        _ => InstructionTextToken::new(text, K::Register),
    }
}

/// An immediate's token kind: a 32-bit value, the immediate as scaled and
/// extended, so a constant search finds it. The core matches a token's value
/// cut to its size, and a token with no size matches only 0. A negative
/// immediate matches its 32-bit pattern (-16 as 0xfffffff0).
fn imm_kind(v: i32) -> K {
    K::Integer {
        value: v as i64 as u64,
        size: Some(4),
        operand: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immediates_are_sized() {
        for (v, want) in [(205, 205), (-16, (-16i64) as u64), (0, 0)] {
            match imm_kind(v) {
                K::Integer { value, size, .. } => {
                    assert_eq!((value, size), (want, Some(4)), "Imm({v})");
                }
                kind => panic!("Imm({v}) is {kind:?}"),
            }
        }
    }
}
