use advent_of_code::count;
advent_of_code::solution!(2);

fn parse(input: &str) -> Vec<u64> {
    let mut result = Vec::new();

    for c in input.chars() {
        result.push(match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("{c} is not an option")
        })
    }

    result
}

fn distance_between(current_pos: u64, next: u64) -> u64 {
    if next > current_pos {
        next - current_pos
    }
    else {
        6 - current_pos + next
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = parse(input);

    let mut total = 0;
    let mut current_pos = 0;

    for next in input {
        total += distance_between(current_pos, next);
        current_pos = next;
    }

    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = parse(input);
    let mut counts = count(input);
    
    //let mut counts = counts.iter().collect::<Vec<(&u64, &u64)>>();
    //counts.sort_by(| (colour1, _), (colour2, _) | colour2.cmp(colour1)); // so sorts big to small
    
    let mut total = 0;
    let mut current_pos = 0;

    while counts.len() > 0 {
        let distances = counts.iter().map(|(col, _)| (col, distance_between(current_pos, *col)));
        let (max_col, max_distance) = distances.max_by_key(|(_, distance)| *distance).unwrap();
        let max_col = *max_col;

        total += max_distance;
        total += (counts[&max_col] - 1) * 6;
        counts.remove(&max_col)?;

        current_pos = max_col;
    }

    Some(total)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
