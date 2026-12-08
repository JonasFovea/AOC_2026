use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use itertools::Itertools;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;
use std::sync::LazyLock;
use vecmath::{vec2_add, vec2_scale, vec2_sub, Vector2};

const DAY: &str = "06";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

static INSTRUCTION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)-([\d,]+)").unwrap());

fn build_grid<R: BufRead>(reader: R, center_only: bool) -> Vec<Vec<usize>> {
    let connections = reader.lines().map(|l| {
        let line = l.unwrap();
        let cap = INSTRUCTION_RE.captures(&line).unwrap();
        let from = usize::from_str(&cap[1]).unwrap();
        let to = cap[2]
            .split(",")
            .map(|x| usize::from_str(x).unwrap())
            .collect_vec();
        (from, to)
    });
    let mut map = HashMap::new();
    for (from, to) in connections {
        let entry = map.entry(from).or_insert(HashSet::new());
        entry.extend(&to);
        for target in &to {
            let entry = map.entry(*target).or_insert(HashSet::new());
            entry.insert(from);
        }
    }
    let corner = map
        .iter()
        .find(|(_field, neighbors)| neighbors.len() == 2)
        .unwrap();
    let size = map.len().isqrt();
    let mut grid = vec![vec![0; size]; size];
    grid[0][0] = *corner.0;
    for x in 1..size {
        let prev = grid[0][x - 1];
        let neighbors = map.get(&prev).unwrap();
        let next = neighbors
            .iter()
            .find(|n| map.get(n).unwrap().len() <= 3 && !grid[0].contains(n))
            .unwrap();
        grid[0][x] = *next;
    }
    for y in 1..size {
        let prev = grid[y - 1][0];
        let neighbors = map.get(&prev).unwrap();
        let next = neighbors
            .iter()
            .find(|n| {
                map.get(n).unwrap().len() <= 3 && !grid[0..y].iter().any(|row| row.contains(n))
            })
            .unwrap();
        grid[y][0] = *next;
    }
    let end = if center_only { size / 2 + 1 } else { size };
    for y in 1..end {
        for x in 1..end {
            let above = grid[y - 1][x];
            let left = grid[y][x - 1];
            let above_left = grid[y - 1][x - 1];
            let next = map
                .get(&above)
                .unwrap()
                .intersection(map.get(&left).unwrap())
                .find(|x| **x != above_left)
                .unwrap();
            grid[y][x] = *next;
        }
    }
    grid
}

fn find_index(id: usize, grid: &Vec<Vec<usize>>) -> Option<(usize, usize)> {
    for y in 0..grid.len() {
        for x in 0..grid.len() {
            if grid[y][x] == id {
                return Some((x, y));
            }
        }
    }
    None
}

pub fn map_point(
    index_1: Vector2<f64>,
    index_2: Vector2<f64>,
    index_3: Vector2<f64>,
    index_target: Vector2<f64>,
    pos1: Vector2<f64>,
    pos2: Vector2<f64>,
    pos3: Vector2<f64>,
) -> Option<Vector2<f64>> {

    let u = vec2_sub(index_2, index_1);
    let v = vec2_sub(index_3, index_1);
    let w = vec2_sub(index_target, index_1);

    let det = u[0] * v[1] - u[1] * v[0];
    if det.abs() < 1e-12 {
        return None;
    }

    let s = (w[0] * v[1] - w[1] * v[0]) / det;
    let t = (u[0] * w[1] - u[1] * w[0]) / det;

    let pos_u = vec2_sub(pos2, pos1);
    let pos_v = vec2_sub(pos3, pos1);

    let step_u = vec2_scale(pos_u, s);
    let step_v = vec2_scale(pos_v, t);
    let pos_target = vec2_add(pos1, vec2_add(step_u, step_v));

    Some(pos_target)
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let grid = build_grid(reader, true);
        let size = grid.len();
        let answer = grid[size / 2][size / 2];
        Ok(answer)
    }
    assert_eq!(6, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R, pos1: (usize, usize), pos2: (usize, usize), pos3: (usize, usize), target: usize) -> Result<(usize, usize)> {
        let grid = build_grid(reader, false);

        let index_1 = find_index(1, &grid).unwrap();
        let index_1 = Vector2::from([index_1.0 as f64, index_1.1 as f64]);

        let index_2 = find_index(2, &grid).unwrap();
        let index_2 = Vector2::from([index_2.0 as f64, index_2.1 as f64]);

        let index_3 = find_index(3, &grid).unwrap();
        let index_3 = Vector2::from([index_3.0 as f64, index_3.1 as f64]);

        let index_target = find_index(target, &grid).unwrap();
        let index_target = Vector2::from([index_target.0 as f64, index_target.1 as f64]);

        let pos1 = Vector2::from([pos1.0 as f64, pos1.1 as f64]);
        let pos2 = Vector2::from([pos2.0 as f64, pos2.1 as f64]);
        let pos3 = Vector2::from([pos3.0 as f64, pos3.1 as f64]);

        let pos_target = map_point(index_1, index_2, index_3, index_target, pos1, pos2, pos3).unwrap();

        Ok((pos_target[0] as usize, pos_target[1] as usize))
    }

    assert_eq!((12, 22), part2(BufReader::new(TEST.as_bytes()), (11, 20), (10, 22), (12, 20), 7)?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file, (47,30), (29,59), (56,35), 2026)?);
    println!("Result = {:?}", result);
    //endregion

    Ok(())
}
