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

    println!("Result: {}", (numbers[0].0 * numbers[1].0 * numbers[2].0));
}
