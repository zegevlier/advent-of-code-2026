use std::{collections::HashMap, ops::AddAssign};

advent_of_code::solution!(2);

const POSSIBLE_VALUES: &str = "roygbv";

fn repeating_index(c: char) -> usize {
    POSSIBLE_VALUES
        .chars()
        .enumerate()
        .find(|&v| v.1 == c)
        .unwrap()
        .0
}

fn jump_distance(a: char, b: char) -> usize {
    let a = repeating_index(a);
    let mut b = repeating_index(b);
    if b < a {
        b += POSSIBLE_VALUES.len();
    }
    match b - a {
        0 => POSSIBLE_VALUES.len(),
        v => v,
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    Some(
        input
            .chars()
            .fold(('r', 0), |(a, c), b| (b, jump_distance(a, b) + c))
            .1,
    )
}

pub fn part_two(input: &str) -> Option<usize> {
    // Observations:
    // Jumping from an element to itself is always best

    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in input.chars() {
        counts
            .entry(c)
            .and_modify(|v| v.add_assign(1))
            .or_insert(1);
    }

    let mut already_processed = vec!['r'];

    let mut current_positions = 'r';
    let mut current_distance = if let Some(r_count) = counts.get(&'r') {
        r_count * POSSIBLE_VALUES.len()
    } else {
        0
    };

    while let Some(((character, count), jd)) = counts
        .iter()
        .filter(|(c, _)| !already_processed.contains(c))
        .map(|new_position| {
            (
                new_position,
                jump_distance(current_positions, *new_position.0),
            )
        })
        .max_by_key(|v| v.1)
    {
        already_processed.push(*character);
        current_distance += (count - 1) * POSSIBLE_VALUES.len() + jd;
        current_positions = *character;
    }

    Some(current_distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
