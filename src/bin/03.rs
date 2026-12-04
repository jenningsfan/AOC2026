use std::{cmp::{max, min}, dbg};

advent_of_code::solution!(3);

fn parse(input: &str) -> Vec<Vec<bool>> {
    input.split("\n").map(|line| line.chars().map(|square| square == '#').collect()).collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = parse(input);
    let rows = input.len();
    let cols = input[0].len();

    let mut total = 0;

    for row in 0..rows {
        for col in 0..cols {
            if input[row][col] {
                if min(rows - row, cols - col) == 1 {
                    continue; // no space to check
                }

                
                for size in 1..min(rows - row, cols - col) {
                    let mut square = true;

                    if !(input[row][col + size] && input[row + size][col] && input[row + size][col + size]) {
                        square = false;
                    }

                    if square {
                        total += 1;
                    }
                }

            }
        }
    }

    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = parse(input);
    let rows = input.len();
    let cols = input[0].len();

    let mut total = 0;

    for rotation in 0..min(rows, cols) {
        for row in 0..rows {
            for col in 0..cols {

                // let rotation = 1;
                // let row = 0;
                // let col = 0;

                if col + rotation >= cols || row + rotation >= rows {
                    continue;
                }
                if input[row][col + rotation] {
                    if min(rows - row, cols - col) == 1 {
                        continue; // no space to check
                    }
                    
                    for size in 1..min(rows - row, cols - col) {
                        if rotation >= size {
                            continue;
                        }
                        let mut square = true;
    
                        if !(input[row + rotation][col + size] && input[row + size - rotation][col] && input[row + size][col + size - rotation]) {
                            square = false;
                        }
                        
                        
                        if square {
                            // dbg!(input[row][col + rotation]);
                            // dbg!(input[row + rotation][col + size]);
                            // dbg!(input[row + size - rotation][col]);
                            // dbg!(input[row + size][col + size - rotation]);
    
                            // println!("Row: {row} Col: {col} Rotation: {rotation} Size: {size}");
                            total += 1;
                        }
                    }                
                }
            }
        }
            
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(1));
    }
}
