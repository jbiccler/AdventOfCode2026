use regex::Regex;
use std::cmp::Ordering;

advent_of_code::solution!(11);

#[derive(Debug, Clone, Copy)]
struct Condition {
    ord: Ordering,
    num: i64,
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    num: i64,
    neg: bool,
    cond: Option<Condition>,
}

fn parse(input: &str) -> Result<Vec<Instruction>, String> {
    let re = Regex::new(r"acc = (acc|-?\d+) (\+|\-) (acc|-?\d+)( if acc (<|>) (-?\d+))?").unwrap();
    input
        .trim()
        .lines()
        .map(|line| {
            let line = line.trim();
            let caps = re.captures(line).expect("Failed to regex match");
            let neg = &caps[2] == "-";
            let num = if &caps[1] == "acc" {
                &caps[3]
                    .parse::<i64>()
                    .expect("Failed to parse capture group 3")
            } else {
                &caps[1]
                    .parse::<i64>()
                    .expect("Failted to parse capture group 1")
            };
            let cond = match (&caps.get(5), &caps.get(6)) {
                (Some(o), Some(d)) => {
                    let ord = if o.as_str() == ">" {
                        Ordering::Greater
                    } else {
                        Ordering::Less
                    };
                    let num = d
                        .as_str()
                        .parse::<i64>()
                        .expect("Failed to parse numeric value of condition");
                    Some(Condition { ord, num })
                }
                _ => None,
            };
            Ok(Instruction {
                num: num.to_owned(),
                neg,
                cond,
            })
        })
        .collect()
}

fn apply_instruction(ins: &Instruction, acc: i64) -> i64 {
    // Early exit if condition doesn't hold
    if let Some(c) = ins.cond {
        match c.ord {
            Ordering::Less if acc >= c.num => {
                return acc;
            }
            Ordering::Greater if acc <= c.num => {
                return acc;
            }
            _ => (), // continue to base logic
        }
    }
    if ins.neg {
        ins.num - acc
    } else {
        acc + ins.num
    }
}

pub fn part_one(input: &str) -> Option<i64> {
    let ins = parse(input).ok()?;
    let mut acc = 2026;
    for i in ins {
        // dbg!(&i);
        acc = apply_instruction(&i, acc);
    }
    Some(acc)
}

type Interval = (i64, i64); // inclusive

fn merge_intervals(mut v: Vec<Interval>) -> Vec<Interval> {
    v.sort_unstable();
    let mut out: Vec<Interval> = Vec::with_capacity(v.len());
    for (lo, hi) in v {
        match out.last_mut() {
            Some(last) if lo <= last.1.saturating_add(1) => {
                if hi > last.1 {
                    last.1 = hi;
                }
            }
            _ => out.push((lo, hi)),
        }
    }
    out
}

fn reverse_step(ins: &Instruction, states: &[Interval]) -> Vec<Interval> {
    let mut out = Vec::with_capacity(states.len() * 2);
    for &(lo, hi) in states {
        // construct the preimages
        let (a_lo, a_hi) = if ins.neg {
            (ins.num - hi, ins.num - lo)
        } else {
            (lo - ins.num, hi - ins.num)
        };
        match ins.cond {
            None => out.push((a_lo, a_hi)),
            Some(c) => {
                // Option 1: If c ran, it must hold on input a
                // Adjust interval a_lo, a_hi so that it holds
                let (mut l, mut h) = (a_lo, a_hi);
                match c.ord {
                    Ordering::Less => h = h.min(c.num - 1),
                    Ordering::Greater => l = l.max(c.num + 1),
                    Ordering::Equal => {}
                }
                // If valid interval
                if l <= h {
                    out.push((l, h));
                }
                // Option 2: condition was skipped, so input == output
                // Then original interval (lo,hi) must be adjusted so it evaluates to false
                let (mut l, mut h) = (lo, hi);
                match c.ord {
                    Ordering::Less => l = l.max(c.num),
                    Ordering::Greater => h = h.min(c.num),
                    Ordering::Equal => {}
                };
                // If valid interval
                if l <= h {
                    out.push((l, h));
                }
            }
        }
    }
    merge_intervals(out)
}

pub fn part_two(input: &str) -> Option<usize> {
    let ins = parse(input).ok()?;
    let mut states: Vec<Interval> = vec![(2026, 2026)];
    for i in ins.iter().rev() {
        states = reverse_step(i, &states);
        if states.is_empty() {
            return Some(0);
        }
    }
    let total: usize = states.iter().map(|&(lo, hi)| (hi - lo + 1) as usize).sum();
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
