use std::io;

fn main() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/day02.txt")?;
    print_answer(1, part1(&input));
    print_answer(2, part2(&input));
    Ok(())
}

fn print_answer(part: u8, answer: Option<i64>) {
    match answer {
        Some(answer) => println!("Part {part}: {answer}"),
        None => println!("Part {part}: not implemented"),
    }
}

const COLORS: &str = "roygbv";

fn part1(input: &str) -> Option<i64> {
    let mut position = 0;
    let mut distance = 0;

    for instruction in input.trim().chars() {
        let target = COLORS.find(instruction)? as i64;
        // A matching color is a full loop away (6), never 0.
        let steps = (target - position - 1).rem_euclid(6) + 1;
        distance += steps;
        position = target;
    }

    Some(distance)
}

fn part2(input: &str) -> Option<i64> {
    let mut frequencies = std::collections::HashMap::new();
    for instruction in input.trim().chars() {
        if !COLORS.contains(instruction) {
            eprintln!("Invalid waypoint color: {instruction:?}");
            return None;
        }
        *frequencies.entry(instruction).or_insert(0) += 1;
    }

    let mut new_input = String::new();

    // Each move costs six minus its backward gap, so visit colors in backward order from red.
    for color in "rvbgyo".chars() {
        if let Some(&count) = frequencies.get(&color) {
            for _ in 0..count {
                new_input.push(color);
            }
        }
    }

    part1(&new_input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "obbvb";

    #[test]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), Some(16));
        assert_eq!(part1("roygbv"), Some(11));
        assert_eq!(part1("vbgyor"), Some(30));
        assert_eq!(part1("vvvvvv"), Some(35));
    }

    #[test]
    fn part2_maximizes_distance() {
        assert_eq!(part2(SAMPLE), Some(25));
        assert_eq!(part2("orvybrg"), Some(37));
    }
}
