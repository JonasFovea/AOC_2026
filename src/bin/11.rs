use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use regex::Regex;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;
use std::sync::LazyLock;

const DAY: &str = "11";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

static ADD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"acc = acc \+ (-?\d+)( if acc ([><]) (-?\d+))?").unwrap());
static SUB_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"acc = (-?\d+) - acc( if acc ([><]) (-?\d+))?").unwrap());

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
enum Operation {
    Add { other: isize },
    ConditionalAddBelow { other: isize, lower_than: isize },
    ConditionalAddAbove { other: isize, higher_than: isize },
    Sub { other: isize },
    ConditionalSubBelow { other: isize, lower_than: isize },
    ConditionalSubAbove { other: isize, higher_than: isize },
}

impl Operation {
    fn from_str(s: &str) -> Option<Operation> {
        let op = if let Some(cap) = ADD_RE.captures(s) {
            let other = isize::from_str(&cap[1]).unwrap();
            if let Some(_) = cap.get(2) {
                match &cap[3] {
                    ">" => Some(Self::ConditionalAddAbove {
                        other,
                        higher_than: isize::from_str(&cap[4]).unwrap(),
                    }),
                    "<" => Some(Self::ConditionalAddBelow {
                        other,
                        lower_than: isize::from_str(&cap[4]).unwrap(),
                    }),
                    _ => None,
                }
            } else {
                Some(Self::Add { other })
            }
        }else if let Some(cap) = SUB_RE.captures(s){
            let other = isize::from_str(&cap[1]).unwrap();
            if let Some(_) = cap.get(2) {
                match &cap[3] {
                    ">" => Some(Self::ConditionalSubAbove {
                        other,
                        higher_than: isize::from_str(&cap[4]).unwrap(),
                    }),
                    "<" => Some(Self::ConditionalSubBelow {
                        other,
                        lower_than: isize::from_str(&cap[4]).unwrap(),
                    }),
                    _ => None,
                }
            } else {
                Some(Self::Sub { other })
            }
        } else { None };
        // println!("{s}\t->\t{op:?}");
        op
    }

    fn apply(&self, acc: isize) -> isize {
        match self {
            Self::Add { other } => acc + other,
            Self::Sub { other } => other - acc,
            Self::ConditionalAddAbove { other, higher_than } => {
                if acc > *higher_than {
                    acc + other
                } else {
                    acc
                }
            }
            Self::ConditionalAddBelow { other, lower_than } => {
                if acc < *lower_than {
                    acc + other
                } else {
                    acc
                }
            }
            Self::ConditionalSubAbove { other, higher_than } => {
                if acc > *higher_than {
                    other - acc
                } else {
                    acc
                }
            }
            Self::ConditionalSubBelow { other, lower_than } => {
                if acc < *lower_than {
                    other - acc
                } else {
                    acc
                }
            }
        }
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<isize> {
        let answer = reader.lines().map(|x| {Operation::from_str(&x.unwrap()).unwrap()}).fold(2026, |b, op| {op.apply(b)});
        Ok(answer)
    }

    assert_eq!(3545, part1(BufReader::new(TEST.as_bytes()))?);
    println!("Test done.");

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
