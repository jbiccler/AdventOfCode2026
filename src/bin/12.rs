use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use rayon::prelude::*;

advent_of_code::solution!(12, 1);

/// 0=N, 1=E, 2=S, 3=W;
type Ports = [[usize; 4]; 4];

const INF: usize = usize::MAX / 2;

#[derive(Debug, Clone)]
struct Room {
    name: char,
    rec: Vec<Vec<u8>>,
    ports: Ports,
}

/// Coordinates (row, col) of the four openings, on the middle of each side.
/// Order matches the port indices: 0=N, 1=E, 2=S, 3=W.
fn port_cells(n: usize) -> [(usize, usize); 4] {
    let m = n / 2;
    [(0, m), (m, n - 1), (n - 1, m), (m, 0)]
}

/// BFS to find the port distances
fn compute_ports(mundane: &[Vec<bool>]) -> Ports {
    let n = mundane.len();
    let cells = port_cells(n);
    let mut ports = [[INF; 4]; 4];

    for (from, &(sr, sc)) in cells.iter().enumerate() {
        if !mundane[sr][sc] {
            continue;
        }
        let mut dist = vec![vec![INF; n]; n];
        dist[sr][sc] = 0;
        let mut queue = VecDeque::with_capacity(n * n);
        queue.push_back((sr, sc));

        while let Some((r, c)) = queue.pop_front() {
            let d = dist[r][c];
            for (dr, dc) in [(0isize, 1isize), (0, -1), (1, 0), (-1, 0)] {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr >= 0 && nc >= 0 && nr < n as isize && nc < n as isize {
                    let nr = nr as usize;
                    let nc = nc as usize;
                    if mundane[nr][nc] && dist[nr][nc] == INF {
                        dist[nr][nc] = d + 1;
                        queue.push_back((nr, nc));
                    }
                }
            }
        }
        for (to, &(tr, tc)) in cells.iter().enumerate() {
            ports[from][to] = dist[tr][tc];
        }
    }
    ports
}

fn parse(input: &str) -> Vec<Room> {
    input
        .split("\n\n\n")
        .map(|room| {
            let mut iter = room.split("\n\n");
            let name = iter.next().unwrap().chars().nth(6).unwrap();
            let rec: Vec<Vec<u8>> = iter
                .next()
                .unwrap()
                .lines()
                .map(|line| line.trim().as_bytes().to_vec())
                .collect();
            let mundane: Vec<Vec<bool>> = iter
                .next()
                .unwrap()
                .lines()
                .map(|line| line.trim().chars().map(|c| c == '.').collect())
                .collect();
            let ports = compute_ports(&mundane);
            Room { name, rec, ports }
        })
        .collect()
}

/// Runs the recursion step of a particular room's recursion template
/// Given the childern Port matrices and an index flat map to retreive children rooms
/// Returns the 4x4 Port matrix
fn compose(rec: &[Vec<u8>], child: &[Ports], idx: &[usize; 256]) -> Ports {
    let n = rec.len(); // 5 (example) or 19 (input)
    let m = n / 2; // center idx of each side
    // Every cell of the parent effectively has 4 edges.
    // Each node is modeled as the current (row, col, port)
    // Inside a child the consts are already calculated in the child's matrix.
    // Moving from one child to another implies the unit cost of 1.
    let nodes = n * n * 4;
    // Node index for flat vec: (child row = i, child col = j, port = p)
    let node = |i: usize, j: usize, p: usize| (i * n + j) * 4 + p;

    // Ports of the composed block
    // In order N,E,S,W
    let ports = [
        node(0, m, 0),     // N
        node(m, n - 1, 1), // E
        node(n - 1, m, 2), // S
        node(m, 0, 3),     // W
    ];
    let mut matrix = [[INF; 4]; 4];
    // Reused
    let mut dist = vec![INF; nodes];
    // Reused
    let mut heap: BinaryHeap<Reverse<(usize, usize)>> = BinaryHeap::new();

    // Row 3 comes from symmetry.
    for from in 0..3 {
        // Symmetric
        for q in 0..from {
            matrix[from][q] = matrix[q][from];
        }
        matrix[from][from] = 0;
        // We only need to calculate the ports we have not visited yet.
        let mut pending = [false; 4];
        for q in (from + 1)..4 {
            pending[q] = true;
        }
        let mut left = 3 - from;
        // Dijkstra
        let src = ports[from];
        dist.fill(INF);
        dist[src] = 0;
        heap.clear();
        heap.push(Reverse((0usize, src)));

        while let Some(Reverse((d, u))) = heap.pop() {
            if d > dist[u] {
                // Already have a shorter path
                continue;
            }
            // Some early exit optimization
            for q in (from + 1)..4 {
                if pending[q] && ports[q] == u {
                    matrix[from][q] = d;
                    pending[q] = false;
                    left -= 1;
                }
            }
            if left == 0 {
                break; // All ports have been found
            }
            // Reconstruct indices
            let i = u / (n * 4); // Child row
            let j = (u / 4) % n; // Child col
            let p = u % 4; // Port
            let c_idx = idx[rec[i][j] as usize]; // Room index of child
            // Moves inside the child, i.e. going from one port to another port within a given row,col (child)
            // (i.j,p) -> (i,j,q);
            // Fetch the precomputed cost inside the child to go from port p to port q
            for q in 0..4 {
                // Cost for p to q
                let w = child[c_idx][p][q];
                // If valid move
                if q != p && w != INF {
                    // Index you would end up at going through port q
                    let v = node(i, j, q);
                    if d + w < dist[v] {
                        dist[v] = d + w;
                        heap.push(Reverse((d + w, v)));
                    }
                }
            }
            // Step through a door to adjacent child, i.e. move from a certain
            // (row,col) to a neighbouring cell by going through a particular door combination
            // This means stepping from one child to another and costs 1
            let door = match p {
                1 if j + 1 < n => Some(node(i, j + 1, 3)), // E -> W
                3 if j > 0 => Some(node(i, j - 1, 1)),     // W -> E
                2 if i + 1 < n => Some(node(i + 1, j, 0)), // S -> N
                0 if i > 0 => Some(node(i - 1, j, 2)),     // N -> S
                _ => None,                                 // Invalid / out of bounds
            };
            if let Some(v) = door
                && d + 1 < dist[v]
            {
                dist[v] = d + 1;
                heap.push(Reverse((d + 1, v)));
            }
        }
    }
    // Row 3 symmetry
    matrix[3] = [matrix[0][3], matrix[1][3], matrix[2][3], 0];
    matrix
}

pub fn part_one(input: &str) -> Option<usize> {
    let rooms = parse(input);
    let mut cur: Vec<Ports> = rooms.iter().map(|r| r.ports).collect();
    // Index vector instead of hashmap for going from room.name -> room in vector of Ports;
    let mut idx = [usize::MAX; 256];
    for (i, r) in rooms.iter().enumerate() {
        idx[r.name as usize] = i;
    }
    for _ in 0..9 {
        cur = rooms
            .par_iter()
            .map(|r| compose(&r.rec, &cur, &idx))
            .collect();
    }
    let t = idx['T' as usize];
    let answer = cur[t][3][1]; // W->E
    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
