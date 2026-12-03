use rayon::prelude::*;
use std::fmt;
advent_of_code::solution!(3);

#[derive(Debug, Clone)]
struct Grid<T> {
    data: Vec<T>,
    nrows: usize,
    ncols: usize,
}

impl fmt::Display for Grid<bool> {
    // This trait requires `fmt` with this exact signature.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for r in 0..self.nrows {
            for c in 0..self.ncols {
                if self.data[r * self.ncols + c] {
                    write!(f, "#")?;
                } else {
                    write!(f, ".")?;
                }
            }
            // New line
            writeln!(f)?;
        }
        Ok(())
    }
}

impl<T: Copy> Grid<T> {
    fn valid_index(&self, r: usize, c: usize) -> bool {
        r < self.nrows && c < self.ncols
    }
    fn index(&self, r: usize, c: usize) -> Option<T> {
        if self.valid_index(r, c) {
            return Some(self.data[r * self.ncols + c]);
        }
        None
    }
}
impl Grid<bool> {
    fn get_trees_indices(&self) -> Vec<(usize, usize)> {
        self.data
            .iter()
            .enumerate()
            .filter_map(|(i, b)| match b {
                true => Some((i / self.ncols, i % self.ncols)),
                false => None,
            })
            .collect()
    }
}

fn parse(input: &str) -> Option<Grid<bool>> {
    let input = input.trim();
    let nrows = input.lines().count();
    let ncols = input.lines().next()?.len();
    let res: Vec<bool> = input
        .lines()
        .flat_map(|l| {
            l.chars().filter_map(|c| match c {
                '#' => Some(true),
                '.' => Some(false),
                _ => panic!("Malformed input"),
            })
        })
        .collect();
    Some(Grid {
        data: res,
        nrows,
        ncols,
    })
}

fn find_squares(grid: &Grid<bool>, r: usize, c: usize) -> Option<usize> {
    if !grid.index(r, c)? {
        return Some(0);
    }
    let mut counter = 0;
    // Just walk the current row till the end and scan for potential squares
    // Upper left corner is considered as the base point to construct the rest around
    for offset in 1..(grid.ncols - c) {
        if grid.index(r, c + offset).unwrap_or(false)
            && grid.index(r + offset, c).unwrap_or(false)
            && grid.index(r + offset, c + offset).unwrap_or(false)
        {
            counter += 1;
        }
    }
    Some(counter)
}

fn find_rotated_squares(grid: &Grid<bool>, r: usize, c: usize) -> Option<usize> {
    // Includes squares without rotation
    if !grid.index(r, c)? {
        return Some(0);
    }
    let mut counter = 0;
    // Top / upper left corner is considered as the base point to construct the rest around
    for total in 1..grid.ncols.min(grid.nrows - r) {
        for dy in total.saturating_sub(grid.ncols - 1 - c)..total.min(grid.nrows - r) {
            let dx = total - dy;
            if c < dy {
                break;
            }
            let (rr, rc) = (r + dy, c + dx);
            let (lr, lc) = (r + dx, c - dy);
            let (dr, dc) = (r + dy + dx, c + dx - dy);
            if grid.index(lr, lc).unwrap_or(false)
                && grid.index(rr, rc).unwrap_or(false)
                && grid.index(dr, dc).unwrap_or(false)
            {
                counter += 1;
            }
        }
    }
    Some(counter)
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = parse(input)?;
    let trees = grid.get_trees_indices();
    let counter: u64 = trees
        .into_par_iter()
        .map(|(r, c)| find_squares(&grid, r, c).unwrap_or(0) as u64)
        .sum();
    Some(counter)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = parse(input)?;
    let trees = grid.get_trees_indices();
    let counter: u64 = trees
        .into_par_iter()
        .map(|(r, c)| find_rotated_squares(&grid, r, c).unwrap_or(0) as u64)
        .sum();
    Some(counter)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_map_squares(map: &str, expected: u64) {
        let actual = part_one(map.trim()).unwrap();
        assert_eq!(actual, expected, "Failed for map:\n{}", map.trim());
    }

    #[test]
    fn one_square_maps() {
        assert_map_squares(
            r#"
#...#
.....
.....
.....
#...#
"#,
            1,
        );

        assert_map_squares(
            r#"
.#..#
.....
.....
.#..#
.....
"#,
            1,
        );

        assert_map_squares(
            r#"
.....
.....
.##..
.##..
.....
"#,
            1,
        );

        assert_map_squares(
            r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#,
            1,
        );
    }

    #[test]
    fn two_square_maps() {
        assert_map_squares(
            r#"
#..#
.##.
.##.
#..#
"#,
            2,
        );

        assert_map_squares(
            r#"
#...#
.....
..#.#
.....
#.#.#
"#,
            2,
        );

        assert_map_squares(
            r#"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"#,
            2,
        );

        assert_map_squares(
            r#"
.##..
.##.#
.....
#.##.
..##.
"#,
            2,
        );
    }

    #[test]
    fn five_and_thirty_square_maps() {
        assert_map_squares(
            r#"
#.#.#
.....
#.#.#
.....
#.#.#
"#,
            5,
        );

        assert_map_squares(
            r#"
#####
#####
#####
#####
#####
"#,
            30,
        );
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));

        assert_eq!(result, Some(30));
    }

    fn assert_map_rotated_squares(map: &str, expected: u64) {
        let actual = part_two(map.trim());
        assert_eq!(actual, Some(expected), "Failed for map:\n{}", map.trim());
    }

    #[test]
    fn rotated_one_square_maps() {
        assert_map_rotated_squares(
            r#"
#...#
.....
.....
.....
#...#
"#,
            1,
        );

        assert_map_rotated_squares(
            r#"
.#...
....#
.....
#....
...#.
"#,
            1,
        );

        assert_map_rotated_squares(
            r#"
..#..
.....
#...#
.....
..#..
"#,
            1,
        );

        assert_map_rotated_squares(
            r#"
....#..
.......
#......
.......
......#
.......
..#....
"#,
            1,
        );
    }

    #[test]
    fn rotated_six_square_maps() {
        assert_map_rotated_squares(
            r#"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"#,
            6,
        );

        assert_map_rotated_squares(
            r#"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"#,
            6,
        );
    }

    #[test]
    fn rotated_five_square_map() {
        assert_map_rotated_squares(
            r#"
#.###
.##.#
##.##
.#.#.
.##.#
"#,
            5,
        );
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(196));
    }
}
