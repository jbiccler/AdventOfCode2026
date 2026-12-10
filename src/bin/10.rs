use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

use rustc_hash::{FxHashMap, FxHashSet};

advent_of_code::solution!(10);

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
struct Point {
    r: usize,
    c: usize,
}

struct Region {
    // next_tile[id][direction] gives the id of the next tile
    // if the move is impossible, then just returns id again i.e. no move
    pub next_tile: Vec<[usize; 4]>,
    // Vec of start IDs
    pub starts: Vec<usize>,
    // Vec[id] is true if shelter
    pub is_shelter: Vec<bool>,
    pub dist_to_shelter: Vec<usize>,
}

impl Region {
    fn from_str(input: &str) -> Self {
        let grid: Vec<&[u8]> = input
            .trim()
            .lines()
            .map(str::trim)
            .map(str::as_bytes)
            .collect();
        let nrows = grid.len();
        let ncols = grid.first().unwrap().len();
        let num_tiles = grid
            .iter()
            .map(|row| row.iter().filter(|&&c| c != b'#').count())
            .sum();

        // Maps to convert Points to ids and vice versa
        let mut coord_to_id: FxHashMap<Point, usize> =
            FxHashMap::with_capacity_and_hasher(2usize.pow(13), Default::default());
        let mut id_to_coord: FxHashMap<usize, Point> =
            FxHashMap::with_capacity_and_hasher(2usize.pow(13), Default::default());
        // Start positions of the robots and shelter locations
        let mut starts = Vec::with_capacity(24);
        let mut is_shelter = vec![false; num_tiles];
        for r in 0..nrows {
            for c in 0..ncols {
                let cell = grid[r][c];
                if cell != b'#' {
                    let id = id_to_coord.len();
                    coord_to_id.insert(Point { r, c }, id);
                    id_to_coord.insert(id, Point { r, c });
                    is_shelter[id] = cell == b'S';
                    if cell == b'@' {
                        starts.push(id);
                    }
                }
            }
        }
        // Precompute the 4-directional movements
        let mut next_tile: Vec<[usize; 4]> = vec![[0; 4]; num_tiles];
        let dirs: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for (id, coord) in id_to_coord.iter() {
            for (d_idx, (dr, dc)) in dirs.iter().enumerate() {
                let nr = coord.r.wrapping_add_signed(*dr);
                let nc = coord.c.wrapping_add_signed(*dc);
                let np = Point { r: nr, c: nc };
                if nr < nrows
                    && nc < ncols
                    && let Some(ni) = coord_to_id.get(&np)
                {
                    next_tile[*id][d_idx] = *ni;
                } else {
                    // Invalid move, robot stays on same index
                    next_tile[*id][d_idx] = *id;
                }
            }
        }
        // Distances from each valid square to shelter, BFS
        // Overkill for part 1
        let mut dist_to_shelter = vec![usize::MAX; num_tiles];
        let mut queue = VecDeque::with_capacity(2usize.pow(15));
        for (id, &shelter) in is_shelter.iter().enumerate() {
            if shelter {
                dist_to_shelter[id] = 0;
                queue.push_back(id);
            }
        }
        while let Some(curr) = queue.pop_front() {
            let d = dist_to_shelter[curr];
            for &nxt in next_tile[curr].iter() {
                if dist_to_shelter[nxt] == usize::MAX && nxt != curr {
                    dist_to_shelter[nxt] = d + 1;
                    queue.push_back(nxt);
                }
            }
        }
        Self {
            next_tile,
            starts,
            is_shelter,
            dist_to_shelter,
        }
    }
    fn heuristic(&self, state: &[usize], steps_so_far: usize) -> usize {
        // The group needs at least as many moves to go as the robot that is the farthest away
        state
            .iter()
            .map(|id| self.dist_to_shelter[*id])
            .max()
            .unwrap()
            + steps_so_far
    }

    fn broadcast(&self) -> Option<usize> {
        let mut heap = BinaryHeap::with_capacity(2usize.pow(16));
        let mut visited = FxHashSet::with_capacity_and_hasher(2usize.pow(16), Default::default());
        let mut starts = self.starts.clone();
        // Need to make the state unique
        // i.e. robots on ids 1,2 or 2,1 are equivalent
        starts.sort_unstable();
        let mut len = 0;

        let h0 = self.heuristic(&starts, 0);
        // heuristic, steps, state
        heap.push(Reverse((h0, 0usize, starts.clone())));
        visited.insert(starts);
        while let Some(Reverse((_h, steps, state))) = heap.pop() {
            // Goal / stop condition
            if state.iter().all(|&id| self.is_shelter[id]) {
                return Some(steps);
            }
            // Broadcast the directions
            for dir in 0..4 {
                let mut next_state: Vec<usize> =
                    state.iter().map(|&id| self.next_tile[id][dir]).collect();
                // Make unique
                next_state.sort_unstable();
                if visited.insert(next_state.clone()) {
                    let next_steps = steps + 1;
                    let h = self.heuristic(&next_state, next_steps);
                    heap.push(Reverse((h, next_steps, next_state.clone())));
                    if heap.len() > len {
                        len = heap.len();
                    }
                }
            }
        }
        None
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut total = 1;
    for paragraph in input.split("\n\n") {
        let region = Region::from_str(paragraph);
        total *= region
            .starts
            .iter()
            .map(|&id| region.dist_to_shelter[id])
            .sum::<usize>();
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut total = 1;
    for paragraph in input.split("\n\n") {
        let region = Region::from_str(paragraph);
        total *= region.broadcast()?;
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21 * 16 * 34));
    }
}
