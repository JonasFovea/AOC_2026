use adv_code_2026::*;
use anyhow::*;
use code_timing_macros::time_snippet;
use const_format::concatcp;
use std::cmp::PartialEq;
use std::fs::File;
use std::io::{BufRead, BufReader};

const DAY: &str = "09";
const INPUT_FILE: &str = concatcp!("input/", DAY, ".txt");

const TEST: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

const TEST2: &str = "\
F-7
|#|
L-J
";
const TEST3: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
enum Tile {
    Obstruction,
    DamagedTrace,
    VerticalTrace,
    HorizontalTrace,
    CornerBelowRight,
    CornerBelowLeft,
    CornerAboveRight,
    CornerAboveLeft,
}

impl Tile {
    const fn new(sketch: char) -> Self {
        match sketch {
            '#' => Self::Obstruction,
            '.' => Self::DamagedTrace,
            '|' => Self::VerticalTrace,
            '-' => Self::HorizontalTrace,
            'F' => Self::CornerBelowRight,
            '7' => Self::CornerBelowLeft,
            'L' => Self::CornerAboveRight,
            'J' => Self::CornerAboveLeft,
            _ => Self::DamagedTrace,
        }
    }

    const fn sketch(&self) -> char {
        match self {
            Self::Obstruction => '#',
            Self::DamagedTrace => '.',
            Self::VerticalTrace => '|',
            Self::HorizontalTrace => '-',
            Self::CornerBelowRight => 'F',
            Self::CornerBelowLeft => '7',
            Self::CornerAboveRight => 'L',
            Self::CornerAboveLeft => 'J',
        }
    }

    fn has_top_connector(&self) -> bool {
        match self {
            Self::CornerAboveLeft | Self::CornerAboveRight | Self::VerticalTrace => true,
            _ => false,
        }
    }
    fn has_bottom_connector(&self) -> bool {
        match self {
            Self::CornerBelowLeft | Self::CornerBelowRight | Self::VerticalTrace => true,
            _ => false,
        }
    }

    fn has_left_connector(&self) -> bool {
        match self {
            Self::CornerAboveLeft | Self::CornerBelowLeft | Self::HorizontalTrace => true,
            _ => false,
        }
    }
    fn has_right_connector(&self) -> bool {
        match self {
            Self::CornerBelowRight | Self::CornerAboveRight | Self::HorizontalTrace => true,
            _ => false,
        }
    }

    fn is_damaged(&self) -> bool {
        *self == Self::DamagedTrace
    }

    fn print_time(&self) -> usize {
        match self {
            Self::VerticalTrace => 2,
            Self::HorizontalTrace => 3,
            Self::CornerBelowRight => 5,
            Self::CornerBelowLeft => 7,
            Self::CornerAboveRight => 11,
            Self::CornerAboveLeft => 13,
            _ => 0,
        }
    }
}

fn has_left_right_neighbors(x: usize, y: usize, grid: &Grid) -> bool {
    if grid[0].len() - 1 <= x || x == 0 {
        return false;
    }
    grid[y][x - 1].has_right_connector() && grid[y][x + 1].has_left_connector()
}

fn has_top_bottom_neighbors(x: usize, y: usize, grid: &Grid) -> bool {
    if grid.len() - 1 <= y || y == 0 {
        return false;
    }
    grid[y - 1][x].has_bottom_connector() && grid[y + 1][x].has_top_connector()
}

fn has_top_right_neighbors(x: usize, y: usize, grid: &Grid) -> bool {
    if grid[0].len() - 1 <= x || y == 0 {
        return false;
    }
    grid[y - 1][x].has_bottom_connector() && grid[y][x + 1].has_left_connector()
}

fn has_top_left_neighbors(x: usize, y: usize, grid: &Grid) -> bool {
    if x == 0 || y == 0 {
        return false;
    }
    grid[y - 1][x].has_bottom_connector() && grid[y][x - 1].has_right_connector()
}

fn has_bottom_right_neighbors(x: usize, y: usize, grid: &Grid) -> bool {
    if grid[0].len() - 1 <= x || grid.len() - 1 <= y {
        return false;
    }
    grid[y + 1][x].has_top_connector() && grid[y][x + 1].has_left_connector()
}

fn has_bottom_left_neighbors(x: usize, y: usize, grid: &Grid) -> bool {
    if x == 0 || grid.len() - 1 <= y {
        return false;
    }
    grid[y + 1][x].has_top_connector() && grid[y][x - 1].has_right_connector()
}

fn is_blocked_above(x: usize, y: usize, grid: &Grid) -> bool {
    y == 0
        || grid[y - 1][x] == Tile::Obstruction
        || (!grid[y - 1][x].has_bottom_connector() && !grid[y - 1][x].is_damaged())
}

fn is_blocked_below(x: usize, y: usize, grid: &Grid) -> bool {
    y + 1 >= grid.len()
        || grid[y + 1][x] == Tile::Obstruction
        || (!grid[y + 1][x].has_top_connector() && !grid[y + 1][x].is_damaged())
}

fn is_blocked_left(x: usize, y: usize, grid: &Grid) -> bool {
    x == 0
        || grid[y][x - 1] == Tile::Obstruction
        || (!grid[y][x - 1].has_right_connector() && !grid[y][x - 1].is_damaged())
}

fn is_blocked_right(x: usize, y: usize, grid: &Grid) -> bool {
    x + 1 >= grid[0].len()
        || grid[y][x + 1] == Tile::Obstruction
        || (!grid[y][x + 1].has_left_connector() && !grid[y][x + 1].is_damaged())
}

fn is_top_left_corner(x: usize, y: usize, grid: &Grid) -> bool {
    is_blocked_above(x, y, grid) && is_blocked_left(x, y, grid)
}

fn is_top_right_corner(x: usize, y: usize, grid: &Grid) -> bool {
    is_blocked_above(x, y, grid) && is_blocked_right(x, y, grid)
}

fn is_bottom_left_corner(x: usize, y: usize, grid: &Grid) -> bool {
    is_blocked_below(x, y, grid) && is_blocked_left(x, y, grid)
}

fn is_bottom_right_corner(x: usize, y: usize, grid: &Grid) -> bool {
    is_blocked_below(x, y, grid) && is_blocked_right(x, y, grid)
}

fn connects_above(x: usize, y: usize, grid: &Grid) -> bool {
    y > 0 && grid[y - 1][x].has_bottom_connector()
}

fn connects_below(x: usize, y: usize, grid: &Grid) -> bool {
    y + 1 < grid.len() && grid[y + 1][x].has_top_connector()
}

fn connects_left(x: usize, y: usize, grid: &Grid) -> bool {
    x > 0 && grid[y][x - 1].has_right_connector()
}

fn connects_right(x: usize, y: usize, grid: &Grid) -> bool {
    x + 1 < grid[0].len() && grid[y][x + 1].has_left_connector()
}

fn is_open_above(x: usize, y: usize, grid: &Grid) -> bool {
    !is_blocked_above(x, y, grid)
}

fn is_open_below(x: usize, y: usize, grid: &Grid) -> bool {
    !is_blocked_below(x, y, grid)
}

fn is_open_left(x: usize, y: usize, grid: &Grid) -> bool {
    !is_blocked_left(x, y, grid)
}

fn is_open_right(x: usize, y: usize, grid: &Grid) -> bool {
    !is_blocked_right(x, y, grid)
}

fn is_forced_vertical(x: usize, y: usize, grid: &Grid) -> bool {
    is_blocked_left(x, y, grid)
        && is_blocked_right(x, y, grid)
        && is_open_above(x, y, grid)
        && is_open_below(x, y, grid)
}

fn is_forced_horizontal(x: usize, y: usize, grid: &Grid) -> bool {
    is_blocked_above(x, y, grid)
        && is_blocked_below(x, y, grid)
        && is_open_left(x, y, grid)
        && is_open_right(x, y, grid)
}
type Grid = Vec<Vec<Tile>>;

fn read_grid<R: BufRead>(reader: R) -> Grid {
    let mut grid = Vec::new();
    for line in reader.lines() {
        let line = line.unwrap();
        let line_vec = line.chars().map(|x| Tile::new(x)).collect();
        grid.push(line_vec);
    }
    grid
}

fn grid_to_string(grid: &Grid) -> String {
    grid.iter()
        .map(|row| row.iter().map(|tile| tile.sketch()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn print_grid(grid: &Grid) {
    println!("\n{}\n", grid_to_string(grid));
}

fn fill_grid(grid: &mut Grid) {
    'redo_loop: loop {
        let mut change_count = 0;
        for y in 0..grid.len() {
            'column_loop: for x in 0..grid[0].len() {
                if !grid[y][x].is_damaged() {
                    continue 'column_loop;
                }
                if has_top_bottom_neighbors(x, y, grid) {
                    grid[y][x] = Tile::VerticalTrace;
                    change_count += 1;
                    continue 'column_loop;
                }
                if has_left_right_neighbors(x, y, grid) {
                    grid[y][x] = Tile::HorizontalTrace;
                    change_count += 1;
                    continue 'column_loop;
                }
                if has_top_right_neighbors(x, y, grid) {
                    grid[y][x] = Tile::CornerAboveRight;
                    change_count += 1;
                    continue 'column_loop;
                }
                if has_top_left_neighbors(x, y, grid) {
                    grid[y][x] = Tile::CornerAboveLeft;
                    change_count += 1;
                    continue 'column_loop;
                }
                if has_bottom_right_neighbors(x, y, grid) {
                    grid[y][x] = Tile::CornerBelowRight;
                    change_count += 1;
                    continue 'column_loop;
                }
                if has_bottom_left_neighbors(x, y, grid) {
                    grid[y][x] = Tile::CornerBelowLeft;
                    change_count += 1;
                    continue 'column_loop;
                }
                if is_top_left_corner(x, y, grid) {
                    grid[y][x] = Tile::CornerBelowRight;
                    change_count += 1;
                    continue 'column_loop;
                }
                if is_top_right_corner(x, y, grid) {
                    grid[y][x] = Tile::CornerBelowLeft;
                    change_count += 1;
                    continue 'column_loop;
                }
                if is_bottom_left_corner(x, y, grid) {
                    grid[y][x] = Tile::CornerAboveRight;
                    change_count += 1;
                    continue 'column_loop;
                }
                if is_bottom_right_corner(x, y, grid) {
                    grid[y][x] = Tile::CornerAboveLeft;
                    change_count += 1;
                    continue 'column_loop;
                }
                if has_left_right_neighbors(x, y, grid) {
                    grid[y][x] = Tile::HorizontalTrace;
                    change_count += 1;
                    continue 'column_loop;
                }
                if is_forced_vertical(x, y, grid) {
                    grid[y][x] = Tile::VerticalTrace;
                    change_count += 1;
                    continue 'column_loop;
                }
                if is_forced_horizontal(x, y, grid) {
                    grid[y][x] = Tile::HorizontalTrace;
                    change_count += 1;
                    continue 'column_loop;
                }
                if has_top_right_neighbors(x, y, grid) {
                    grid[y][x] = Tile::CornerAboveRight;
                    change_count += 1;
                    continue 'column_loop;
                }
            }
        }
        if change_count == 0 {
            break 'redo_loop;
        }
    }
}

fn position_factor(x: usize, y: usize) -> usize {
    1 + y + 1000 * x
}

fn print_costs(grid: &Grid) -> usize {
    grid.iter()
        .enumerate()
        .map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(|(x, t)| t.print_time() * position_factor(x, y))
                .sum::<usize>()
        })
        .sum()
}

fn main() -> Result<()> {
    start_day(DAY);

    //region Part 1
    println!("=== Part 1 ===");

    fn part1<R: BufRead>(reader: R) -> Result<usize> {
        let mut grid = read_grid(reader);
        // print_grid(&grid);
        fill_grid(&mut grid);
        // print_grid(&grid);

        Ok(print_costs(&grid))
    }

    assert_eq!(290521, part1(BufReader::new(TEST.as_bytes()))?);
    assert_eq!(50104, part1(BufReader::new(TEST2.as_bytes()))?);
    assert_eq!(1853455, part1(BufReader::new(TEST3.as_bytes()))?);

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
