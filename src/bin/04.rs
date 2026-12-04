use itertools::Itertools;

advent_of_code::solution!(4);

fn letter_to_idx(letter: char) -> usize {
    match letter {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'v' => 4,
        'b' => 5,
        '?' => 6,
        v => panic!("{:?}", v),
    }
}

fn find_shortest_instructions(barcode: &str) -> u64 {
    let mut indexes = vec![vec![]; 7];
    for (i, c) in barcode.chars().enumerate() {
        indexes[letter_to_idx(c)].push(i);
    }
    indexes.pop();

    for i in 1..=barcode.len() {
        let mapped_values: Vec<_> = indexes
            .iter()
            .filter(|v| !v.is_empty())
            .flat_map(|v| v.iter().map(|a| a % i).unique())
            .collect();
        if mapped_values.iter().all_unique() {
            return i as u64;
        }
    }
    u64::MAX
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(input.lines().map(find_shortest_instructions).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(find_shortest_instructions(&input.replace('\n', "")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(find_shortest_instructions("rgbrgbrgbr"), 3);
        assert_eq!(find_shortest_instructions("?rv"), 2);
        assert_eq!(find_shortest_instructions("o??v???y"), 5);
        assert_eq!(find_shortest_instructions("??bg?v??"), 4);
        assert_eq!(find_shortest_instructions("??b?????"), 1);
        assert_eq!(find_shortest_instructions("???"), 1);
        assert_eq!(find_shortest_instructions("rgry????"), 4);
        assert_eq!(find_shortest_instructions("gr"), 2);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            find_shortest_instructions(
                "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"
            ),
            16
        );
    }
}
