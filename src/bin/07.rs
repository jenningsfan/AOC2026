use std::collections::HashMap;
use regex::Regex;

use crate::InstructionType::{Midpoint, Position, Translation};

advent_of_code::solution!(7);

#[derive(Debug, Clone, Copy)]
enum InstructionType {
    Position((i32, i32)),
    Translation((i32, i32), i32),
    Midpoint(i32, i32)
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    ins_type: InstructionType,
    id: i32,
}

impl Instruction {
    pub fn location(&self, map: &mut HashMap<i32, Instruction>, location_map: &mut HashMap<i32, (i32, i32)>) -> (i32, i32) {
        if location_map.get(&self.id).is_none() {
            let loc = match self.ins_type {
                InstructionType::Position(location) => location,
                InstructionType::Midpoint(loc0, loc1) => {
                    let pos0 = *map.get(&loc0).expect(&format!("{loc0} should exist"));
                    let pos0 = pos0.location(map, location_map);
                    let pos1 = *map.get(&loc1).expect("{pos1} should exist");
                    let pos1 = pos1.location(map, location_map);
                    ((pos0.0 + pos1.0) / 2, (pos0.1 + pos1.1) / 2)
                },
                InstructionType::Translation((row, col), loc) => {
                    let loc = *map.get(&loc).expect("{loc} should exist");
                    let loc = loc.location(map, location_map);
                    (loc.0 + row, loc.1 + col)
                }
            };

            location_map.insert(self.id, loc);
        }
        
        *location_map.get(&self.id).expect("literally just set it")
    }
}

fn parse(input: &str) -> HashMap<i32, Instruction> {
    let re = Regex::new(r"([A-Z]+)").unwrap();
    let mut locs: HashMap<String, i32> = re
        .find_iter(input)
        .map(|m| m.as_str())
        .enumerate()
        .map(|(num, name)| (name.to_owned(), num as i32 + 2) )
        .collect();

    dbg!(&locs);

    let shovel = locs.get_mut("SHOVEL").unwrap();
    *shovel = 0;

    let x = locs.get_mut("X").unwrap();
    *x = 1;

    let mut map = HashMap::with_capacity(locs.len());

    for line in input.split("\n") {
        let line = line.replace("+", "");
        let line: Vec<&str> = line.split(" ").collect();
        let loc = locs.get(line[0]).expect(line[0]);
        if line.contains(&"at") {
            let mut coord = line.last().unwrap().split(",");
            let x = coord.next().unwrap().parse().unwrap();
            let y = coord.next().unwrap().parse().unwrap();

            let ins = Instruction {
                ins_type: Position((x, y)),
                id: *loc,
            };
            map.insert(*loc, ins);
        }
        else if line.contains(&"between") {
            let loc0 = *locs.get(line[3]).unwrap();
            let loc1 = *locs.get(line[5]).unwrap();

            let ins = Instruction {
                ins_type: Midpoint(loc0, loc1),
                id: *loc,
            };
            map.insert(*loc, ins);
        }
        else if line.contains(&"from"){
            let mut coord = line[2].split(",");
            //dbg!(&coord);
            let x = coord.next().unwrap().parse().unwrap();
            let y = coord.next().unwrap().parse().unwrap();

            let from_point = *locs.get(*line.last().unwrap()).unwrap();

            let ins = Instruction {
                ins_type: Translation((x, y), from_point),
                id: *loc,
            };

            map.insert(*loc, ins);


            // if from_point == 1 {
            //     let ins_backwards = Instruction {
            //         ins_type: Translation((-x, -y), *loc),
            //         id: from_point,
            //     };
    
            //     map.insert(from_point, ins_backwards);
            // }
        }
        else {
            panic!("{} not anything in not at from or between", line[0]);
        }
    }

    map
}

pub fn part_one(input: &str) -> Option<String> {
    let mut map = parse(input);
    let shovel = *map.get(&0).unwrap();
    let loc = shovel.location(&mut map, &mut HashMap::new());

    Some(format!("{},{}", loc.0, loc.1))
}

pub fn part_two(input: &str) -> Option<String> {
    let mut map = parse(input);
    let shovel = *map.get(&1).unwrap();
    let loc = shovel.location(&mut map, &mut HashMap::new());

    Some(format!("{},{}", loc.0, loc.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_owned()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
