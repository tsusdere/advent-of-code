use std::io;

fn main() -> io::Result<()> {
    let input = std::fs::read_to_string("inputs/day01.txt")?;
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
    // Collect frequencies of each number in the input
    let mut frequencies = std::collections::HashMap::new();
    for line in _input.lines() {
        let _number: i64 = line.parse().ok()?;
        frequencies.entry(_number).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut total = 1;

    // Get top 3 keys with highest values
    let mut top3: Vec<_> = frequencies.iter().collect();
    top3.sort_by(|a, b| b.1.cmp(a.1));
    top3.truncate(3);

    for (key, _) in top3 {
        total *= key;
    }

    Some(total)
}

fn part2(_input: &str) -> Option<i64> {
    // Collect frequencies of each number in the input
    let mut frequencies = std::collections::HashMap::new();
    for line in _input.lines() {
        let _number: i64 = line.parse().ok()?;
        frequencies.entry(_number).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut total = 1;

    // Top 3 keys with lowest values
    let mut bottom3: Vec<_> = frequencies.iter().collect();
    bottom3.sort_by(|a, b| a.1.cmp(b.1));
    bottom3.truncate(3);

    for (key, _) in bottom3 {
        total *= key;
    }

    Some(total)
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
