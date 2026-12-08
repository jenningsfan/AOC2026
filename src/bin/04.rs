use std::dbg;
use colored_print::*;

advent_of_code::solution!(4);

fn parse(input: &str) -> Vec<Vec<Option<char>>> {
    let mut result = Vec::new();

    for line in input.split("\n") {
        result.push(line.chars().map(|c| match c {
            '?' => None,
            _ => Some(c)
        }).collect())
    }

    result
}

fn print_solution(line: &Vec<Option<char>>, size: usize) {
    for (i, c) in line.iter().enumerate() {
        // match *c {
        //     Some('r') => cprint!("%r#r"),
        //     Some('o') => cprint!("%m#o"),
        //     Some('y') => cprint!("%y#y"),
        //     Some('g') => cprint!("%g#g"),
        //     Some('b') => cprint!("%b#b"),
        //     Some('v') => cprint!("%c#v"),
        //     None => cprint!("?"),
        //     _ => todo!(),
        // };
        
        match *c {
            Some(c) => print!("{}", c),
            None => print!("?"),
        }

        if (i + 1) % size == 0 {
            println!();
        }
    }
    println!();
}

fn verify_solution(line: &Vec<Option<char>>, size: usize) {

}

pub fn part_one(input: &str) -> Option<u64> {
    let input = parse(input);
    let mut total = 0;

    let mut line_num = -1;
    for line in input {
        line_num += 1;
        for size in 1..=line.len() {
            let mut success = true;
            for start in 0..size {
                let mut selection = line.iter().skip(start).step_by(size).filter(|i| i.is_some());
                let first: &Option<char> = selection.nth(0).unwrap_or(&None);
                
                if !selection.all(|i| i == first) {
                    success = false;
                    break;
                }
            }
            if success {
                total += size;


                //println!("solution for {line_num} size {size}:\n");
                //println!("solution");
                //print_solution(&line, size);
                break;
            }
        }
    }

    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    part_one(&input.replace("\n", ""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
