use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use regex::Regex;
use std::collections::HashMap;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;
use std::sync::LazyLock;
use itertools::Itertools;

const DAY: &str = "07";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

static COORD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap());
static REL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is ([+-]?\d+),([+-]?\d+) from ([A-Z]+)").unwrap());

static BETWEEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap());

#[derive(Debug, Eq, PartialEq, Clone)]
enum Location {
    Coordinate((usize, usize)),
    Relative((isize, isize), String),
    Between(String, String),
}

impl Location {
    fn from_str(s: &str) -> Option<(String, Self)> {
        if let Some(cap) = COORD_RE.captures(s) {
            return Some((
                cap[1].to_string(),
                Self::Coordinate((
                    usize::from_str(&cap[2]).unwrap(),
                    usize::from_str(&cap[3]).unwrap(),
                )),
            ));
        }
        if let Some(cap) = REL_RE.captures(s) {
            return Some((
                cap[1].to_string(),
                Self::Relative(
                    (
                        isize::from_str(&cap[2]).unwrap(),
                        isize::from_str(&cap[3]).unwrap(),
                    ),
                    cap[4].to_string(),
                ),
            ));
        }
        if let Some(cap) = BETWEEN_RE.captures(s) {
            return Some((
                cap[1].to_string(),
                Self::Between(cap[2].to_string(), cap[3].to_string()),
            ));
        }

        None
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<(usize, usize)> {
        let mappings: HashMap<String, Location> = reader
            .lines()
            .map(|x| Location::from_str(&x.unwrap()).unwrap())
            .collect();

        let mut locations: VecDeque<(String, Location)> = VecDeque::new();
        let mut relevant_fields: VecDeque<String> = vec!["SHOVEL".to_string()].into();
        while let Some(field) = relevant_fields.pop_front() {
            match mappings.get(&field){
                Some(Location::Coordinate(coord)) => {
                    locations.push_back((field, Location::Coordinate(*coord)));
                },
                Some(Location::Between(a,b)) => {
                    relevant_fields.push_back(a.to_string());
                    relevant_fields.push_back(b.to_string());
                    locations.push_back((field, Location::Between(a.to_string(),b.to_string())));
                },
                Some(Location::Relative(coord, target)) =>{
                    relevant_fields.push_back(target.to_string());
                    locations.push_back((field, Location::Relative(*coord, target.to_string())));
                },
                _ => {},
            }
        }

        let mut map: HashMap<String, (usize, usize)> = HashMap::new();

        loop {
            if map.contains_key("SHOVEL"){
                break;
            }
            if let Some(loc) = locations.pop_back() {
                match &loc.1 {
                    Location::Coordinate(coord) => {
                        map.insert(loc.0, *coord);
                        continue;
                    }
                    Location::Relative(offset, target) => {
                        if map.contains_key(target) {
                            let start = map.get(target).unwrap();
                            let start = (start.0 as isize, start.1 as isize);
                            let end = (start.0 + offset.0, start.1 + offset.1);
                            let end = (end.0 as usize, end.1 as usize);
                            map.insert(loc.0, end);
                            continue;
                        }
                    }
                    Location::Between(a, b) => {
                        if map.contains_key(a) && map.contains_key(b) {
                            let a = map.get(a).unwrap();
                            let b = map.get(b).unwrap();
                            let offset = (b.0 as isize - a.0 as isize, b.1 as isize - a.1 as isize);
                            let end = (a.0 as isize + offset.0 / 2, a.1 as isize + offset.1 / 2);
                            let end = (end.0 as usize, end.1 as usize);
                            map.insert(loc.0, end);
                            continue;
                        }
                    }
                };
                locations.push_front(loc);
            } else {
                break;
            }
        }
        Ok(*map.get("SHOVEL").unwrap())
    }

    assert_eq!((10185, 13797), part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {},{}", result.0,result.1);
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
