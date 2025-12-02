use std::fs::File;
use std::io::Error;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Error> {
    let file = File::open("input.txt").expect("Failed to open input.txt");
    let reader = BufReader::new(file);
    let mut dial = 50;
    let mut clicks = 0;

    for line in reader.lines() {
        let line = line?;
        dial = turn_dial(dial, line);
        if dial == 0 {
            clicks += 1;
        }
    }
    println!("Total clicks: {}", clicks);
    Ok(())
}

fn turn_dial(dial: i32, turn: String) -> i32 {
    let parts = turn.split(|c: char| c == 'R' || c == 'L');
    println!("Parts: {:?}", parts);
    return dial;
}
