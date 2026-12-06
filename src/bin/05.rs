use std::collections::VecDeque;

use rustc_hash::FxHashSet;

advent_of_code::solution!(5);

#[derive(Debug, Copy, Clone)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Swap(u64, u64),
    Oct,
    Backspace,
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|ins| {
            let inner = &ins[1..ins.len() - 1];
            if inner.starts_with('/') {
                Button::Divide(inner[1..].parse().unwrap())
            } else if inner.starts_with('*') {
                Button::Multiply(inner[1..].parse().unwrap())
            } else if inner.starts_with('b') {
                Button::Backspace
            } else if inner.starts_with('o') {
                Button::Oct
            } else if inner.contains("->") {
                let (first, second) = inner.split_once("->").unwrap();
                Button::Swap(first.parse().unwrap(), second.parse().unwrap())
            } else if let Ok(p) = inner.parse::<u64>() {
                Button::Append(p)
            } else {
                unreachable!("Invalid input")
            }
        })
        .collect()
}

fn apply_button(button: &Button, current: u64) -> u64 {
    match button {
        Button::Append(v) => current * 10 + v,
        Button::Multiply(v) => current * v,
        Button::Divide(v) => current / v,
        Button::Swap(a, b) => {
            let tmp = current.to_string();
            tmp.replace(&a.to_string(), &b.to_string()).parse().unwrap()
        }
        Button::Oct => format!("{current:o}").parse().unwrap(),
        Button::Backspace => current / 10,
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse(input);
    let mut seen: FxHashSet<u64> = FxHashSet::with_capacity_and_hasher(512, Default::default());
    seen.insert(0);
    // Max three buttons with repeats
    for i in 0..buttons.len() {
        let first = apply_button(&buttons[i], 0);
        seen.insert(first);
        for j in 0..buttons.len() {
            let second = apply_button(&buttons[j], first);
            seen.insert(second);
            for b3 in buttons.iter() {
                let third = apply_button(b3, second);
                seen.insert(third);
            }
        }
    }
    Some(seen.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse(input);
    let mut seen = vec![false; 10_000];
    let mut queue = VecDeque::new();
    seen[0] = true;
    queue.push_back(0);

    while let Some(cur) = queue.pop_front() {
        for b in buttons.iter() {
            let next = apply_button(b, cur);
            let nextu = next as usize;
            // max value is 9999
            if next <= 9999 && !seen[nextu] {
                seen[nextu] = true;
                queue.push_back(next);
            }
        }
    }
    Some(
        seen.iter()
            .enumerate()
            .filter_map(|(i, x)| x.then_some(i))
            .sum::<usize>() as u64,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
