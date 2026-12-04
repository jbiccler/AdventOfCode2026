advent_of_code::solution!(4);

fn find_instruction(input: &[u8]) -> usize {
    // Avoids allocation
    'outer: for len in 1..=input.len() {
        for i in 0..len {
            let mut iter = input.iter().skip(i).step_by(len).filter(|&&b| b != b'?');
            if !iter.next().is_none_or(|&b| iter.all(|&b2| b2 == b)) {
                continue 'outer;
            }
        }
        // If we never hit the continue statement for the valid case, we have found the answer
        return len;
    }
    unreachable!("Invalid input")
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .trim()
            .lines()
            .map(|line| find_instruction(line.trim().as_bytes()) as u64)
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let merged = input.trim().lines().collect::<String>();
    Some(find_instruction(merged.as_bytes()) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
