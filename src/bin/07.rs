use std::collections::HashMap;

advent_of_code::solution!(7);

enum InstructionType {
    Position((u16, u16)),
    Translation((u16, u16), u16),
    Midpoint(u16, u16)
}

struct Instruction {
    _type: InstructionType,
    _location: Option<(u16, u16)>
}

impl Instruction {
    pub fn location(&mut self, map: &mut HashMap<u16, Instruction>) -> (u16, u16) {
        if self._location.is_none() {
            self._location = Some(match self._type {
                InstructionType::Position(location) => location,
                InstructionType::Midpoint(loc0, loc1) => {
                    let pos0 = map.get_mut(&loc0).expect("{pos0} should exist");
                    let pos0 = pos0.location(map);
                    let pos1 = map.get(&loc1).expect("{pos1} should exist").location(map);
                    ((pos0.0 + pos1.0) / 2, (pos0.1 + pos1.1) / 2)
                },
                InstructionType::Translation((row, col), loc) => {
                    let loc = map.get(&loc).expect("{loc} should exist").location(map);
                    (loc.0 + row, loc.1 + col)
                }
            });
        }
        
        self._location.expect("i literally just set it??")
    }
}

fn parse(input: &str) -> HashMap<u16, Instruction> {

}

pub fn part_one(input: &str) -> Option<u64> {
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
