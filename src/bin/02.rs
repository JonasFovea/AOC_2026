use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::iter;

const DAY: &str = "02";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
obbvb
";

const TEST2: &str = "\
rybryb
";

fn prepare_cost_map(chars: &[char]) -> HashMap<(char, char), usize> {
    let mut map = HashMap::with_capacity(chars.len() * chars.len());

    for i in 0..chars.len() {
        for j in 0..chars.len() {
            let start_idx = i;
            let end_idx = (i + j) % chars.len();
            let distance = if j == 0 { chars.len() } else { j };
            map.insert((chars[start_idx], chars[end_idx]), distance);
        }
    }

    map
}

fn n_farest(color: char, colors: &[char], n: usize) -> char {
    let current_idx = colors.iter().position(|x| *x == color).unwrap() as isize;
    let mut next_idx: isize = current_idx - n as isize;
    if next_idx < 0 {
        next_idx += colors.len() as isize;
    }
    colors[next_idx as usize]
}

fn rearrange(program: &[char], colors: &[char]) -> Vec<char> {
    let mut output = Vec::with_capacity(program.len());

    let mut counts: HashMap<&char, usize> = HashMap::with_capacity(colors.len());
    for color in program {
        *counts.entry(color).or_insert(0) += 1;
    }

    let mut used: HashSet<char> = HashSet::with_capacity(colors.len());
    let mut current = 'r';
    while used.len() < counts.len() {
        'next_color: for i in 0..colors.len() {
            let farest = n_farest(current, colors, i);
            if used.contains(&farest) {
                continue 'next_color;
            }
            if let Some(count) = counts.get(&farest) {
                output.extend(iter::repeat_n(farest, *count));
            } else {
                continue 'next_color;
            }
            used.insert(farest);
            current = farest;
            break 'next_color;
        }
    }

    output
}

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let program: Vec<char> = reader.lines().next().unwrap()?.chars().collect();

        let costs = prepare_cost_map(&COLORS);

        let mut total_costs = 0;
        let mut current_char = 'r';
        for c in program {
            total_costs += costs.get(&(current_char, c)).unwrap();
            current_char = c;
        }

        let answer = total_costs;
        Ok(answer)
    }

    assert_eq!(16, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let program: Vec<char> = reader.lines().next().unwrap()?.chars().collect();
        let program = rearrange(&program, &COLORS);
        let costs = prepare_cost_map(&COLORS);

        let mut total_costs = 0;
        let mut current_char = 'r';
        for c in program {
            total_costs += costs.get(&(current_char, c)).unwrap();
            current_char = c;
        }

        let answer = total_costs;
        Ok(answer)
    }

    assert_eq!(32, part2(BufReader::new(TEST2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
