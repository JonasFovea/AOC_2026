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
        .find(|(field, neighbors)| neighbors.len() == 2)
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

fn find_index(id: usize, grid: &Vec<Vec<usize>>) -> Option<(usize, usize)>{
    for y in 0..grid.len() {
        for x in 0..grid.len() {
            if grid[y][x] == id {
                return Some((x, y));
            }
        }
    }
    None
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
    // println!("\n=== Part 2 ===");
    //
    // fn part2<R: BufRead>(reader: R) -> Result<usize> {
    //     Ok(0)
    // }
    //
    // assert_eq!(0, part2(BufReader::new(TEST.as_bytes()))?);
    //
    // let input_file = BufReader::new(File::open(INPUT_FILE)?);
    // let result = time_snippet!(part2(input_file)?);
    // println!("Result = {}", result);
    //endregion

    Ok(())
}
