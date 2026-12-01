use std::fs;
use std::io;

pub mod days;

pub fn read_input(filename: &str) -> io::Result<String> {
    if filename == "-" {
        io::read_to_string(io::stdin().lock())
    } else {
        fs::read_to_string(filename)
    }
}
