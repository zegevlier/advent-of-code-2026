advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = vec![];
    for (i, line) in input.lines().enumerate() {
        grid.push(vec![]);
        for c in line.chars() {
            match c {
                '.' => grid[i].push(false),
                '#' => grid[i].push(true),
                _ => {}
            }
        }
    }

    let height = grid.len();
    let width = grid[0].len();

    let mut squares = 0;

    for x in 0..height {
        for y in 0..width {
            if grid[x][y] {
                // Now, we need to see if we have a square
                for i in x + 1..height {
                    let j = y + (i - x);
                    if grid[i].len() <= j {
                        continue;
                    }
                    if grid[i][y] && grid[x][j] && grid[i][j] {
                        squares += 1;
                    }
                }
            }
        }
    }

    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid = vec![];
    for (i, line) in input.lines().enumerate() {
        grid.push(vec![]);
        for c in line.chars() {
            match c {
                '.' => grid[i].push(false),
                '#' => grid[i].push(true),
                _ => {}
            }
        }
    }

    let height = grid.len() as i32;
    let width = grid[0].len() as i32;

    let mut squares = 0;

    for x in 0..height {
        for y in 0..width {
            if grid[x as usize][y as usize] {
                // Now, we need to see if we have a square
                for offset in 0..(height - x + y) {
                    for split in 0..offset {
                        let (x1, y1) = (x + offset - split, y - split);
                        let (x2, y2) = (x + split, y + offset - split);
                        let (x3, y3) = (x + offset, y + offset - 2 * split);

                        if (x1 >= height || x1 < 0)
                            || (y1 >= width || y1 < 0)
                            || (x2 >= height || x2 < 0)
                            || (y2 >= width || y2 < 0)
                            || (x3 >= height || x3 < 0)
                            || (y3 >= width || y3 < 0)
                        {
                            continue;
                        }

                        if grid[x1 as usize][y1 as usize]
                            && grid[x2 as usize][y2 as usize]
                            && grid[x3 as usize][y3 as usize]
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 0
            )),
            Some(1)
        );
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 1
            )),
            Some(1)
        );
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 2
            )),
            Some(1)
        );
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 3
            )),
            Some(1)
        );
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 4
            )),
            Some(2)
        );
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 5
            )),
            Some(2)
        );
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 6
            )),
            Some(2)
        );
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 7
            )),
            Some(2)
        );
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 8
            )),
            Some(5)
        );
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 9
            )),
            Some(30)
        );
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 10
            )),
            Some(1)
        );
        assert_eq!(
            part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 11
            )),
            Some(1)
        );
        assert_eq!(
            part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 12
            )),
            Some(1)
        );
        assert_eq!(
            part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 13
            )),
            Some(1)
        );
        assert_eq!(
            part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 14
            )),
            Some(6)
        );
        assert_eq!(
            part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 15
            )),
            Some(6)
        );
        assert_eq!(
            part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 16
            )),
            Some(5)
        );
        assert_eq!(
            part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 17
            )),
            Some(196)
        );
    }
}
