//! Arithmetic and logical operations module.
//!
//! Defines the target vocabulary for arithmetic/logical instructions and
//! decodes opcode bytes into them. Decode-time concerns and representation
//! live together here since they're both about "what is this ALU instruction."

use crate::instructions::Instruction;

#[derive(Debug, Copy, Clone)]
pub enum ArithmeticTarget {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
    HLI,
    D8,
}

impl ArithmeticTarget {
    /// Decode an ArithmeticTarget from the lower 3 bits of an opcode
    /// Game Boy opcodes often encode register operands in bits 0-2
    pub fn from_lower_bits(bits: u8) -> Option<Self> {
        match bits & 0x07 {
            0x00 => Some(ArithmeticTarget::B),
            0x01 => Some(ArithmeticTarget::C),
            0x02 => Some(ArithmeticTarget::D),
            0x03 => Some(ArithmeticTarget::E),
            0x04 => Some(ArithmeticTarget::H),
            0x05 => Some(ArithmeticTarget::L),
            0x06 => Some(ArithmeticTarget::HLI), // (HL) - memory indirect addressing
            0x07 => Some(ArithmeticTarget::A),
            _ => None,
        }
    }
}

/// Decode arithmetic and logical instructions
/// These instructions operate on the A register and various source operands
pub fn decode(byte: u8) -> Option<Instruction> {
    // ADD A, r instructions (0x80-0x87, including 0x86 for (HL))
    if (0x80..=0x87).contains(&byte) {
        return ArithmeticTarget::from_lower_bits(byte).map(Instruction::ADD);
    }

    // ADC A, r instructions (Add with Carry) (0x88-0x8F)
    if (0x88..=0x8F).contains(&byte) {
        return ArithmeticTarget::from_lower_bits(byte).map(Instruction::ADC);
    }

    // SUB A, r instructions (0x90-0x97)
    if (0x90..=0x97).contains(&byte) {
        return ArithmeticTarget::from_lower_bits(byte).map(Instruction::SUB);
    }

    // SBC A, r instructions (Subtract with Carry) (0x98-0x9F)
    if (0x98..=0x9F).contains(&byte) {
        return ArithmeticTarget::from_lower_bits(byte).map(Instruction::SBC);
    }

    // AND A, r instructions (0xA0-0xA7)
    if (0xA0..=0xA7).contains(&byte) {
        return ArithmeticTarget::from_lower_bits(byte).map(Instruction::AND);
    }

    // XOR A, r instructions (0xA8-0xAF)
    if (0xA8..=0xAF).contains(&byte) {
        return ArithmeticTarget::from_lower_bits(byte).map(Instruction::XOR);
    }

    // OR A, r instructions (0xB0-0xB7)
    if (0xB0..=0xB7).contains(&byte) {
        return ArithmeticTarget::from_lower_bits(byte).map(Instruction::OR);
    }

    // CP A, r instructions (Compare) (0xB8-0xBF)
    if (0xB8..=0xBF).contains(&byte) {
        return ArithmeticTarget::from_lower_bits(byte).map(Instruction::CP);
    }

    // Immediate arithmetic instructions
    match byte {
        0xC6 => return Some(Instruction::ADD(ArithmeticTarget::D8)), // ADD A, d8
        0xCE => return Some(Instruction::ADC(ArithmeticTarget::D8)), // ADC A, d8
        0xD6 => return Some(Instruction::SUB(ArithmeticTarget::D8)), // SUB d8
        0xDE => return Some(Instruction::SBC(ArithmeticTarget::D8)), // SBC A, d8
        0xE6 => return Some(Instruction::AND(ArithmeticTarget::D8)), // AND d8
        0xEE => return Some(Instruction::XOR(ArithmeticTarget::D8)), // XOR d8
        0xF6 => return Some(Instruction::OR(ArithmeticTarget::D8)),  // OR d8
        0xFE => return Some(Instruction::CP(ArithmeticTarget::D8)),  // CP d8
        _ => {}
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_lower_bits() {
        assert!(matches!(
            ArithmeticTarget::from_lower_bits(0x00),
            Some(ArithmeticTarget::B)
        ));
        assert!(matches!(
            ArithmeticTarget::from_lower_bits(0x07),
            Some(ArithmeticTarget::A)
        ));
        assert!(matches!(
            ArithmeticTarget::from_lower_bits(0x85), // bits = 0b10000101, lower 3 = 0b101 = 5
            Some(ArithmeticTarget::L)
        ));
        assert!(matches!(
            ArithmeticTarget::from_lower_bits(0x06),
            Some(ArithmeticTarget::HLI)
        ));
    }

    #[test]
    fn test_add_instructions() {
        assert!(matches!(
            decode(0x80),
            Some(Instruction::ADD(ArithmeticTarget::B))
        ));
        assert!(matches!(
            decode(0x87),
            Some(Instruction::ADD(ArithmeticTarget::A))
        ));
        assert!(matches!(
            decode(0x86),
            Some(Instruction::ADD(ArithmeticTarget::HLI))
        ));
    }

    #[test]
    fn test_adc_instructions() {
        assert!(matches!(
            decode(0x88),
            Some(Instruction::ADC(ArithmeticTarget::B))
        ));
        assert!(matches!(
            decode(0x8F),
            Some(Instruction::ADC(ArithmeticTarget::A))
        ));
    }

    #[test]
    fn test_sub_instructions() {
        assert!(matches!(
            decode(0x90),
            Some(Instruction::SUB(ArithmeticTarget::B))
        ));
        assert!(matches!(
            decode(0x97),
            Some(Instruction::SUB(ArithmeticTarget::A))
        ));
    }

    #[test]
    fn test_sbc_instructions() {
        assert!(matches!(
            decode(0x98),
            Some(Instruction::SBC(ArithmeticTarget::B))
        ));
        assert!(matches!(
            decode(0x9F),
            Some(Instruction::SBC(ArithmeticTarget::A))
        ));
    }

    #[test]
    fn test_and_instructions() {
        assert!(matches!(
            decode(0xA0),
            Some(Instruction::AND(ArithmeticTarget::B))
        ));
        assert!(matches!(
            decode(0xA7),
            Some(Instruction::AND(ArithmeticTarget::A))
        ));
    }

    #[test]
    fn test_xor_instructions() {
        assert!(matches!(
            decode(0xA8),
            Some(Instruction::XOR(ArithmeticTarget::B))
        ));
        assert!(matches!(
            decode(0xAF),
            Some(Instruction::XOR(ArithmeticTarget::A))
        ));
    }

    #[test]
    fn test_or_instructions() {
        assert!(matches!(
            decode(0xB0),
            Some(Instruction::OR(ArithmeticTarget::B))
        ));
        assert!(matches!(
            decode(0xB7),
            Some(Instruction::OR(ArithmeticTarget::A))
        ));
    }

    #[test]
    fn test_cp_instructions() {
        assert!(matches!(
            decode(0xB8),
            Some(Instruction::CP(ArithmeticTarget::B))
        ));
        assert!(matches!(
            decode(0xBF),
            Some(Instruction::CP(ArithmeticTarget::A))
        ));
    }

    #[test]
    fn test_immediate_instructions() {
        assert!(matches!(
            decode(0xC6),
            Some(Instruction::ADD(ArithmeticTarget::D8))
        ));
        assert!(matches!(
            decode(0xCE),
            Some(Instruction::ADC(ArithmeticTarget::D8))
        ));
        assert!(matches!(
            decode(0xD6),
            Some(Instruction::SUB(ArithmeticTarget::D8))
        ));
        assert!(matches!(
            decode(0xDE),
            Some(Instruction::SBC(ArithmeticTarget::D8))
        ));
        assert!(matches!(
            decode(0xE6),
            Some(Instruction::AND(ArithmeticTarget::D8))
        ));
        assert!(matches!(
            decode(0xEE),
            Some(Instruction::XOR(ArithmeticTarget::D8))
        ));
        assert!(matches!(
            decode(0xF6),
            Some(Instruction::OR(ArithmeticTarget::D8))
        ));
        assert!(matches!(
            decode(0xFE),
            Some(Instruction::CP(ArithmeticTarget::D8))
        ));
    }

    #[test]
    fn test_invalid_opcodes() {
        // Test opcodes outside arithmetic ranges
        assert!(decode(0x00).is_none());
        assert!(decode(0x7F).is_none());
        assert!(decode(0xC0).is_none());
        assert!(decode(0xFF).is_none());
    }
}
