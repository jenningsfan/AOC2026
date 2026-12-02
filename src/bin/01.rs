use std::collections::{HashMap, HashSet};

advent_of_code::solution!(1);

fn parse(input: &str) -> Vec<u64> {
    input.split("\n").map(|x| x.parse().unwrap()).collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = parse(input);
    let mut counts: HashMap<u64, u64> = HashMap::new();

    for num in input {
        let count = counts.entry(num).or_insert(0);
        *count += 1;
    }

    let mut counts = counts.iter().collect::<Vec<(&u64, &u64)>>();
    counts.sort_by(| (_, count1), (_, count2) | count2.cmp(count1)); // so sorts big to small

    Some(counts[0].0 * counts[1].0 * counts[2].0)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = parse(input);
    let mut counts: HashMap<u64, u64> = HashMap::new();

    for num in input {
        let count = counts.entry(num).or_insert(0);
        *count += 1;
    }

    let mut counts = counts.iter().collect::<Vec<(&u64, &u64)>>();
    counts.sort_by(| (_, count1), (_, count2) | count1.cmp(count2)); // so sorts big to small

    Some(counts[0].0 * counts[1].0 * counts[2].0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result: Option<u64> = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
