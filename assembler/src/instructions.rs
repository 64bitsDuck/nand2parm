use std::str::FromStr;

#[derive(Debug)]
pub struct Address {
    sp: u16,
    offset: Option<u16>,
}

#[derive(Debug)]
pub enum Instruction {
    // Shift, add, sub, mov instructions
    LSLSImm { rd: u16, rn: u16, imm5: u16 },
    LSRSImm { rd: u16, rn: u16, imm5: u16 },
    ASRSImm { rd: u16, rn: u16, imm5: u16 },
    ADDSReg { rd: u16, rn: u16, rm: u16 },
    SUBSReg { rd: u16, rn: u16, rm: u16 },
    ADDSImm { rd: u16, rn: u16, imm3: u16 },
    SUBSImm { rd: u16, rn: u16, imm3: u16 },
    MOVS { rd: u16, imm8: u16 },
    CMPImm { rd: u16, imm8: u16 },
    ADDSImm8 { rdn: u16, imm8: u16 },
    SUBSImm8 { rdn: u16, imm8: u16 },
    // Data processing instructions
    AND { rm: u16, rdn: u16 },
    XOR { rm: u16, rdn: u16 },
    LSLSReg { rm: u16, rdn: u16 },
    LSRSReg { rm: u16, rdn: u16 },
    ASRSReg { rm: u16, rdn: u16 },
    ADCS { rm: u16, rdn: u16 },
    SBCS { rm: u16, rdn: u16 },
    RORS { rm: u16, rdn: u16 },
    TST { rm: u16, rdn: u16 },
    RSBS { rd: u16, rn: u16, imm0: u16 },
    CMPReg { rm: u16, rdn: u16 },
    CMN { rm: u16, rdn: u16 },
    ORRS { rm: u16, rdn: u16 },
    MULS { rdm: u16, rn: u16 },
    BICS { rm: u16, rdn: u16 },
    MVNS { rm: u16, rdn: u16 },
    // Load/Store instructions
    STR { rt: u16, addr: Address },
    LDR { rt: u16, addr: Address },
    // Misc
    ADDSp { sp: Option<u16>, offset: u16 },
    SUBSp { sp: Option<u16>, offset: u16 },
    // Conditional
    BConditional(u16),
    BUnconditional,
    Unknown,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseInstructionError;

impl FromStr for Instruction {
    type Err = ParseInstructionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(' ').collect();
        let mnemonic_str = parts[0].to_lowercase();
        let mnemonic;

        let rdn_str = parts[1]
            .replace(",", "")
            .strip_prefix("r")
            .ok_or(ParseInstructionError)?
            .to_string();
        let rm_str = parts[2]
            .replace(",", "")
            .strip_prefix("r")
            .ok_or(ParseInstructionError)?
            .to_string();

        let rdn = rdn_str.parse::<u16>().map_err(|_| ParseInstructionError)?;
        let rm = rm_str.parse::<u16>().map_err(|_| ParseInstructionError)?;

        match mnemonic_str.as_str() {
            "and" => mnemonic = Instruction::AND { rm: rm, rdn: rdn },
            "xor" => mnemonic = Instruction::XOR { rm: rm, rdn: rdn },
            "lsls" => mnemonic = Instruction::LSLSReg { rm: rm, rdn: rdn },
            "lsrs" => mnemonic = Instruction::LSRSReg { rm: rm, rdn: rdn },
            "asrs" => mnemonic = Instruction::ASRSReg { rm: rm, rdn: rdn },
            "adcs" => mnemonic = Instruction::ADCS { rm: rm, rdn: rdn },
            "sbcs" => mnemonic = Instruction::SBCS { rm: rm, rdn: rdn },
            "rors" => mnemonic = Instruction::RORS { rm: rm, rdn: rdn },
            "tst" => mnemonic = Instruction::TST { rm: rm, rdn: rdn },
            "rsbs" => {
                mnemonic = Instruction::RSBS {
                    rd: rdn,
                    rn: rm,
                    imm0: 0,
                }
            }
            "cmp" => mnemonic = Instruction::CMPReg { rm: rm, rdn: rdn },
            "cmn" => mnemonic = Instruction::CMN { rm: rm, rdn: rdn },
            "orrs" => mnemonic = Instruction::ORRS { rm: rm, rdn: rdn },
            "muls" => mnemonic = Instruction::MULS { rdm: rdn, rn: rm },
            "bics" => mnemonic = Instruction::BICS { rm: rm, rdn: rdn },
            "mvns" => mnemonic = Instruction::MVNS { rm: rm, rdn: rdn },
            _ => mnemonic = Instruction::Unknown,
        }

        Ok(mnemonic)
    }
}
