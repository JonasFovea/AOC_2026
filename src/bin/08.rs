use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

const DAY: &str = "08";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<String> {
        let lines: Vec<String> = reader.lines().map(|l| l.unwrap()).collect();
        let seed = &lines[0].split(" ").nth(1).unwrap();
        let start_idx = usize::from_str(lines[1].split(" ").nth(2).unwrap()).unwrap()-1;
        let length = usize::from_str(lines[2].split(" ").nth(2).unwrap()).unwrap();

        let mut pw_chars: Vec<char> = seed.chars().collect();
        let mut n = 0;
        let mut total_len = pw_chars.len();
        while total_len < start_idx + length {
            let slice: Vec<char> = pw_chars[n..n + n+1].iter().rev().cloned().collect();
            pw_chars.extend(slice);
            total_len = pw_chars.len();
            n += 1;
        }

        Ok(pw_chars[start_idx..start_idx+length].iter().cloned().collect::<String>())
    }

    assert_eq!("dceacbed", part1(BufReader::new(TEST.as_bytes()))?);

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
