use std::env;
use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
    str::FromStr,
};

use crate::{encoder::Encoder, instructions::Instruction, parser::Parser};
mod encoder;
mod instructions;
mod parser;

fn main() -> Result<(), Box<dyn Error>> {
    //let file = File::open("../code_asm/test_integration/data_processing/1-4_instructions.s")?;
    let file = File::open("test.s")?;
    let reader = BufReader::new(file);
    let parser = Parser::new(reader);
    let args: Vec<String> = env::args().collect();

    for line in parser.reader.lines() {
        let line = line?;

        if line.is_empty() || line.starts_with('@') {
            continue;
        }

        let test_inst = Instruction::from_str(&line).expect("fuck you");

        let n = Encoder::encode_to_bytecode(test_inst);
        println!("{:x}", n);
    }

    Ok(())
}
