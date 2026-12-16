use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

use crate::parser::Parser;
mod encoder;
mod instructions;
mod parser;

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("../code_asm/test_integration/data_processing/1-4_instructions.s")?;
    let reader = BufReader::new(file);
    let parser = Parser::new(reader);

    for line in parser.reader.lines() {
        let line = line?;

        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split(' ').collect();

        let mnemonic = parts[0];

        let test = parts[1];

        let test2 = parts[2];

        println!("{} {} {}", mnemonic, test, test2);
    }

    Ok(())
}
