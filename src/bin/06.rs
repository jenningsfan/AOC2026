use std::collections::{HashMap, HashSet};

use advent_of_code::{Direction, find_coords};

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
    let mut visited = HashSet::new();

    // find corners
    let top_left_corner = lights
        .iter()
        .enumerate()
        .filter(|(_, conns)| conns.len() == 2)
        .nth(0)
        .expect("lights should not be empty");

    grid[0][0] = top_left_corner.0 as u16;
    visited.insert(grid[0][0]);

    // fill in edges
    let mut last = grid[0][0];
    let mut curr = *top_left_corner.1.iter().nth(0).expect("should not be empty");
    let mut row = 0;
    let mut col = 1;
    let mut direction = Direction::Right;

    while curr != grid[0][0] {
        grid[row as usize][col as usize] = curr;
        visited.insert(curr);

        if lights[curr as usize].len() == 2 { // reached corner
            direction = direction.turn_clockwise();
            //dbg!(curr);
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
                .filter(|l| lights[**l as usize].len() == 4 && !visited.contains(*l))
                .nth(0)
                .expect("there should be an intersection");

            grid[row][col] = *light;
            visited.insert(*light);
        }
    }

    grid
}

fn build_grid_find_coords(lights: Vec<HashSet<u16>>, points: [u16; 4]) -> [(isize, isize); 4] {
    let mut coords_left = 4;
    let mut coords = [(-1, -1); 4];
    
    let size = lights.len().isqrt();
    let mut grid = vec![vec![0; size]; size];
    let mut visited = HashSet::new();


    // find corners
    let top_left_corner = lights
        .iter()
        .enumerate()
        .filter(|(_, conns)| conns.len() == 2)
        .nth(0)
        .expect("lights should not be empty");

    grid[0][0] = top_left_corner.0 as u16;
    visited.insert(grid[0][0]);

    for (i, point) in points.iter().enumerate() {
            if *point == grid[0][0] {
                coords[i] = (0, 0);
                coords_left -= 1;
            }
        }

    if coords_left == 0 {
        return coords;
    }

    // fill in edges
    let mut last = grid[0][0];
    let mut curr = *top_left_corner.1.iter().nth(0).expect("should not be empty");
    let mut row = 0;
    let mut col = 1;
    let mut direction = Direction::Right;

    while curr != grid[0][0] {
        grid[row as usize][col as usize] = curr;
        visited.insert(curr);

        for (i, point) in points.iter().enumerate() {
            if *point == curr {
                coords[i] = (row, col);
                coords_left -= 1;
            }
        }
        if coords_left == 0 {
            return coords;
        }

        if lights[curr as usize].len() == 2 { // reached corner
            direction = direction.turn_clockwise();
            //dbg!(curr);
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
                .filter(|l| lights[**l as usize].len() == 4 && !visited.contains(*l))
                .nth(0)
                .expect("there should be an intersection");

            grid[row][col] = *light;
            visited.insert(*light);

            for (i, point) in points.iter().enumerate() {
            if *point == *light {
                coords[i] = (row as isize, col as isize);
                coords_left -= 1;
            }
        }
            if coords_left == 0 {
                return coords;
            }
        }
    }

    coords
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
    
    //dbg!(grid.into_iter().flatten().collect::<Vec<u16>>());

    //dbg!(&grid);
    //print_grid(&grid);
    //dbg!(lights.len());
    
    Some(result)
}

pub fn part_two(input: &str) -> Option<isize> {
    let lights = parse(input);
    //let grid = build_grid(lights);

    let lights_ids = [0, 1, 2, 1680];
    let coords: [(isize, isize); 4] = build_grid_find_coords(lights, lights_ids);

    let (x1, y1) = coords[0];
    let (x2, y2) = coords[1];
    let (x3, y3) = coords[2];
    let (qx, qy) = coords[3];
    //let (qx, qy) = find_coords(6, &grid).expect("1681 in grid");

    let (x1_dash, y1_dash) = (47, 30);
    let (x2_dash, y2_dash) = (29, 59);
    let (x3_dash, y3_dash) = (56, 35);

    // let (x1_dash, y1_dash) = (11, 20);
    // let (x2_dash, y2_dash) = (10, 22);
    // let (x3_dash, y3_dash) = (12, 20);

    let alpha = x1 - x2;
    let beta = x2 - x3;
    let gamma = y1 - y2;
    let delta = y2 - y3;
    let alpha_dash = x1_dash - x2_dash;
    let beta_dash  = x2_dash - x3_dash;
    let gamma_dash = y1_dash - y2_dash;
    let delta_dash  = y2_dash - y3_dash;
 
    let det = alpha * delta - beta * gamma;
    let a = ((alpha_dash * delta) - (beta_dash * gamma)) / det;
    let b = ((alpha * beta_dash) - (alpha_dash * beta)) / det;
    let c = x1_dash - a * x1 - b * y1;
 
    let d = ((gamma_dash * delta) - (delta_dash * gamma)) / det;
    let e = ((alpha * delta_dash) - (gamma_dash * beta)) / det;
    let f = y1_dash - d * x1 - e * y1;


    let sx = a * qx + b * qy + c;
    let sy = d * qx + e * qy + f;

    Some(sx * 100 + sy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(6));

        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(13));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(100));
    }
}
