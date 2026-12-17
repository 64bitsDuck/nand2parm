use crate::instructions::Instruction;

const DATA_PROCESSING_NIBBLE: u16 = 0b010000;

type ByteCode = u16;

pub struct Encoder;

impl Encoder {
    pub fn encode_to_bytecode(instruction: Instruction) -> ByteCode {
        let bytecode: ByteCode;
        match instruction {
            Instruction::ADCS { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b0101 << 6 | rm << 3 | rdn
            }
            Instruction::ASRS { rm, rdn } => {
                bytecode = DATA_PROCESSING_NIBBLE << 10 | 0b0100 << 6 | rm << 3 | rdn
            }
            _ => bytecode = 0,
        }

        bytecode
    }
}
