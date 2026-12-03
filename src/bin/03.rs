use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "03";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
#####
#####
#####
#####
#####
";

const TEST2: &str = "\
#######
#######
#######
#######
#######
#######
#######
";

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let grid: Vec<Vec<char>> = reader
            .lines()
            .map(|l| l.unwrap().chars().collect())
            .collect();
        let size = (grid[0].len(), grid.len());
        let mut square_count: usize = 0;
        'row_loop: for y in 0..size.1 {
            'column_loop: for x in 0..size.0 {
                if grid[y][x] != '#' || x >= size.0 - 1 {
                    continue 'column_loop;
                }
                'next_x_loop: for i in (x + 1)..size.0 {
                    if grid[y][i] != '#' {
                        continue 'next_x_loop;
                    }
                    let d = i - x;
                    if y + d >= size.1 {
                        continue 'next_x_loop;
                    }
                    if grid[y + d][x] == '#' && grid[y + d][i] == '#' {
                        square_count += 1;
                    }
                }
            }
        }

        Ok(square_count)
    }

    assert_eq!(30, part1(BufReader::new(TEST.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part1(input_file)?);
    println!("Result = {}", result);
    //endregion

    //region Part 2
    println!("\n=== Part 2 ===");

    fn part2<R: BufRead>(reader: R) -> Result<usize> {
        let grid: Vec<Vec<char>> = reader
            .lines()
            .map(|l| l.unwrap().chars().collect())
            .collect();
        let size = (grid[0].len(), grid.len());
        let mut square_count: usize = 0;
        'row_loop: for y in 0..size.1 {
            'column_loop: for x in 0..size.0 {
                if grid[y][x] != '#' || x >= size.0 - 1 {
                    continue 'column_loop;
                }
                'next_y_loop: for j in y..size.1 {
                    'next_x_loop: for i in x..size.0 {
                        if grid[j][i] != '#' || (i == x && j == y) || i==x {
                            continue 'next_x_loop;
                        }
                        let dx = i as isize - x as isize;
                        let dy = j as isize - y as isize;

                        let corner_3 = (x as isize - dy, y as isize + dx);
                        let corner_4 = (i as isize - dy, j as isize + dx);
                        if corner_3.0 < 0 || corner_3.1 < 0 || corner_4.0 < 0 || corner_4.1 < 0 {
                            continue 'next_x_loop;
                        }
                        let corner_3 = (corner_3.0 as usize, corner_3.1 as usize);
                        let corner_4 = (corner_4.0 as usize, corner_4.1 as usize);
                        if corner_3.0 >= size.0
                            || corner_3.1 >= size.1
                            || corner_4.0 >= size.0
                            || corner_4.1 >= size.1
                        {
                            continue 'next_x_loop;
                        }

                        if grid[corner_3.1][corner_3.0] == '#'
                            && grid[corner_4.1][corner_4.0] == '#'
                        {
                            square_count += 1;
                        }
                    }
                }
            }
        }

        Ok(square_count)
    }

    assert_eq!(196, part2(BufReader::new(TEST2.as_bytes()))?);

    let input_file = BufReader::new(File::open(INPUT_FILE)?);
    let result = time_snippet!(part2(input_file)?);
    println!("Result = {}", result);
    //endregion

    Ok(())
}
