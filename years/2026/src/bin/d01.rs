use std::{collections::HashMap, time::Instant};

const INPUT: &str = include_str!("../../inputs/d01.txt");

fn main() {
    for (name, f) in [("part 1", part1 as fn(&str) -> usize), ("part 2", part2)] {
        let t = Instant::now();
        println!("{name}: {} ({:?})", f(INPUT), t.elapsed());
    }
}

fn part1(input: &str) -> usize {
    let mut counts = HashMap::new();
    input
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .for_each(|x| *counts.entry(x).or_insert(0) += 1);
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));

    pairs.iter().take(3).map(|x| x.0).product()
}

fn part2(input: &str) -> usize {
    let mut counts = HashMap::new();
    input
        .lines()
        .map(|x| x.parse::<usize>().unwrap())
        .for_each(|x| *counts.entry(x).or_insert(0) += 1);
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort_by(|a, b| a.1.cmp(&b.1));

    pairs.iter().take(3).map(|x| x.0).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/d01_example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
