use std::{collections::{HashMap, HashSet}, fs::File, io::{BufRead, BufReader}};

fn valid_length(damaged_barcode: &Vec<char>, n: usize) -> bool {
    let mut color_groups: HashMap<usize, HashSet<char>> = HashMap::new();

    for (i, color) in damaged_barcode.iter().enumerate() {
        color_groups.entry(i % n).or_default().insert(*color);
    }

    for colors in color_groups.values() {
        if !((colors.len() == 1) || (colors.len() == 2 && colors.contains(&'?'))) {
            return false;
        }
    }

    return true;
}

fn main() {
    let damaged_barcode: Vec<char> = std::fs::read_to_string("../input.txt")
        .unwrap()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();    

    let mut total = 0;

    let barcode_length = damaged_barcode.len();
    for n in 1..=barcode_length {
        if valid_length(&damaged_barcode, n) {
            total += n;
            break;
        }
    }

    println!("Total: {total}");
}


