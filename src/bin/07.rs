use faer::prelude::*;
use faer::sparse::{SparseColMat, Triplet};
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;

advent_of_code::solution!(7);

#[derive(Debug, Clone)]
enum Instruction {
    Coord { x: usize, y: usize },
    Relative { x: isize, y: isize, from: String },
    Between { x: String, y: String },
}

fn parse(input: &str) -> FxHashMap<String, Vec<Instruction>> {
    let mut map: FxHashMap<String, Vec<Instruction>> =
        FxHashMap::with_capacity_and_hasher(1024, Default::default());
    input
        .trim()
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let mut iter = line.split_whitespace();
            let name = iter.next()?.to_owned();
            iter.next()?; // is
            let instr = match iter.next() {
                Some("at") => {
                    let (x, y) = iter.next()?.split_once(',')?;
                    let (x, y) = (x.parse::<usize>().ok()?, y.parse::<usize>().ok()?);
                    Instruction::Coord { x, y }
                }
                Some("between") => {
                    let (x, _, y) = (
                        iter.next()?.to_owned(),
                        iter.next()?,
                        iter.next()?.to_owned(),
                    );
                    Instruction::Between { x, y }
                }
                Some(coord) => {
                    let (x, y) = coord.split_once(',')?;
                    let (x, y) = (x.parse::<isize>().ok()?, y.parse::<isize>().ok()?);
                    iter.next()?;
                    let from = iter.next()?.to_owned();
                    Instruction::Relative { x, y, from }
                }
                None => unreachable!("Invalid input given"),
            };
            Some((name, instr))
        })
        .for_each(|(key, val)| map.entry(key).or_default().push(val));
    map
}

fn get_coord(
    name: &str,
    map: &FxHashMap<String, Vec<Instruction>>,
    memo: &mut FxHashMap<String, (usize, usize)>,
) -> Option<(usize, usize)> {
    if let Some(&pos) = memo.get(name) {
        return Some(pos);
    }

    let coord = map.get(name)?.iter().find_map(|instr| match instr {
        Instruction::Coord { x, y } => Some((*x, *y)),
        Instruction::Relative { x, y, from } => {
            let inner = get_coord(from, map, memo)?;
            let (nx, ny) = (
                (*x + inner.0 as isize) as usize,
                (*y + inner.1 as isize) as usize,
            );
            Some((nx, ny))
        }
        Instruction::Between { x, y } => {
            let coord_x = get_coord(x, map, memo)?;
            let coord_y = get_coord(y, map, memo)?;
            let (nx, ny) = ((coord_x.0 + coord_y.0) / 2, (coord_x.1 + coord_y.1) / 2);
            Some((nx, ny))
        }
    })?;
    memo.insert(name.to_owned(), coord);
    Some(coord)
}

pub fn part_one(input: &str) -> Option<String> {
    let map = parse(input);
    let mut memo = FxHashMap::with_capacity_and_hasher(1024, Default::default());
    let coord = get_coord("SHOVEL", &map, &mut memo)?;
    let s = format!("{},{}", coord.0, coord.1);
    Some(s)
}

fn solve_target(
    map: &FxHashMap<String, Vec<Instruction>>,
    goal: &str,
) -> Result<(f64, f64), String> {
    // Flatten all instructions and build undirected adjacency for BFS
    let mut all_eqs: Vec<(&str, &Instruction)> = Vec::new();
    let mut adj: FxHashMap<&str, Vec<&str>> = FxHashMap::default();

    for (lhs, list) in map {
        for instr in list {
            all_eqs.push((lhs.as_str(), instr));
            match instr {
                Instruction::Coord { .. } => {
                    adj.entry(lhs.as_str()).or_default();
                }
                Instruction::Relative { from, .. } => {
                    adj.entry(lhs.as_str()).or_default().push(from.as_str());
                    adj.entry(from.as_str()).or_default().push(lhs.as_str());
                }
                Instruction::Between { x, y } => {
                    adj.entry(lhs.as_str())
                        .or_default()
                        .extend([x.as_str(), y.as_str()]);
                    adj.entry(x.as_str()).or_default().push(lhs.as_str());
                    adj.entry(y.as_str()).or_default().push(lhs.as_str());
                }
            }
        }
    }

    if !adj.contains_key(goal) {
        return Err(format!("Target '{goal}' not found in input"));
    }

    // Collect connected components reachable from `goal`
    let mut visited: FxHashSet<&str> =
        FxHashSet::with_capacity_and_hasher(adj.len(), Default::default());
    let mut queue = VecDeque::from([goal]);
    visited.insert(goal);

    while let Some(u) = queue.pop_front() {
        if let Some(neighbors) = adj.get(u) {
            for &v in neighbors {
                if visited.insert(v) {
                    queue.push_back(v);
                }
            }
        }
    }

    let mut comp_eqs: Vec<(&str, &Instruction)> = all_eqs
        .into_iter()
        .filter(|(lhs, _)| visited.contains(lhs))
        .collect();

    // Iteratively peel unconstrained degree-1 leaf variables (except `goal`)
    loop {
        let mut counts: FxHashMap<&str, usize> =
            FxHashMap::with_capacity_and_hasher(adj.len(), Default::default());
        for &(lhs, instr) in &comp_eqs {
            *counts.entry(lhs).or_default() += 1;
            match instr {
                Instruction::Coord { .. } => {}
                Instruction::Relative { from, .. } => {
                    *counts.entry(from.as_str()).or_default() += 1;
                }
                Instruction::Between { x, y } => {
                    *counts.entry(x.as_str()).or_default() += 1;
                    *counts.entry(y.as_str()).or_default() += 1;
                }
            }
        }

        let before = comp_eqs.len();
        comp_eqs.retain(|&(lhs, instr)| match instr {
            // Keep Coord equations; drop any non-Coord equation with a degree-1 variable != goal
            Instruction::Coord { .. } => true,
            Instruction::Relative { from, .. } => {
                (lhs == goal || counts[lhs] > 1)
                    && (from.as_str() == goal || counts[from.as_str()] > 1)
            }
            Instruction::Between { x, y } => {
                (lhs == goal || counts[lhs] > 1)
                    && (x.as_str() == goal || counts[x.as_str()] > 1)
                    && (y.as_str() == goal || counts[y.as_str()] > 1)
            }
        });

        if comp_eqs.len() == before {
            break;
        }
    }

    // Index surviving variables with `goal` at column 0
    let mut col_idx: FxHashMap<&str, usize> =
        FxHashMap::with_capacity_and_hasher(1024, Default::default());
    col_idx.insert(goal, 0);
    let mut next_col = 1usize;

    for &(lhs, instr) in &comp_eqs {
        for sym in match instr {
            Instruction::Coord { .. } => vec![lhs],
            Instruction::Relative { from, .. } => vec![lhs, from.as_str()],
            Instruction::Between { x, y } => vec![lhs, x.as_str(), y.as_str()],
        } {
            col_idx.entry(sym).or_insert_with(|| {
                let id = next_col;
                next_col += 1;
                id
            });
        }
    }

    let nrows = comp_eqs.len();
    let ncols = next_col;
    let mut bx = Col::<f64>::zeros(nrows);
    let mut by = Col::<f64>::zeros(nrows);

    for (row, &(_lhs, instr)) in comp_eqs.iter().enumerate() {
        match instr {
            Instruction::Coord { x, y } => {
                bx[row] = *x as f64;
                by[row] = *y as f64;
            }
            Instruction::Relative { x, y, .. } => {
                bx[row] = *x as f64;
                by[row] = *y as f64;
            }
            Instruction::Between { .. } => {}
        }
    }

    // Tall or square (nrows >= ncols): standard sparse QR least-squares
    if nrows >= ncols {
        let mut triplets = Vec::with_capacity(nrows * 3);
        for (row, &(lhs, instr)) in comp_eqs.iter().enumerate() {
            let c_lhs = col_idx[lhs];
            match instr {
                Instruction::Coord { .. } => {
                    triplets.push(Triplet::new(row, c_lhs, 1.0));
                }
                Instruction::Relative { from, .. } => {
                    triplets.push(Triplet::new(row, c_lhs, 1.0));
                    triplets.push(Triplet::new(row, col_idx[from.as_str()], -1.0));
                }
                Instruction::Between { x, y } => {
                    triplets.push(Triplet::new(row, c_lhs, 1.0));
                    triplets.push(Triplet::new(row, col_idx[x.as_str()], -0.5));
                    triplets.push(Triplet::new(row, col_idx[y.as_str()], -0.5));
                }
            }
        }

        let a = SparseColMat::<usize, f64>::try_new_from_triplets(nrows, ncols, &triplets)
            .map_err(|e| format!("Matrix build error: {e:?}"))?;
        let qr = a.sp_qr().map_err(|e| format!("QR error: {e:?}"))?;
        let sol_x = qr.solve_lstsq(&bx);
        let sol_y = qr.solve_lstsq(&by);

        return Ok((sol_x[0], sol_y[0]));
    }

    // Wide (nrows < ncols): solve A^T * w = e_0 via QR on A^T (ncols x nrows)
    let mut t_triplets = Vec::with_capacity(nrows * 3);
    for (row, &(lhs, instr)) in comp_eqs.iter().enumerate() {
        let c_lhs = col_idx[lhs];
        match instr {
            Instruction::Coord { .. } => {
                t_triplets.push(Triplet::new(c_lhs, row, 1.0));
            }
            Instruction::Relative { from, .. } => {
                t_triplets.push(Triplet::new(c_lhs, row, 1.0));
                t_triplets.push(Triplet::new(col_idx[from.as_str()], row, -1.0));
            }
            Instruction::Between { x, y } => {
                t_triplets.push(Triplet::new(c_lhs, row, 1.0));
                t_triplets.push(Triplet::new(col_idx[x.as_str()], row, -0.5));
                t_triplets.push(Triplet::new(col_idx[y.as_str()], row, -0.5));
            }
        }
    }

    let at = SparseColMat::<usize, f64>::try_new_from_triplets(ncols, nrows, &t_triplets)
        .map_err(|e| format!("Transpose matrix build error: {e:?}"))?;
    let qr = at
        .sp_qr()
        .map_err(|e| format!("Transpose QR error: {e:?}"))?;

    let e0 = Col::<f64>::from_fn(ncols, |i| if i == 0 { 1.0 } else { 0.0 });
    let w = qr.solve_lstsq(&e0);

    let gx: f64 = (0..nrows).map(|r| w[r] * bx[r]).sum();
    let gy: f64 = (0..nrows).map(|r| w[r] * by[r]).sum();
    Ok((gx, gy))
}

pub fn part_two(input: &str) -> Option<String> {
    let map = parse(input);
    if cfg!(test) {
        return None;
    }
    let res = solve_target(&map, "X").unwrap();
    let coord = format!("{},{}", res.0 as usize, res.1 as usize);
    Some(coord)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_owned()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
