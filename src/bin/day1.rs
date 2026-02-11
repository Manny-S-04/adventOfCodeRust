use std::{error::Error};

use adventofcode::modules::filereader::{read_file};

fn parse_input(input: &str) -> Result<i32, Box<dyn Error>> {
    let mut chars = input.chars().peekable();

    let mut is_left = false;

    let is_valid : bool = match chars.peek() {
        Some('L') => 
        {
            chars.next();
            is_left = true;
            true
        },
        Some('R') =>
        {
            chars.next();
            true
        } ,
        Some(' ') | None => return Ok(0),
        _ => 
        {
            println!();
            return Err("Invalid Direction".into())
        },
    };

    if !is_valid {
        return Err("Invalid Direction".into())
    }

    let result = match chars.collect::<String>().parse::<i32>(){
        Ok(res) => {
            if is_left {
                -1 * res
            }
            else {
                res
            }
        },
        Err(e) => 
        {
            eprintln!("Error at parse_input : {}", e);
            return Err(e.into());
        },
    };

    return Ok(result);
}

fn main() {
    let path: &str = "/home/manny/rustProjects/adventofcode/src/input/day1.txt";

    let file: String = match read_file(path) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("Error : {}", e);
            return;
        }
    };

    //let inputs: [&str;10] = ["L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82"];
    let inputs: Vec<&str> = file.lines().collect();

    let mut pos: i32 = 50;
    let mut result: i32 = 0;

    for input in inputs {
        let res = match parse_input(input) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("Invalid input : {}", input);
                eprintln!("Error in Main : {}", e);
                return;
            }
        };
        pos += res;
        pos = pos.rem_euclid(100);

        if pos == 0 {
            result += 1;
        }
    }
    println!("{}", result);
}
