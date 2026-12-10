use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

use rayon::prelude::*;
use rustc_hash::FxHashSet;

advent_of_code::solution!(10);

const MAX_ROBOTS: usize = 24;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
struct Point {
    r: usize,
    c: usize,
}

struct Region {
    // next_tile[id][direction] gives the id of the next tile
    // if the move is impossible, then just returns id again i.e. no move
    pub next_tile: Vec<[u16; 4]>,
    // Vec of start IDs
    pub starts: Vec<u16>,
    // Vec[id] is true if shelter
    pub is_shelter: Vec<bool>,
    pub dist_to_shelter: Vec<u16>,
    pub nrobots: usize,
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
        let mut coord_to_id = vec![u16::MAX; nrows * ncols];
        let mut id_to_coord = Vec::with_capacity(num_tiles);
        // Start positions of the robots and shelter locations
        let mut starts = Vec::with_capacity(24);
        let mut is_shelter = vec![false; num_tiles];
        for r in 0..nrows {
            for c in 0..ncols {
                let cell = grid[r][c];
                if cell != b'#' {
                    let id = id_to_coord.len();
                    coord_to_id[r * ncols + c] = id as u16;
                    id_to_coord.push(Point { r, c });
                    is_shelter[id] = cell == b'S';
                    if cell == b'@' {
                        starts.push(id as u16);
                    }
                }
            }
        }
        // Precompute the 4-directional movements
        let mut next_tile: Vec<[u16; 4]> = vec![[0; 4]; num_tiles];
        let dirs: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
        for (id, &coord) in id_to_coord.iter().enumerate() {
            for (d_idx, (dr, dc)) in dirs.iter().enumerate() {
                let nr = coord.r.wrapping_add_signed(*dr);
                let nc = coord.c.wrapping_add_signed(*dc);
                if nr < nrows
                    && nc < ncols
                    && let ni = coord_to_id[nr * ncols + nc]
                    && ni < u16::MAX
                {
                    next_tile[id][d_idx] = ni;
                } else {
                    // Invalid move, robot stays on same index
                    next_tile[id][d_idx] = id as u16;
                }
            }
        }
        // Distances from each valid square to shelter, BFS
        // Overkill for part 1
        let mut dist_to_shelter = vec![u16::MAX; num_tiles];
        let mut queue = VecDeque::with_capacity(2usize.pow(15));
        for (id, &shelter) in is_shelter.iter().enumerate() {
            if shelter {
                dist_to_shelter[id] = 0;
                queue.push_back(id as u16);
            }
        }
        while let Some(curr) = queue.pop_front() {
            let curr_usize = curr as usize;
            let d = dist_to_shelter[curr_usize];
            for &nxt in next_tile[curr_usize].iter() {
                let nxt_usize = nxt as usize;
                if dist_to_shelter[nxt_usize] == u16::MAX && nxt != curr {
                    dist_to_shelter[nxt_usize] = d + 1;
                    queue.push_back(nxt);
                }
            }
        }
        let nrobots = starts.len();
        Self {
            next_tile,
            starts,
            is_shelter,
            dist_to_shelter,
            nrobots,
        }
    }
    fn heuristic(&self, state: &[u16], steps_so_far: usize) -> usize {
        // The group needs at least as many moves to go as the robot that is the farthest away
        state
            .iter()
            .map(|id| self.dist_to_shelter[*id as usize])
            .max()
            .unwrap() as usize
            + steps_so_far
    }

    fn broadcast(&self) -> Option<usize> {
        let n = self.nrobots;
        let mut starts = [0u16; MAX_ROBOTS];
        starts[..self.starts.len()].copy_from_slice(&self.starts);
        // Need to make the state unique
        // i.e. robots on ids 1,2 or 2,1 are equivalent
        starts[..n].sort_unstable();

        let mut heap = BinaryHeap::with_capacity(1 << 16);
        let mut visited = FxHashSet::with_capacity_and_hasher(1 << 16, Default::default());

        let h0 = self.heuristic(&starts[..n], 0);
        // heuristic, steps, state
        heap.push(Reverse((h0, 0usize, starts)));
        visited.insert(starts);
        while let Some(Reverse((_h, steps, state))) = heap.pop() {
            // Goal / stop condition
            if state[..n].iter().all(|&id| self.is_shelter[id as usize]) {
                return Some(steps);
            }
            // Broadcast the directions
            for dir in 0..4 {
                let mut next_state = state; // copy
                for i in 0..n {
                    next_state[i] = self.next_tile[state[i] as usize][dir];
                }
                // Make unique
                next_state[..n].sort_unstable();
                if visited.insert(next_state) {
                    let next_steps = steps + 1;
                    let h = self.heuristic(&next_state[..n], next_steps);
                    heap.push(Reverse((h, next_steps, next_state)));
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
            .map(|&id| region.dist_to_shelter[id as usize] as usize)
            .sum::<usize>();
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<usize> {
    let paragraphs: Vec<&str> = input.split("\n\n").collect();
    let mins: Vec<Option<usize>> = paragraphs
        .par_iter()
        .map(|p| Region::from_str(p).broadcast())
        .collect();
    let total = mins.into_iter().try_fold(1usize, |acc, x| Some(acc * x?))?;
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
