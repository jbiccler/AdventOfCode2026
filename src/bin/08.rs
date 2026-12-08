advent_of_code::solution!(8);

#[derive(Debug, Clone)]
struct Crypto {
    seed: String,
    start: usize,
    len: usize,
}

fn parse(input: &str) -> Result<Crypto, String> {
    let mut iter = input.lines();
    let seed = iter
        .next()
        .ok_or("Input contains insufficient lines")?
        .strip_prefix("Seed: ")
        .ok_or("Invalid seed prefix")?
        .trim()
        .to_string();
    let start = iter
        .next()
        .ok_or("Input contains insufficient lines")?
        .strip_prefix("Password start: ")
        .unwrap()
        .trim()
        .parse::<usize>()
        .map_err(|e| format!("Invalid password start prefix: {e}"))?;
    let len = iter
        .next()
        .ok_or("Input contains insufficient lines")?
        .strip_prefix("Password length: ")
        .unwrap()
        .trim()
        .parse::<usize>()
        .map_err(|e| format!("Invalid password length {e}"))?;
    Ok(Crypto { seed, start, len })
}

fn n_for_pos(p: usize, seed_len: usize) -> usize {
    // Smallest N >= 1 such that seed_len + N * (N+1) / 2 >= p
    // Define seed_len = L;
    // L + N * (N+1) / 2 >= p
    // N^2 + N - 2 *(p-L) >= 0
    // Solve quadratic equation for N
    // N^2 + N - 2 *(p-L) = 0 and then target N = ceiling(N)
    debug_assert!(p >= seed_len);
    let delta = p - seed_len;
    let disc = 1 + 8 * delta;
    let mut n = ((-1 + disc.isqrt() as isize) / 2) as usize;
    while seed_len + n * (n + 1) / 2 < p {
        n += 1;
    }
    n
}

fn char_at(pos_1based: usize, seed: &str) -> char {
    let seed_len = seed.len(); // L
    let mut p = pos_1based;
    while p > seed_len {
        // p lies on interval L+(N-1)*N/2 + 1 .. L + N*(N+1)/2
        let n = n_for_pos(p, seed_len);
        let prev_len = seed_len + (n - 1) * n / 2;
        // offset of p from start of the interval (0-indexed)
        let d = p - prev_len - 1;
        // p came from the slice at N..(2*N - 1)
        // and has offset d from the back of this interval (to undo the reverse operation)
        // so p' = N + (N - 1 - d) = 2*N - 1 - d
        p = 2 * n - 1 - d;
    }
    seed.chars().nth(p - 1).unwrap()
}

fn construct_pass(crypto: &Crypto) -> String {
    let mut s = String::with_capacity(crypto.len);
    for p in crypto.start..(crypto.start + crypto.len) {
        let c = char_at(p, &crypto.seed);
        s.push(c);
    }
    s
}

pub fn part_one(input: &str) -> Option<String> {
    let crypto = parse(input).ok()?;
    Some(construct_pass(&crypto))
}

pub fn part_two(input: &str) -> Option<String> {
    let mut crypto = parse(input).ok()?;
    crypto.start += 100000000000000;
    Some(construct_pass(&crypto))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
