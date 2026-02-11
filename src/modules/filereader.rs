use std::fs;
use std::io::Error;

pub fn read_file(path: &str) -> Result<String, Error> {
    let contents: Result<String, Error> = fs::read_to_string(path);
    return contents;
}
