use std::time::Instant;

const INPUT: &str = include_str!("../../inputs/d01.txt");

fn main() {
    for (name, f) in [("part 1", part1 as fn(&str) -> usize), ("part 2", part2)] {
        let t = Instant::now();
        println!("{name}: {} ({:?})", f(INPUT), t.elapsed());
    }
}

fn part1(_input: &str) -> usize {
    0
}

fn part2(_input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
