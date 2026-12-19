use std::str::FromStr;

#[derive(Debug)]
pub enum Instruction {
    AND { rm: u16, rdn: u16 },
    XOR { rm: u16, rdn: u16 },
    LSLS { rm: u16, rdn: u16 },
    LSRS { rm: u16, rdn: u16 },
    ASRS { rm: u16, rdn: u16 },
    ADCS { rm: u16, rdn: u16 },
    SBCS { rm: u16, rdn: u16 },
    RORS { rm: u16, rdn: u16 },
    TST { rm: u16, rdn: u16 },
    RSBS { rd: u16, rn: u16, imm0: u16 },
    CMP { rm: u16, rdn: u16 },
    CMN { rm: u16, rdn: u16 },
    ORRS { rm: u16, rdn: u16 },
    MULS { rdm: u16, rn: u16 },
    BICS { rm: u16, rdn: u16 },
    MVNS { rm: u16, rdn: u16 },
    Unknown,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseInstructionError;

impl FromStr for Instruction {
    type Err = ParseInstructionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(' ').collect();
        let mnemonic_str = parts[0].to_uppercase();
        let mnemonic;

        let mut rdn_str = parts[1].replace(",", "");
        let mut rm_str = parts[2].replace(",", "");
        rm_str = rm_str
            .strip_prefix("r")
            .expect("idk bro why would this not work")
            .to_string();
        rdn_str = rdn_str
            .strip_prefix("r")
            .expect("idk bro why would this not work")
            .to_string();

        let rm = rm_str.parse::<u16>().map_err(|_| ParseInstructionError)?;
        let rdn = rdn_str.parse::<u16>().map_err(|_| ParseInstructionError)?;

        match mnemonic_str.as_str() {
            "AND" => mnemonic = Instruction::AND { rm: rm, rdn: rdn },
            "XOR" => mnemonic = Instruction::XOR { rm: rm, rdn: rdn },
            "LSLS" => mnemonic = Instruction::LSLS { rm: rm, rdn: rdn },
            "LSRS" => mnemonic = Instruction::LSRS { rm: rm, rdn: rdn },
            "ASRS" => mnemonic = Instruction::ASRS { rm: rm, rdn: rdn },
            "ADCS" => mnemonic = Instruction::ADCS { rm: rm, rdn: rdn },
            "SBCS" => mnemonic = Instruction::SBCS { rm: rm, rdn: rdn },
            "RORS" => mnemonic = Instruction::RORS { rm: rm, rdn: rdn },
            "TST" => mnemonic = Instruction::TST { rm: rm, rdn: rdn },
            "RSBS" => {
                mnemonic = Instruction::RSBS {
                    rd: rdn,
                    rn: rm,
                    imm0: 0,
                }
            }
            "CMP" => mnemonic = Instruction::CMP { rm: rm, rdn: rdn },
            "CMN" => mnemonic = Instruction::CMN { rm: rm, rdn: rdn },
            "ORRS" => mnemonic = Instruction::ORRS { rm: rm, rdn: rdn },
            "MULS" => mnemonic = Instruction::MULS { rdm: rdn, rn: rm },
            "BICS" => mnemonic = Instruction::BICS { rm: rm, rdn: rdn },
            "MVNS" => mnemonic = Instruction::MVNS { rm: rm, rdn: rdn },
            _ => mnemonic = Instruction::Unknown,
        }

        Ok(mnemonic)
    }
}
