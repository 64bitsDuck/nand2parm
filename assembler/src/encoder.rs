use crate::instructions::Instruction;

const DATA_PROCESSING_NIBBLE: u16 = 0b010000;
const SHIFT_ADD_SUB_MOVE_NIBBLE: u16 = 0b00;

type ByteCode = u16;

pub struct Encoder;

impl Encoder {
    pub fn encode_to_bytecode(instruction: Instruction) -> ByteCode {
        let bytecode: ByteCode;
        match instruction {
            Instruction::AND { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b0000 << 6 | rm << 3 | rdn
            }
            Instruction::XOR { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b0001 << 6 | rm << 3 | rdn
            }
            Instruction::LSLSReg { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b0010 << 6 | rm << 3 | rdn
            }
            Instruction::LSRSReg { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b0011 << 6 | rm << 3 | rdn
            }
            Instruction::ASRSReg { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b0100 << 6 | rm << 3 | rdn
            }
            Instruction::ADCS { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b0101 << 6 | rm << 3 | rdn
            }
            Instruction::SBCS { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b0110 << 6 | rm << 3 | rdn
            }
            Instruction::RORS { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b0111 << 6 | rm << 3 | rdn
            }
            Instruction::TST { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b1000 << 6 | rm << 3 | rdn
            }
            Instruction::RSBS { rd, rn, .. } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b1001 << 6 | rn << 3 | rd
            }
            Instruction::CMPReg { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b1010 << 6 | rm << 3 | rdn
            }
            Instruction::CMN { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b1011 << 6 | rm << 3 | rdn
            }
            Instruction::ORRS { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b1100 << 6 | rm << 3 | rdn
            }
            Instruction::MULS { rdm, rn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b1101 << 6 | rn | 3 | rdm
            }
            Instruction::BICS { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b1110 << 6 | rm << 3 | rdn
            }
            Instruction::MVNS { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b1111 << 6 | rm << 3 | rdn
            }
            _ => bytecode = 0,
        }

        bytecode
    }
}
