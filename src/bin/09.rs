use std::collections::VecDeque;
use std::fmt;

advent_of_code::solution!(9);

// Every non-`#` cell must become a trace piece, and every trace connects in
// exactly two of its four directions. Instead of guessing whole pieces, the
// solver reasons about individual *edges* between adjacent cells.
//
// Each direction of each cell is in one of three states:
//   * YES      – this edge is part of the final loop,
//   * NO       – this edge is known not to be part of the loop,
//   * unknown  – not decided yet.

// Row and col deltas
// Up, down, left, right
const DR: [isize; 4] = [-1, 1, 0, 0];
const DC: [isize; 4] = [0, 0, -1, 1];
// Indexing for finding the opposite direction
// Up <-> down, right <-> left
const OPPOSITE: [usize; 4] = [1, 0, 3, 2];
// Bit value for each direction for the per cell yes/no masks
// e.g. up is bit 1 set, right would be 4 bit set = 8;
const BIT: [u8; 4] = [1, 2, 4, 8];

/// The returned mask has a bit set for every direction the tile connects in.
/// `None` means the cell is not a known shape (a damaged `.` cell or an
/// obstruction), so its bits must be derived by propagation instead.
fn tile_mask(c: char) -> Option<u8> {
    match c {
        '|' => Some(1 | 2), // up + down
        '-' => Some(4 | 8), // left + right
        'F' => Some(2 | 8), // down + right
        '7' => Some(2 | 4), // down + left
        'L' => Some(1 | 8), // up + right
        'J' => Some(1 | 4), // up + left
        _ => None,
    }
}

/// Returns the base print time for scoring (excluding position factor)
fn base_time(mask: u8) -> u64 {
    match mask {
        3 => 2,  // |
        12 => 3, // -
        10 => 5, // F
        6 => 7,  // 7
        9 => 11, // L
        5 => 13, // J
        _ => 0,
    }
}

/// Reverse mask for printing
fn mask_to_char(mask: u8) -> char {
    match mask {
        3 => '|',
        12 => '-',
        10 => 'F',
        6 => '7',
        9 => 'L',
        5 => 'J',
        _ => '.',
    }
}

struct Solver {
    nrows: usize,
    ncols: usize,
    /// Row major cells
    cells: Vec<char>,
    /// Per-cell YES mask: a set bit means that direction's edge is in the loop.
    /// For a finished cell this mask is exactly the trace shape.
    yes: Vec<u8>,
    /// Per-cell NO mask: a set bit means that direction's edge is ruled out.
    /// Sources are grid borders, adjacent obstructions, completed cells, and
    /// (in part 2) premature loop closures. `yes` and `no` are always disjoint.
    no: Vec<u8>,

    /// The YES edges always form a collection of simple paths (until the final
    /// cycle closes). `ends[x]` maps a path *endpoint* to the other endpoint of
    /// the same path. For interior cells the entry is stale and unused, because
    /// interior cells already have degree 2 and can never be extended.
    ends: Vec<usize>,

    /// Length in cells of the path whose endpoint this entry belongs to.
    /// Only the values at endpoints are kept up to date.
    sizes: Vec<usize>,

    /// Worklist of cell indices whose constraints may have changed.
    work: VecDeque<usize>,

    /// Number of non-`#` cells
    /// Used to decide when closing a cycle is legal in part 2.
    total: usize,

    /// Toggle for part 2 constraint.
    enforce_single_loop: bool,
}

impl fmt::Display for Solver {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for r in 0..self.nrows {
            for c in 0..self.ncols {
                let i = self.idx(r, c);
                let char = if self.cells[i] == '#' {
                    '#'
                } else {
                    mask_to_char(self.yes[i])
                };
                write!(f, "{}", char)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Solver {
    fn new(input: &str, enforce_single_loop: bool) -> Option<Self> {
        let lines: Vec<&str> = input.trim().lines().map(str::trim).collect();
        let nrows = lines.len();
        let ncols = lines.first()?.len();
        // Rectangular grids only
        if lines.iter().any(|l| l.len() != ncols) {
            return None;
        }
        let cells: Vec<char> = lines.iter().flat_map(|line| line.chars()).collect();

        let total = cells.iter().filter(|&&c| c != '#').count();
        let n = nrows * ncols;

        let mut solver = Self {
            nrows,
            ncols,
            cells,
            // yes and no bit sets per cell
            yes: vec![0; n],
            no: vec![0; n],

            // Initially each path is only one cell, itself.
            // Hence, the end point is itself
            ends: (0..n).collect(),
            sizes: vec![1; n],
            work: VecDeque::with_capacity(n),
            total,
            enforce_single_loop,
        };
        solver.init();
        solver.run();
        Some(solver)
    }

    fn idx(&self, r: usize, c: usize) -> usize {
        r * self.ncols + c
    }

    fn in_bounds(&self, r: isize, c: isize) -> Option<(usize, usize)> {
        if r < 0 || c < 0 || r as usize >= self.nrows || c as usize >= self.ncols {
            return None;
        }
        Some((r as usize, c as usize))
    }
    /// Mark a particular direction of a cell as not connected
    fn set_no(&mut self, r: usize, c: usize, d: usize) {
        self.set_edge(r, c, d, false);
    }
    /// Mark a particular direction of a cell as connected
    fn set_yes(&mut self, r: usize, c: usize, d: usize) {
        self.set_edge(r, c, d, true);
    }

    fn set_edge(&mut self, r: usize, c: usize, d: usize, is_yes: bool) {
        let i = self.idx(r, c);
        if self.cells[i] == '#' {
            return;
        }
        let bit = BIT[d];
        // Edge was already decided
        if self.yes[i] & bit != 0 || self.no[i] & bit != 0 {
            return;
        }
        if is_yes {
            self.yes[i] |= bit;
        } else {
            self.no[i] |= bit;
        }
        // Edge logic was updated so requeue
        self.work.push_back(i);

        // Fetch neighbour
        let nr = r as isize + DR[d];
        let nc = c as isize + DC[d];
        // Bounds check
        let Some((nr, nc)) = self.in_bounds(nr, nc) else {
            // Out of bounds
            return;
        };
        let j = self.idx(nr, nc);
        if self.cells[j] == '#' {
            // Obstruction
            return;
        }
        // Mirror the decision onto the neighbour by using the opposite direction
        let od = OPPOSITE[d];
        let obit = BIT[od];
        if self.yes[j] & obit != 0 || self.no[j] & obit != 0 {
            return;
        }
        if is_yes {
            self.yes[j] |= obit;
        } else {
            self.no[j] |= obit;
        }
        self.work.push_back(j);
        // Update path extends if necessary
        if is_yes {
            self.merge(i, j);
        }
    }

    fn merge(&mut self, u: usize, v: usize) {
        // Note only ends are updated, intermediary elements of path remain untouched / stale
        let eu = self.ends[u];
        let ev = self.ends[v];
        // Closed path
        if eu == v {
            return;
        }
        // Join: eu and ev becoming the new ends,
        // the now interior ends u and v remain untouched
        let new_size = self.sizes[u] + self.sizes[v];
        self.ends[eu] = ev;
        self.ends[ev] = eu;
        self.sizes[eu] = new_size;
        self.sizes[ev] = new_size;

        // We are not allowed to add an edge between 2 orthogonally adjacent cells,
        // as that would close a loop that we can never return to.
        // This is only allowed during part 2 for the very final connection.
        if self.enforce_single_loop && new_size < self.total {
            // col and row indices for eu and ev;
            let (ur, uc) = (eu / self.ncols, eu % self.ncols);
            let (vr, vc) = (ev / self.ncols, ev % self.ncols);

            // Check direction, if cells are adjacent, forbid it.
            // Note set_no mirrors decision on the neighbour already
            if ur == vr {
                if uc + 1 == vc {
                    // Not allowed to right
                    self.set_no(ur, uc, 3) // eu -> right -> ev
                } else if vc + 1 == uc {
                    // Not allowed to left
                    self.set_no(ur, uc, 2) // eu -> left -> ev
                }
            } else if uc == vc {
                if ur + 1 == vr {
                    // Not allowed to down
                    self.set_no(ur, uc, 1) // eu -> down -> ev
                } else if vr + 1 == ur {
                    // Not allowed to up
                    self.set_no(ur, uc, 0) // eu -> up -> ev
                }
            }
        }
    }

    fn score(&self) -> u64 {
        let mut total = 0u64;
        for r in 0..self.nrows {
            for c in 0..self.ncols {
                let i = self.idx(r, c);
                if self.cells[i] == '#' {
                    continue;
                }
                total += base_time(self.yes[i]) * (1 + r as u64 + 1000 * c as u64);
            }
        }
        total
    }

    /// Sets up the solver for known facts
    /// 1. An edge leaving the grid or running into an obstruction is NO
    /// 2. A printed, known trace character fixes all four of its directions
    fn init(&mut self) {
        for r in 0..self.nrows {
            for c in 0..self.ncols {
                let i = self.idx(r, c);
                if self.cells[i] == '#' {
                    continue;
                }
                // 1. Borders and obstructions
                for d in 0..4 {
                    let nr = r as isize + DR[d];
                    let nc = c as isize + DC[d];
                    let bound = self.in_bounds(nr, nc);
                    match bound {
                        Some((nr, nc)) => {
                            if self.cells[self.idx(nr, nc)] == '#' {
                                self.set_no(r, c, d);
                            }
                        }
                        None => self.set_no(r, c, d), // Out of bounds
                    }
                }
                // 2. Known tiles set their four directions
                if let Some(mask) = tile_mask(self.cells[i]) {
                    for d in 0..4 {
                        if mask & BIT[d] != 0 {
                            self.set_yes(r, c, d);
                        } else {
                            self.set_no(r, c, d);
                        }
                    }
                }
            }
        }
    }

    fn run(&mut self) {
        while let Some(key) = self.work.pop_front() {
            let r = key / self.ncols;
            let c = key % self.ncols;
            // Should never be enqueued but guard anyway
            if self.cells[key] == '#' {
                continue;
            }
            let yes = self.yes[key];
            let no = self.no[key];

            // yes and no are disjoint
            // So the complement is exactly the unknown edges
            // 15 = 0b1111
            let unknown = 0b1111 & !(yes | no);
            if unknown == 0 {
                // Fully determined cell
                continue;
            }
            if yes.count_ones() == 2 {
                // Trace already has its two connections
                for d in 0..4 {
                    if unknown & BIT[d] != 0 {
                        self.set_no(r, c, d);
                    }
                }
            } else if no.count_ones() == 2 {
                // Two directions remain possible
                for d in 0..4 {
                    if unknown & BIT[d] != 0 {
                        self.set_yes(r, c, d);
                    }
                }
            }
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let solver = Solver::new(input, false)?;
    Some(solver.score())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(Solver::new(input, true)?.score())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(662985));
    }
}
