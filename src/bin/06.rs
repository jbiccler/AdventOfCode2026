use std::collections::VecDeque;

use rustc_hash::{FxHashMap, FxHashSet};

advent_of_code::solution!(6);

fn parse(input: &str) -> FxHashMap<u64, FxHashSet<u64>> {
    let mut res: FxHashMap<u64, FxHashSet<u64>> =
        FxHashMap::with_capacity_and_hasher(2014, Default::default());
    input.trim().lines().for_each(|line| {
        let (from, tos) = line.split_once('-').unwrap();
        let from = from.parse::<u64>().unwrap();
        for to in tos.split(',') {
            let t = to.parse::<u64>().unwrap();
            res.entry(from).or_default().insert(t);
            res.entry(t).or_default().insert(from);
        }
    });
    res
}

fn nodes_dist_away(
    from: u64,
    dist: usize,
    nodes: &FxHashMap<u64, FxHashSet<u64>>,
) -> FxHashSet<u64> {
    let mut seen: FxHashSet<u64> = FxHashSet::with_capacity_and_hasher(512, Default::default());
    let mut queue = VecDeque::from([(from, 0)]);
    let mut res: FxHashSet<u64> = FxHashSet::with_capacity_and_hasher(512, Default::default());

    // bfs
    while let Some((i, d)) = queue.pop_front() {
        if !seen.insert(i) {
            continue;
        }
        for adj in nodes.get(&i).unwrap() {
            if d + 1 == dist {
                res.insert(*adj);
            } else if d + 1 < dist {
                queue.push_back((*adj, d + 1));
            }
        }
    }
    res
}

fn dist_to_node(from: u64, to: u64, nodes: &FxHashMap<u64, FxHashSet<u64>>) -> usize {
    let mut seen: FxHashSet<u64> = FxHashSet::with_capacity_and_hasher(512, Default::default());
    let mut queue = VecDeque::from([(from, 0)]);
    // bfs
    while let Some((i, d)) = queue.pop_front() {
        if i == to {
            return d;
        }
        if !seen.insert(i) {
            continue;
        }
        for adj in nodes.get(&i).unwrap() {
            queue.push_back((*adj, d + 1));
        }
    }
    0
}

fn coords_dist_away(point: (isize, isize), d: usize) -> FxHashSet<(isize, isize)> {
    let mut res = FxHashSet::with_capacity_and_hasher(d * 4, Default::default());
    for x in 0..=(d as isize) {
        let y = d as isize - x;
        res.insert((point.0 + x, point.1 + y));
        res.insert((point.0 + x, point.1 - y));
        res.insert((point.0 - x, point.1 + y));
        res.insert((point.0 - x, point.1 - y));
    }
    res
}

fn generate_and_intersect_coords(
    idxs: &[u64],
    coords: &[(isize, isize)],
    target: u64,
    map: &FxHashMap<u64, FxHashSet<u64>>,
) -> FxHashSet<(isize, isize)> {
    idxs.iter()
        .zip(coords.iter())
        .map(|(i, coord)| {
            let d = dist_to_node(*i, target, map);
            coords_dist_away(*coord, d)
        })
        .reduce(|acc, e| acc.intersection(&e).copied().collect())
        .unwrap()
}

pub fn part_one(input: &str) -> Option<u64> {
    let parsed = parse(input);
    let corners: Vec<u64> = parsed
        .iter()
        .filter_map(|(key, val)| match val.len() {
            2 => Some(*key),
            _ => None,
        })
        .collect();
    debug_assert!(corners.len() == 4);
    // e.g. 5x5 square, center is 4 positions away from corner
    let target_dist = parsed.len().isqrt() - 1;
    // Collect nodes that are target_dist away from corners and find the intersection
    let center = corners
        .iter()
        .map(|&c| nodes_dist_away(c, target_dist, &parsed))
        .reduce(|acc, e| acc.intersection(&e).copied().collect())
        .unwrap();
    Some(center.into_iter().next().unwrap())
}

pub fn part_two(input: &str) -> Option<String> {
    let map = parse(input);
    let mut idxs = vec![1, 2, 3];
    let mut base: Vec<(isize, isize)> = if cfg!(test) {
        vec![(11, 20), (10, 22), (12, 20)]
    } else {
        vec![(47, 30), (29, 59), (56, 35)]
    };
    let target = if cfg!(test) { 7 } else { 2026 };
    let mut res = generate_and_intersect_coords(&idxs, &base, target, &map);

    // Nodes 1,2,3 don't uniquely define 2026
    // Find additional nodes that makes it unique,
    // i.e. find a node for which there exists only one coordinate
    // that lies d1,d2,d3 distance away from respectively nodes 1,2,3 (or more depending on length
    // of idxs/base)
    if res.len() != 1 {
        let mut keys = map.keys().copied();
        while res.len() != 1 {
            let k = keys.next()?;
            if idxs.contains(&k) || k == target {
                continue;
            }
            let attempt = generate_and_intersect_coords(&idxs, &base, k, &map);
            if attempt.len() == 1 {
                // Nodes in base uniquely define single node of attempt at new_coord
                let new_coord = attempt.iter().next()?.to_owned();
                base.push(new_coord);
                idxs.push(k);

                // Update res to recheck if we now have a single coord in res
                let d = dist_to_node(k, target, &map);
                let candidates = coords_dist_away(new_coord, d);
                res = res.intersection(&candidates).copied().collect();
            }
        }
    }
    let coord = res.iter().next()?;
    Some(format!("{},{}", coord.0, coord.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("12,22".to_owned()));
    }
}
