use std::fs;

fn get_input(path: &str) -> Vec<String> {
    let text_input = fs::read_to_string(path).unwrap();
    let lines: Vec<String> = text_input.split("\n").map(String::from).collect();
    lines
}

enum SquareErrorCodes {
    ValidSquare,
    CornersNotValid,
    DistNotValid,
}

fn find_if_square(grid: &Vec<Vec<char>>, dist: usize, row: usize, col: usize) -> SquareErrorCodes {
    // Just search if square using the current (x.y) as the top left corner

    let right_bound = grid[0].len();
    let lower_bound = grid.len();

    if col + dist >= right_bound || row + dist >= lower_bound {
        return SquareErrorCodes::DistNotValid;
    }

    match (
        grid[row][col],
        grid[row + dist][col],
        grid[row][col + dist],
        grid[row + dist][col + dist],
    ) {
        ('#', '#', '#', '#') => return SquareErrorCodes::ValidSquare,
        _ => return SquareErrorCodes::CornersNotValid,
    }
}

fn find_squares(grid: &Vec<Vec<char>>) -> usize {
    let mut squares = 0;
    for row in 0..grid.len() {
        for col in 0..grid[0].len() {
            for dist in 1..grid.len() {
                match find_if_square(&grid, dist, row, col) {
                    SquareErrorCodes::ValidSquare => squares += 1,
                    SquareErrorCodes::DistNotValid => break,
                    SquareErrorCodes::CornersNotValid => (),
                }
            }
        }
    }

    squares
}
fn make_grid<I, S>(input: I) -> Vec<Vec<char>>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    input
        .into_iter()
        .map(|line| line.as_ref().trim().chars().collect())
        .collect()
}
fn get_sum_pairs(n: isize) -> Vec<(isize, isize)> {
    // return all (dx,dy) pairs where dx + dy = n and dx | dy != 0
    // n = 2 will return  (1,1)
    // n = 3 will return (1,2) (2,1)
    // n = 4 will return (1,3) (2,2) (3,1)

    let pairs: Vec<(isize, isize)> = (0..=n as isize)
        .map(|dx| (dx, n as isize - dx))
        .filter(|x| x.0 != 0 && x.1 != 0)
        .collect();

    pairs
}
fn get_rotated_squares(grid: &[Vec<char>], row: usize, col: usize, dist: usize) -> usize {
    let mut possible_squares = 0;

    for mut p in get_sum_pairs(dist as isize) {
        let mut valid = true;
        let mut current_row = row;
        let mut current_col = col;

        for _ in 0..4 {
            let cell = current_row
                .checked_add_signed(p.0)
                .and_then(|r| grid.get(r))
                .and_then(|r_vec| {
                    current_col
                        .checked_add_signed(p.1)
                        .and_then(|c| r_vec.get(c))
                });

            if cell != Some(&'#') {
                valid = false;
                break;
            }

            current_row = current_row.checked_add_signed(p.0 as isize).unwrap();
            current_col = current_col.checked_add_signed(p.1 as isize).unwrap();
            p = (p.1, -p.0);
        }

        if valid {
            possible_squares += 1;
        }
    }

    possible_squares
}

fn find_squares_part_2(grid: &Vec<Vec<char>>) -> usize {
    let mut squares = 0;
    for row in 0..grid.len() {
        for col in 0..grid[0].len() {
            for dist in 1..grid.len() {
                match find_if_square(&grid, dist, row, col) {
                    SquareErrorCodes::ValidSquare => squares += 1,
                    _ => (),
                }
                squares += get_rotated_squares(&grid, row, col, dist)
            }
        }
    }

    squares
}

fn part_1() {
    let input = get_input("input.txt");
    let grid = make_grid(input);
    println!("Squares in part 1 grid: {}", find_squares(&grid));
}

fn part_2() {
    let input = get_input("input.txt");
    let grid = make_grid(input);
    println!("Squares in part 2 grid: {}", find_squares_part_2(&grid));
}

fn main() {
    part_1();
    part_2();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_squares() {
        let grid = make_grid(vec!["#...#", ".....", ".....", ".....", "#...#"]);
        assert_eq!(find_squares(&grid), 1);
        let grid = make_grid(vec!["#####", "#####", "#####", "#####", "#####"]);
        assert_eq!(find_squares(&grid), 30);
    }
    #[test]
    fn test_find_squares_part_2() {
        let grid = make_grid(vec![
            "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
        ]);
        assert_eq!(find_squares_part_2(&grid), 6);

        let grid = make_grid(vec!["#.###", ".##.#", "##.##", ".#.#.", ".##.#"]);
        assert_eq!(find_squares_part_2(&grid), 5);
    }
}
