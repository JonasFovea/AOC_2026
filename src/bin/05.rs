use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use regex::Regex;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;
use std::sync::LazyLock;

const DAY: &str = "05";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
";

#[derive(Copy, Clone, Eq, Hash, PartialEq, Debug)]
enum Button {
    Append(usize),
    Mult(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

static APPEND_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(\d)\]").unwrap());
static MULT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\*(\d)\]").unwrap());
static DIV_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[/(\d)\]").unwrap());
static REPLACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(\d)->(\d)\]").unwrap());
static OCT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[oct\]").unwrap());
static BKSP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[bksp\]").unwrap());

impl Button {
    fn from(s: &str) -> Option<Self> {
        if let Some(cap) = APPEND_RE.captures(s) {
            return Some(Self::Append(usize::from_str(&cap[1]).unwrap()));
        }
        if let Some(cap) = MULT_RE.captures(s) {
            return Some(Self::Mult(usize::from_str(&cap[1]).unwrap()));
        }
        if let Some(cap) = DIV_RE.captures(s) {
            return Some(Self::Div(usize::from_str(&cap[1]).unwrap()));
        }
        if let Some(cap) = REPLACE_RE.captures(s) {
            return Some(Self::Replace(
                usize::from_str(&cap[1]).unwrap(),
                usize::from_str(&cap[2]).unwrap(),
            ));
        }
        if let Some(_cap) = OCT_RE.captures(s) {
            return Some(Self::Oct);
        }
        if let Some(_cap) = BKSP_RE.captures(s) {
            return Some(Self::Bksp);
        }

        None
    }

    fn apply_to(&self, num: usize) -> usize {
        match self {
            Self::Append(d) => num * 10 + d,
            Self::Mult(d) => num * d,
            Self::Div(d) => num / d,
            Self::Replace(a, b) => {
                usize::from_str(&num.to_string().replace(&a.to_string(), &b.to_string())).unwrap()
            }
            Self::Bksp => num / 10,
            Self::Oct => usize::from_str(&format!("{num:o}")).unwrap(),
        }
    }
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let lines: Vec<String> = reader.lines().map(|l| l.unwrap()).collect();
        let buttons: Vec<Button> = lines[0]
            .split(' ')
            .map(|x| Button::from(x).unwrap())
            .collect();

        let mut combinations: HashSet<(Button, Button, Button)> = HashSet::new();

        for b1 in &buttons {
            for b2 in &buttons {
                for b3 in &buttons {
                    combinations.insert((*b1, *b2, *b3));
                }
            }
        }
        let mut reachable_numbers: HashSet<usize> = HashSet::new();
        for (a, b, c) in combinations {
            let res = c.apply_to(b.apply_to(a.apply_to(0)));
            reachable_numbers.insert(res);
        }
        let answer = reachable_numbers.iter().sum();
        Ok(answer)
    }

    assert_eq!(4268, part1(BufReader::new(TEST.as_bytes()))?);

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
