use std::{collections::HashMap, ops::AddAssign};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut map: HashMap<_, usize> = HashMap::new();
    for line in input.lines() {
        map.entry(line.parse::<u64>().unwrap())
            .and_modify(|c| c.add_assign(1))
            .or_insert(1);
    }

    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by_key(|a| a.1);
    Some(entries.iter().rev().take(3).map(|c| c.0).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut map: HashMap<_, usize> = HashMap::new();
    for line in input.lines() {
        map.entry(line.parse::<u64>().unwrap())
            .and_modify(|c| c.add_assign(1))
            .or_insert(1);
    }

    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by_key(|a| a.1);
    Some(entries.iter().take(3).map(|c| c.0).product())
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
