advent_of_code::solution!(4);

fn find_instruction(input: &[u8]) -> usize {
    'outer: for len in 1..=input.len() {
        let mut ins = input[0..len].to_vec();
        // Iterator over repeating pattern length offset
        for offset in (len..input.len()).step_by(len) {
            // Iterator over the filled in chars in ins
            for i in 0..ins.len() {
                if offset + i >= input.len() {
                    // Got to the end;
                    break;
                }
                if input[offset + i] == b'?' {
                    // Input is ? so doesn't matter
                    continue;
                }
                if ins[i] == b'?' {
                    // Input has real character at the offset position and instuction still has a ?
                    // Fill in the blank
                    ins[i] = input[i + offset];
                } else if ins[i] != input[i + offset] {
                    // Invalid, we can continue to the next possible length
                    continue 'outer;
                }
            }
        }
        // If we never hit the continue statement for the valid case, we have found the answer
        return ins.len();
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
