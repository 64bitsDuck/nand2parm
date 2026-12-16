use std::io::BufRead;

pub struct Parser<R: BufRead> {
    pub reader: R,
}

impl<R: BufRead> Parser<R> {
    pub fn new(reader: R) -> Self {
        Self { reader }
    }
}
