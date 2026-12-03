use std::{cmp::min, fs::File, io::{BufRead, BufReader}};

const TREE: char = '#';

fn main() {
    let file = File::open("../input.txt").expect("Could not open file!");
    let mut forest: Vec<Vec<char>> = Vec::new();

    for line in BufReader::new(file).lines() {
        forest.push(line.unwrap().chars().collect());
    }

    let mut total_squares = 0;

    for (y, row) in forest.iter().enumerate() {
        for (x, col) in row.iter().enumerate() {
            if *col == TREE {
                let mut width = min(forest[0].len() - 1 - x, forest.len() - 1 - y);
                while width > 0 {
                    if forest[y][x] == TREE && forest[y][x+width] == TREE && forest[y+width][x+width] == TREE && forest[y+width][x] == TREE {
                        total_squares += 1
                    }
                    width -= 1;
                }
            }
        }
    }

    println!("Total: {total_squares}");
}
