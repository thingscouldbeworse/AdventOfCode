use std::fs;
use std::io::{self};

mod day1;
mod day2;

fn file_contents_to_string(filename: &str) -> io::Result<String>{
    let contents = fs::read_to_string(filename)?;
    return Ok(contents);
}

fn main() {
    let _ = day2::main();
}
