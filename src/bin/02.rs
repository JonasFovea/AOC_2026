use std::collections::HashMap;
use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "02";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
obbvb
";

fn prepare_cost_map(chars: &[char])->HashMap<(char, char), usize>{
    let mut map = HashMap::with_capacity(chars.len()*chars.len());

    for i in 0..chars.len(){
        for j in 0..chars.len(){
            let start_idx = i;
            let end_idx = (i+j) % chars.len();
            let distance = if j==0 {chars.len()} else { j };
            map.insert((chars[start_idx], chars[end_idx]), distance);
        }
    }

    map
}


const COLORS: [char; 6] = ['r', 'o','y','g','b','v'];

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let program: Vec<char> = reader.lines().next().unwrap()?.chars().collect();

        let costs = prepare_cost_map(&COLORS);

        let mut total_costs=0;
        let mut current_char='r';
        for c in program{
            total_costs += costs.get(&(current_char,c)).unwrap();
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
