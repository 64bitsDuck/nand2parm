use std::str::FromStr;

#[derive(Debug)]
pub enum Instruction {
    AND { rm: i32, rdn: i32 },
    XOR { rm: i32, rdn: i32 },
    LSLS { rm: i32, rdn: i32 },
    LSRS { rm: i32, rdn: i32 },
    ASRS { rm: i32, rdn: i32 },
    ADCS { rm: i32, rdn: i32 },
    SBCS { rm: i32, rdn: i32 },
    RORS { rm: i32, rdn: i32 },
    TST { rm: i32, rdn: i32 },
    CMP { rm: i32, rdn: i32 },
    ORRS { rm: i32, rdn: i32 },
    Unknown,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseInstructionError;

impl FromStr for Instruction {
    type Err = ParseInstructionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split(' ').collect();
        let mnemonic_str = parts[0];
        let mnemonic;

        let rm_str = parts[1].replace(",", "");
        let rdn_str = parts[2].replace(",", "");

        let rm = rm_str.parse::<i32>().map_err(|_| ParseInstructionError)?;
        let rdn = rdn_str.parse::<i32>().map_err(|_| ParseInstructionError)?;

        match mnemonic_str {
            "AND" => mnemonic = Instruction::AND { rm: rm, rdn: rdn },
            "XOR" => mnemonic = Instruction::XOR { rm: rm, rdn: rdn },
            "LSLS" => mnemonic = Instruction::LSLS { rm: rm, rdn: rdn },
            "LSRS" => mnemonic = Instruction::LSRS { rm: rm, rdn: rdn },
            "ASRS" => mnemonic = Instruction::ASRS { rm: rm, rdn: rdn },
            "ADCS" => mnemonic = Instruction::ADCS { rm: rm, rdn: rdn },
            "SBCS" => mnemonic = Instruction::SBCS { rm: rm, rdn: rdn },
            "RORS" => mnemonic = Instruction::RORS { rm: rm, rdn: rdn },
            "TST" => mnemonic = Instruction::TST { rm: rm, rdn: rdn },
            "CMP" => mnemonic = Instruction::CMP { rm: rm, rdn: rdn },
            "ORRS" => mnemonic = Instruction::ORRS { rm: rm, rdn: rdn },
            _ => mnemonic = Instruction::Unknown,
        }

        Ok(mnemonic)
    }
}
