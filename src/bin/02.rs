advent_of_code::solution!(2);

fn index(cur: char) -> usize {
    // Repeating pattern "roygbv"
    match cur {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("Unexpected waypoint {cur:?}"),
    }
}

fn distance(ci: usize, ni: usize) -> usize {
    // Distance between current index and next character
    let ci = ci % 6;
    // SAFETY: if/else branch already includes bounds check
    if ni > ci {
        unsafe { ni.unchecked_sub(ci) }
    } else {
        unsafe { 6usize.unchecked_sub(ci.unchecked_sub(ni)) }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    // Simple greedy implementation
    let input = input.trim();
    let mut i = 0; // start at 'r'
    for c in input.chars() {
        i += distance(i, index(c));
    }
    Some(i as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.trim();
    let mut counts: [usize; 6] = [0; 6];
    let mut dist = 0;
    // Fetch count of each instruction type
    for c in input.chars() {
        counts[index(c)] += 1;
    }
    let mut ci: usize = 0; // start at 'r'
    while counts.iter().sum::<usize>() > 0 {
        for offset in 0..6 {
            // Next index to check in decreasing order of distance from ci
            let ni = (ci + 6 - offset) % 6;
            if counts[ni] > 0 {
                ci = ni;
                // You move to 'ni' and then continue to consume all remaining elements of that waypoint
                // SAFETY: Offset is at most 5, counts[ni] at least 1;
                dist += unsafe {
                    6usize.unchecked_sub(offset) + (counts[ni].unchecked_sub(1usize)) * 6
                };
                counts[ni] = 0;
                break;
            }
        }
    }
    Some(dist as u64)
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
        assert_eq!(result, Some(103));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }
}
