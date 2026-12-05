use std::{collections::HashSet, str::FromStr};

advent_of_code::solution!(5);

#[derive(Debug, Clone, Copy)]
enum Operation {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

impl Operation {
    pub fn perfom(&self, num: u32) -> u32 {
        match self {
            Self::Append(i) => num * 10 + i,
            Self::Mul(i) => num * i,
            Self::Div(i) => num / i,
            Self::Replace(old, new) => num.to_string().replace(&old.to_string(), &new.to_string()).parse().expect("should be integer"),
            Self::Oct => format!("{num:o}").parse().expect("should be int"),
            Self::Bksp => num / 10,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ParseOperationError;

impl FromStr for Operation {
    type Err = ParseOperationError;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = &s[1..s.len() - 1];
        
        if s.len() == 1 { // numeric
            Ok(Operation::Append(s.parse().map_err(|_| ParseOperationError)?))
        }
        else if s.chars().nth(0) == Some('*') {
            Ok(Operation::Mul(s.chars().nth(1).ok_or(ParseOperationError)?.to_digit(10).unwrap()))
        }
        else if s.chars().nth(0) == Some('/') {
            Ok(Operation::Div(s.chars().nth(1).ok_or(ParseOperationError)?.to_digit(10).unwrap()))
        }
        else if s.chars().nth(1) == Some('-') {
            Ok(Operation::Replace(s.chars().nth(0).ok_or(ParseOperationError)?.to_digit(10).unwrap(), s.chars().nth(3).ok_or(ParseOperationError)?.to_digit(10).unwrap()))
        }
        else if s == "oct" {
            Ok(Operation::Oct)
        }
        else if s == "bksp" {
            Ok(Operation::Bksp)
        }
        else {
            Err(ParseOperationError)
        }
    }
}

fn parse(input: &str) -> Vec<Operation> {
    let input = input.split(" ");
    input.map(|i| i.parse().unwrap()).collect()
}

pub fn part_one(input: &str) -> Option<u32> {
    let input = parse(input);

    let mut nums = HashSet::new();
    nums.insert(0); // not pressing anything

    for i in &input {
        let result = i.perfom(0);
        nums.insert(result);
        
        for j in &input {
            let result_j = j.perfom(result);
            nums.insert(result_j);

            for k in &input {
                let result_k = k.perfom(result_j);
                nums.insert(result_k);
            }
        }
    }

    Some(nums.iter().sum())
}

fn presser(operations: &Vec<Operation>, visited: &mut HashSet<u32>, curr: u32) {
    for op in operations {
        let result = op.perfom(curr);

        if !visited.contains(&result) && result < 10000 {
            visited.insert(result);
            presser(operations, visited, result);
        }
    }
}

pub fn part_two(input: &str) -> Option<u32> {
    let operations = parse(input);
    let mut nums = HashSet::new();
    presser(&operations, &mut nums, 0);

    Some(nums.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
