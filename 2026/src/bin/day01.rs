use std::io;

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin().lock())?;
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

fn part1(_input: &str) -> Option<i64> {
    None
}

fn part2(_input: &str) -> Option<i64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "";

    #[test]
    #[ignore = "fill in the sample and expected answer"]
    fn part1_sample() {
        assert_eq!(part1(SAMPLE), Some(0));
    }

    #[test]
    #[ignore = "fill in the sample and expected answer"]
    fn part2_sample() {
        assert_eq!(part2(SAMPLE), Some(0));
    }
}
