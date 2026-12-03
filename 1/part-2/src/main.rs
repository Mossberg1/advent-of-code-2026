use std::{collections::HashMap, fs::File, io::{BufRead, BufReader}};

fn main() {
    let file = File::open("../input.txt").expect("Could not open file");
    let mut numbers = HashMap::new();
    
    for line in BufReader::new(file).lines() {
        let number: i32 = line.unwrap().trim().parse().expect("Could not parse integer");
        *numbers.entry(number).or_insert(0) += 1;
    }

    let mut numbers: Vec<(&i32, &i32)> = numbers.iter().collect();
    numbers.sort_by(|x, y| y.1.cmp(x.1));

    let length = numbers.len();

    println!("Result: {}", (numbers[length - 1].0 * numbers[length - 2].0 * numbers[length - 3].0));
}
