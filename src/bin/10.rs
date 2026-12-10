use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "10";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
enum Field {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Field {
    fn from_char(field_char: char) -> Option<Self> {
        Some(match field_char {
            '.' => Self::Path,
            '#' => Self::Crystal,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => {
                return None;
            }
        })
    }

    fn to_char(&self)->char{
        match self {
            Self::Robot => '@',
            Self::Shelter => 'S',
            Self::Crystal => '#',
            Self::Path => '.',
        }
    }
}

type Region = Vec<Vec<Field>>;

fn is_free(x: usize, y: usize, region: &Region) -> bool {
    if y >= region.len() || x >= region[0].len() {
        return false;
    }
    match region[y][x] {
        Field::Path | Field::Shelter => true,
        _ => false,
    }
}

fn is_shelter(x: usize, y: usize, region: &Region) -> bool {
    if y >= region.len() || x >= region[0].len() {
        return false;
    }
    region[y][x] == Field::Shelter
}

fn find_robots(region: &Region) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for (y, row) in region.iter().enumerate() {
        for (x, field) in row.iter().enumerate() {
            if *field == Field::Robot {
                found.push((x, y));
            }
        }
    }

    found
}

fn get_neighbours(x: usize, y: usize) -> Vec<(usize, usize)> {
    let mut n = Vec::with_capacity(4);
    if x > 0 {
        n.push((x - 1, y));
    }
    if y > 0 {
        n.push((x, y - 1))
    }
    n.push((x + 1, y));
    n.push((x, y + 1));
    n
}
fn find_nearest_shelter(
    start: (usize, usize),
    mut path: Vec<(usize, usize)>,
    region: &Region,
) -> Option<usize> {
    if is_shelter(start.0, start.1, region) {
        return Some(0);
    }
    if path.contains(&start) {
        return None;
    }
    path.push(start);
    let neighbours = get_neighbours(start.0, start.1);
    let mut path_lengths = Vec::with_capacity(neighbours.len());
    for (nx, ny) in neighbours {
        if !is_free(nx, ny, region) {
            continue;
        }
        if let Some(len) = find_nearest_shelter((nx, ny), path.clone(), region) {
            path_lengths.push(len+1);
        }
    }
    path_lengths.iter().cloned().min()
}

fn build_regions<R: BufRead>(mut reader: R) -> Vec<Region> {
    let mut input = String::new();
    reader.read_to_string(&mut input);
    let regions = input
        .split("\n\n")
        .map(|x| {
            x.lines()
                .map(|l| {
                    l.chars()
                        .map(|c| Field::from_char(c).unwrap())
                        .collect::<Vec<Field>>()
                })
                .collect::<Region>()
        })
        .collect();

    regions
}

fn print_region(region: &Region){
    for row in region{
        let row_string: String = row.iter().map(|f| {f.to_char()}).collect();
        println!("{row_string}");
    }
    println!("\n");
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let regions = build_regions(reader);
        let mut answer = 1;
        for region in regions{
            let starts = find_robots(&region);
            // println!("{starts:?}");
            // print_region(&region);
            let mut region_steps = 0;
            for start in starts{
                let steps = find_nearest_shelter(start,Vec::new(),&region).unwrap();
                region_steps += steps;
            }
            answer *= region_steps;
        }
        Ok(answer)
    }

    assert_eq!(48384, part1(BufReader::new(TEST.as_bytes()))?);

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
