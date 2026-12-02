use std::collections::HashMap;

advent_of_code::solution!(1);

fn parse(input: &str) -> Vec<(u64, usize)> {
    // Parse digits and construct frequency map
    let mut map: HashMap<u64, usize> = HashMap::with_capacity(512);
    input.trim().lines().for_each(|x| {
        let val = x
            .parse::<u64>()
            .unwrap_or_else(|p| panic!("Failed to parse {x}: {p}"));
        map.entry(val)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    });
    // Sort ascending
    let mut v: Vec<(u64, usize)> = map.iter().map(|(&k, &v)| (k, v)).collect();
    v.sort_unstable_by_key(|(_, c)| *c);
    v
}

pub fn part_one(input: &str) -> Option<u64> {
    let data = parse(input);
    Some(data.iter().rev().take(3).map(|(v, _)| *v).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let data = parse(input);
    Some(data.iter().take(3).map(|(v, _)| *v).product())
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
