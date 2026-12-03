use std::fs::read_to_string;

fn check_grid_aligned_square(
    grid: &[Vec<bool>],
    square_start_i: usize,
    square_start_j: usize,
    square_len: usize,
) -> bool {
    for i_coord in 0..=1 {
        for j_coord in 0..=1 {
            if !grid[square_start_i + square_len * i_coord][square_start_j + square_len * j_coord] {
                return false;
            }
        }
    }
    true
}

fn count_rotated_squares(
    grid: &[Vec<bool>],
    square_start_i: usize,
    square_start_j: usize,
    square_len: usize,
) -> usize {
    let mut rotated_squares = 0;
    for i_component in 1..square_len {
        let j_component = square_len - i_component;
        let corner_indices = [
            (square_start_i, square_start_j as isize),
            (
                square_start_i + i_component,
                square_start_j as isize + j_component as isize,
            ),
            (
                square_start_i + j_component,
                square_start_j as isize - i_component as isize,
            ),
            (
                square_start_i + square_len,
                square_start_j as isize + j_component as isize - i_component as isize,
            ),
        ];
        let mut found = true;
        for (i, j) in corner_indices {
            if !(i < grid.len() && j >= 0 && j < grid.len() as isize && grid[i][j as usize]) {
                found = false;
                break;
            }
        }
        if found {
            rotated_squares += 1;
        }
    }
    rotated_squares
}

fn main() {
    let input_filename = "input.txt";

    let input_string = read_to_string(input_filename).expect("Failed to read input file");
    let lines: Vec<_> = input_string.trim().lines().collect();

    let row_len = lines[0].len();
    let col_len = lines.len();

    let mut grid = vec![vec![false; row_len]; col_len];

    for (i, line) in lines.iter().enumerate() {
        for (j, char) in line.as_bytes().iter().enumerate() {
            if *char == b'#' {
                grid[i][j] = true;
            }
        }
    }

    let mut total_aligned_squares = 0;
    let mut total_rotated_squares = 0;

    for square_len in 1..row_len {
        for square_start_i in 0..row_len - square_len {
            for square_start_j in 0..row_len - square_len {
                if check_grid_aligned_square(&grid, square_start_i, square_start_j, square_len) {
                    total_aligned_squares += 1;
                }
            }
        }
        for square_start_i in 0..row_len - 1 {
            for square_start_j in 0..row_len - 1 {
                total_rotated_squares +=
                    count_rotated_squares(&grid, square_start_i, square_start_j, square_len);
            }
        }
    }

    println!("Part 1: {total_aligned_squares}");
    println!("Part 2: {}", total_aligned_squares + total_rotated_squares);
}
