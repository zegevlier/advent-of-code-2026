use std::collections::HashSet;

advent_of_code::solution!(5);

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
enum Button {
    Number(u64),
    Mul(u64),
    Div(u64),
    Rep(u64, u64),
    Oct,
    Bksp,
}

impl Button {
    fn from(input: &str) -> Option<Self> {
        if input.len() < 3 || !input.starts_with('[') || !input.ends_with(']') {
            return None;
        }

        let rest = &input[1..input.len() - 1];
        if rest == "oct" {
            Some(Button::Oct)
        } else if rest == "bksp" {
            Some(Button::Bksp)
        } else if let Some(num) = rest.strip_prefix('*') {
            Some(Button::Mul(num.parse().ok()?))
        } else if let Some(num) = rest.strip_prefix('/') {
            Some(Button::Div(num.parse().ok()?))
        } else if rest.contains("->") {
            let mut split = rest.split("->");
            let first = split.next()?.parse().ok()?;
            let second = split.next()?.parse().ok()?;
            if split.next().is_some() {
                None
            } else {
                Some(Button::Rep(first, second))
            }
        } else {
            Some(Button::Number(rest.parse().ok()?))
        }
    }
}

#[cached::cached]
fn find_possible_values(
    possible_buttons: Vec<Button>,
    current_number: u64,
    depth: usize,
) -> HashSet<u64> {
    if depth == 0 {
        let mut v = HashSet::new();
        v.insert(current_number);
        return v;
    }
    let mut possible_next_values = HashSet::new();

    for button in possible_buttons.iter() {
        possible_next_values.insert(match button {
            Button::Number(n) => current_number * 10 + n,
            Button::Mul(n) => current_number * n,
            Button::Div(n) => current_number / n,
            Button::Rep(a, b) => current_number
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{current_number:o}").parse().unwrap(),
            Button::Bksp => current_number / 10,
        });
    }

    possible_next_values
        .into_iter()
        .filter(|v| *v <= 9999)
        .flat_map(|n| find_possible_values(possible_buttons.clone(), n, depth - 1))
        .collect()
}

fn find_possible_values_nonrecursive(possible_buttons: Vec<Button>) -> HashSet<u64> {
    let mut to_process = vec![0];
    let mut reachable = HashSet::new();

    while let Some(v) = to_process.pop() {
        let mut processing = vec![];
        for button in possible_buttons.iter() {
            processing.push(match button {
                Button::Number(n) => v * 10 + n,
                Button::Mul(n) => v * n,
                Button::Div(n) => v / n,
                Button::Rep(a, b) => v
                    .to_string()
                    .replace(&a.to_string(), &b.to_string())
                    .parse()
                    .unwrap(),
                Button::Oct => format!("{v:o}").parse().unwrap(),
                Button::Bksp => v / 10,
            });
        }
        for value in processing {
            if value > 9999 {
                continue;
            }
            if !reachable.contains(&value) {
                reachable.insert(value);
                to_process.push(value);
            }
        }
    }

    reachable.into_iter().collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = input.split(' ').filter_map(Button::from).collect();
    Some(find_possible_values(buttons, 0, 3).iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = input.split(' ').filter_map(Button::from).collect();
    Some(find_possible_values_nonrecursive(buttons).iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(
            part_one(&advent_of_code::template::read_file("examples", DAY)),
            Some(4268)
        );
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_two(&advent_of_code::template::read_file("examples", DAY)),
            Some(35332647)
        );
    }
}
