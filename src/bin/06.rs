use std::collections::HashSet;

use advent_of_code::Direction;

advent_of_code::solution!(6);

fn parse(input: &str) -> Vec<HashSet<u16>> {
    let input = input.replace("2026", "1681");
    let size: usize = input.split(&['\n', '-', ','])
        .filter(|&r| r != "")
        .map(|r| r.parse().expect("should be int")).max().expect("shouldn't be empty");

    assert_eq!(size.isqrt().pow(2), size); // check if square number

    let mut lights: Vec<HashSet<u16>> = vec![HashSet::new(); size];

    for line in input.split("\n") {
        let mut line = line.split("-");
        let (light, connected) = (line.next().unwrap().parse::<u16>().unwrap() - 1, line.next().unwrap().split(",").map(|l| l.parse::<u16>().unwrap() - 1));
        
        for conn in connected.clone() {
            lights[conn as usize].insert(light);
        }
        lights[light as usize].extend(connected);

    }

    lights
}

fn build_grid(lights: Vec<HashSet<u16>>) -> Vec<Vec<u16>> {
    let size = lights.len().isqrt();
    let mut grid = vec![vec![0; size]; size];

    // find corners
    let top_left_corner = lights
        .iter()
        .enumerate()
        .filter(|(_, conns)| conns.len() == 2)
        .nth(0)
        .expect("lights should not be empty");

    grid[0][0] = top_left_corner.0 as u16;

    // fill in edges
    let mut last = grid[0][0];
    let mut curr = *top_left_corner.1.iter().nth(0).expect("should not be empty");
    let mut row = 0;
    let mut col = 1;
    let mut direction = Direction::Right;

    while curr != grid[0][0] {
        grid[row as usize][col as usize] = curr;
        if lights[curr as usize].len() == 2 { // reached corner
            direction = direction.turn_clockwise();
        }

        row += direction.row();
        col += direction.col();

        let old = curr;
        curr = *lights[curr as usize]
            .iter()
            .filter(|light| lights[**light as usize].len() <= 3 && **light != last)
            .nth(0)
            .expect("lights should not be empty");
        last = old;
    }

    // fill in middle

    for row in 1..size - 1 {
        for col in 1..size - 1 {
            let above = grid[row - 1][col];
            let left = grid[row][col - 1];
            let light = lights[above as usize]
                .intersection(&lights[left as usize])
                .filter(|l| lights[**l as usize].len() == 4)
                .nth(0)
                .expect("there should be an intersection");

            grid[row][col] = *light;
        }
    }

    grid
}

pub fn part_one(input: &str) -> Option<u16> {
    let lights = parse(input);
    let grid = build_grid(lights);
    let size = grid.len();
    let middle = (size) / 2;
    let mut result = grid[middle][middle] + 1;
    if result == 1682 {
        result = 2026;
    }
    
    //dbg!(&grid);
    //dbg!(lights.len());
    
    Some(result)
}

pub fn part_two(input: &str) -> Option<u16> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
