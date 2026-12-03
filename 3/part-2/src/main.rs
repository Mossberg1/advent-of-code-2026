use std::{fs::File, io::{BufRead, BufReader}};

const TREE: char = '#';

fn get_next_tree_pos(forest: &Vec<Vec<char>>, start_pos: (usize, usize)) -> Option<(usize, usize)> {
    let (mut x, y) = start_pos;

    x += 1;

    let width = forest[0].len();
    let height = forest.len();

    for i in y..height {
        for j in x..width {
            if forest[i][j] == TREE {
                return Some((j, i));
            }
        }
        x = 0;
    }

    return None;
}

fn in_bounds(pos: (i32, i32), forest: &Vec<Vec<char>>) -> bool {
    let width = forest[0].len() as i32;
    let height = forest.len() as i32;
    return (pos.0 >= 0 && pos.0 < width) && (pos.1 >= 0 && pos.1 < height);
}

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
                let mut search_pos = (x, y);
                loop {
                    match get_next_tree_pos(&forest, search_pos) {
                        Some(next_tree_pos) => {
                            search_pos = next_tree_pos;
                            let a = (x as i32, y as i32);
                            let b = (search_pos.0 as i32, search_pos.1 as i32);

                            let dx = b.0 - a.0;
                            let dy = b.1 - a.1;

                            let mut c = (b.0 - dy, b.1 + dx);
                            let mut d = (a.0 - dy, a.1 + dx);
                            if in_bounds(c, &forest) && in_bounds(d, &forest) {
                                if forest[c.1 as usize][c.0 as usize] == TREE && forest[d.1 as usize][d.0 as usize] == TREE {
                                    total_squares += 1;
                                }
                            }

                            c = (b.0 + dy, b.1 - dx);
                            d = (a.0 + dy, a.1 - dx);
                            if in_bounds(c, &forest) && in_bounds(d, &forest) {
                                if forest[c.1 as usize][c.0 as usize] == TREE && forest[d.1 as usize][d.0 as usize] == TREE {
                                    total_squares += 1;
                                }
                            }
                        },
                        None => break,
                    }
                }
            }
        }
    }

    println!("Total: {}", (total_squares / 4));
}
