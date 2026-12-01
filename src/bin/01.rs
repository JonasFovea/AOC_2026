use std::collections::HashMap;
use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

const DAY: &str = "01";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

fn make_id_count_list<R: BufRead>(reader: R)->Vec<(usize, usize)>{
    let ids: Vec<usize> = reader
        .lines()
        .map(|l| usize::from_str(&l.unwrap()).unwrap())
        .collect();

    let mut count_map:HashMap<usize, usize> =HashMap::with_capacity(ids.len());
    for id in ids{
        let new_count = match count_map.get(&id){
            Some(count) => *count+1,
            None => 1
        };
        count_map.insert(id, new_count);
    }
    count_map.iter().map(|x| {(*x.0, *x.1)}).collect()
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut pairs = make_id_count_list(reader);
        pairs.sort_by(|x1, x2| {x2.1.cmp(&x1.1)});
        let answer = pairs[..3].iter().map(|(id, _cnt)| {id}).product();
        Ok(answer)
    }

    assert_eq!(186276, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let mut pairs = make_id_count_list(reader);
        pairs.sort_by(|x1, x2| {x1.1.cmp(&x2.1)});
        let answer = pairs[..3].iter().map(|(id, _cnt)| {id}).product();
        Ok(answer)
    }

    assert_eq!(193050, part2(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
